use std::collections::{HashMap, BTreeSet};
use crate::neocortex::{Neocortex, StoredPattern};

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum NeuronRole {
    CoreFiring,
    SilentGap,
    Passive,
}

#[derive(Clone, Debug)]
pub struct Neuron {
    pub id: usize,
    pub role: NeuronRole,
    pub clouds: BTreeSet<String>,
    pub synapses: BTreeSet<usize>,
}

impl Neuron {
    pub fn new(id: usize) -> Self {
        Self {
            id,
            role: NeuronRole::Passive,
            clouds: BTreeSet::new(),
            synapses: BTreeSet::new(),
        }
    }

    pub fn is_firing(&self) -> bool {
        self.role == NeuronRole::CoreFiring
    }
}

#[derive(Clone, Debug)]
pub struct Pattern {
    pub label: String,
    pub visited: BTreeSet<usize>,
    pub active: BTreeSet<usize>,
    pub gaps: BTreeSet<usize>,
    pub edges: Vec<(usize, usize)>,
    pub entry: Option<usize>,
    pub exit: Option<usize>,
}

impl Pattern {
    pub fn new(label: String) -> Self {
        Self {
            label,
            visited: BTreeSet::new(),
            active: BTreeSet::new(),
            gaps: BTreeSet::new(),
            edges: Vec::new(),
            entry: None,
            exit: None,
        }
    }

    pub fn to_stored(&self) -> StoredPattern {
        StoredPattern {
            label: self.label.clone(),
            visited: self.visited.clone(),
            active: self.active.clone(),
            gaps: self.gaps.clone(),
            edges: self.edges.clone(),
            entry: self.entry,
            exit: self.exit,
        }
    }
}

pub struct WorkspaceEngine {
    neurons: Vec<Neuron>,
}

impl WorkspaceEngine {
    pub fn new(size: usize) -> Self {
        let neurons = (0..size).map(Neuron::new).collect();
        Self { neurons }
    }

    pub fn reset_workspace(&mut self) {
        for neuron in &mut self.neurons {
            neuron.role = NeuronRole::Passive;
            neuron.clouds.clear();
            neuron.synapses.clear();
        }
    }

    fn hash64(mut x: u64) -> u64 {
        x = x.wrapping_add(0x9E3779B97F4A7C15);
        x = (x ^ (x >> 30)).wrapping_mul(0xBF58476D1CE4E5B9);
        x = (x ^ (x >> 27)).wrapping_mul(0x94D049BB133111EB);
        x ^ (x >> 31)
    }

    fn neighbour(&self, current: usize, seed: u64, bit_index: usize, salt: u64) -> usize {
        let n = self.neurons.len();
        let mixed = Self::hash64(seed ^ ((bit_index as u64) << 32) ^ salt);
        let step = 1 + (mixed as usize % (n - 1));
        (current + step) % n
    }

    fn assign_role(&mut self, id: usize, role: NeuronRole) {
        self.neurons[id].role = role;
    }

    fn assign_cloud(&mut self, id: usize, cloud: &str) {
        self.neurons[id].clouds.insert(cloud.to_string());
    }

    fn connect(&mut self, from: usize, to: usize) {
        self.neurons[from].synapses.insert(to);
    }

    pub fn create_alphabet_pattern(&mut self, ch: char) -> Pattern {
        assert!(ch.is_ascii(), "Only ASCII characters supported");

        let byte = ch as u8;
        let label = ch.to_string();
        let mut pattern = Pattern::new(label.clone());

        let seed = Self::hash64(byte as u64);
        let mut current = seed as usize % self.neurons.len();

        println!("\n📝 Creating alphabet pattern '{}'", ch);
        println!("   Binary: {:08b}", byte);

        for bit_index in (0..8).rev() {
            let bit = (byte >> bit_index) & 1;

            pattern.visited.insert(current);
            self.assign_cloud(current, &label);

            if bit == 1 {
                self.assign_role(current, NeuronRole::CoreFiring);
                pattern.active.insert(current);

                if pattern.entry.is_none() {
                    pattern.entry = Some(current);
                }

                let n1 = self.neighbour(current, seed, bit_index, 0xA1);
                let n2 = self.neighbour(current, seed, bit_index, 0xB2);

                for nb in [n1, n2] {
                    self.assign_role(nb, NeuronRole::CoreFiring);
                    self.assign_cloud(nb, &label);
                    pattern.visited.insert(nb);
                    pattern.active.insert(nb);
                    self.connect(current, nb);
                    pattern.edges.push((current, nb));
                }

                current = n1;
                pattern.exit = Some(current);
            } else {
                if self.neurons[current].role == NeuronRole::Passive {
                    self.assign_role(current, NeuronRole::SilentGap);
                    pattern.gaps.insert(current);
                }
                current = self.neighbour(current, seed, bit_index, 0xC3);
            }
        }

        println!(
            "   ✓ Pattern created: {} active neurons, {} gaps",
            pattern.active.len(),
            pattern.gaps.len()
        );

        pattern
    }

    pub fn bind_word_pattern(&mut self, word: &str, char_patterns: &[Pattern]) -> Pattern {
        let mut word_pattern = Pattern::new(word.to_string());

        println!("\n🔗 Binding word pattern '{}'", word);

        let mut previous_exit: Option<usize> = None;

        for part in char_patterns {
            for &node_id in &part.visited {
                self.assign_cloud(node_id, word);
                word_pattern.visited.insert(node_id);
            }

            for &node_id in &part.active {
                word_pattern.active.insert(node_id);
            }

            for &node_id in &part.gaps {
                word_pattern.gaps.insert(node_id);
            }

            for &(a, b) in &part.edges {
                word_pattern.edges.push((a, b));
            }

            if let (Some(prev), Some(entry)) = (previous_exit, part.entry) {
                self.connect(prev, entry);
                word_pattern.edges.push((prev, entry));
                println!("   ⚡ Bridge: neuron {} → neuron {}", prev, entry);
            }

            if word_pattern.entry.is_none() {
                word_pattern.entry = part.entry;
            }

            previous_exit = part.exit;
            word_pattern.exit = part.exit;
        }

        println!(
            "   ✓ Word pattern created: {} neurons, {} edges",
            word_pattern.visited.len(),
            word_pattern.edges.len()
        );

        word_pattern
    }

    pub fn ripple_query(&self, pattern: &StoredPattern) -> Vec<usize> {
    let mut firing_path = Vec::new();
    let mut visited_nodes = BTreeSet::new();

    if let Some(entry) = pattern.entry {
        let mut current = entry;
        firing_path.push(current);
        visited_nodes.insert(current);

        // Follow edges until we can't go further
        loop {
            let mut found_next = false;

            // Find all edges starting from current neuron
            for &(from, to) in &pattern.edges {
                if from == current && !visited_nodes.contains(&to) {
                    current = to;
                    firing_path.push(current);
                    visited_nodes.insert(current);
                    found_next = true;
                    break; // Take the first available edge
                }
            }

            // If no unvisited edge found, stop
            if !found_next {
                break;
            }

            // Safety: prevent infinite loops
            if firing_path.len() > pattern.active.len() + pattern.gaps.len() {
                break;
            }
        }
    }

    firing_path
}

    pub fn print_pattern(&self, pattern: &Pattern) {
        println!("\n{{'='30}}");
        println!("Pattern Cloud: '{}'", pattern.label);
        println!("Entry: {:?} | Exit: {:?}", pattern.entry, pattern.exit);
        println!(
            "Visited: {} | Active: {} | Gaps: {}",
            pattern.visited.len(),
            pattern.active.len(),
            pattern.gaps.len()
        );
        println!("Edges: {:?}", pattern.edges);
        println!("{{'='30}}");
    }
}
