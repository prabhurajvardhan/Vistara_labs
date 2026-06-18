use std::collections::BTreeSet;

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum NeuronRole {
    CoreFiring,      // Explicitly fired by binary trajectory
    SilentGap,       // Visited but explicitly not fired (0-bit)
    Passive,         // Never touched
}

#[derive(Clone, Debug)]
struct Neuron {
    id: usize,
    role: NeuronRole,
    clouds: BTreeSet<String>,
    synapses: BTreeSet<usize>,
}

impl Neuron {
    fn new(id: usize) -> Self {
        Self {
            id,
            role: NeuronRole::Passive,
            clouds: BTreeSet::new(),
            synapses: BTreeSet::new(),
        }
    }

    // CHANGE 1: Derive firing state from role
    fn is_firing(&self) -> bool {
        self.role == NeuronRole::CoreFiring
    }
}

#[derive(Clone, Debug)]
struct Pattern {
    label: String,
    visited: BTreeSet<usize>,
    active: BTreeSet<usize>,
    gaps: BTreeSet<usize>,
    edges: Vec<(usize, usize)>,
    entry: Option<usize>,
    exit: Option<usize>,
}

impl Pattern {
    fn new(label: String) -> Self {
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
}

struct Network {
    neurons: Vec<Neuron>,
}

impl Network {
    fn new(size: usize) -> Self {
        let mut neurons = Vec::new();

        for id in 0..size {
            neurons.push(Neuron::new(id));
        }

        Self { neurons }
    }

    // Deterministic hash function
    fn hash64(mut x: u64) -> u64 {
        x = x.wrapping_add(0x9E3779B97F4A7C15);
        x = (x ^ (x >> 30)).wrapping_mul(0xBF58476D1CE4E5B9);
        x = (x ^ (x >> 27)).wrapping_mul(0x94D049BB133111EB);
        x ^ (x >> 31)
    }

    // Deterministic neighbour selection
    fn neighbour(&self, current: usize, seed: u64, bit_index: usize, salt: u64) -> usize {
        let n = self.neurons.len();
        let mixed = Self::hash64(seed ^ ((bit_index as u64) << 32) ^ salt);
        let step = 1 + (mixed as usize % (n - 1));
        (current + step) % n
    }

    // CHANGE 2: Modified to set role instead of boolean
    fn assign_role(&mut self, id: usize, role: NeuronRole) {
        self.neurons[id].role = role;
    }

    // CHANGE 3: Only assign cloud label, don't touch firing state
    fn assign_cloud(&mut self, id: usize, cloud: &str) {
        self.neurons[id].clouds.insert(cloud.to_string());
    }

    fn connect(&mut self, from: usize, to: usize) {
        self.neurons[from].synapses.insert(to);
    }

    fn create_alphabet_pattern(&mut self, ch: char) -> Pattern {
        assert!(ch.is_ascii(), "This prototype only supports ASCII characters.");

        let byte = ch as u8;
        let label = ch.to_string();

        let mut pattern = Pattern::new(label.clone());

        let seed = Self::hash64(byte as u64);
        let mut current = seed as usize % self.neurons.len();

        println!("\nCreating alphabet pattern '{}'", ch);
        println!("Binary: {:08b}", byte);

        // Read bits from left to right
        for bit_index in (0..8).rev() {
            let bit = (byte >> bit_index) & 1;

            // Always mark as visited and assign cloud
            pattern.visited.insert(current);
            self.assign_cloud(current, &label);

            if bit == 1 {
                // CHANGE 4: Set role to CoreFiring (not firing boolean)
                self.assign_role(current, NeuronRole::CoreFiring);
                pattern.active.insert(current);

                if pattern.entry.is_none() {
                    pattern.entry = Some(current);
                }

                println!(
                    "bit 1: neuron {} fired (role set to CoreFiring)",
                    current
                );

                // Select two deterministic neighbours
                let n1 = self.neighbour(current, seed, bit_index, 0xA1);
                let n2 = self.neighbour(current, seed, bit_index, 0xB2);

                // Fire neighbours too
                for nb in [n1, n2] {
                    self.assign_role(nb, NeuronRole::CoreFiring);
                    self.assign_cloud(nb, &label);
                    pattern.visited.insert(nb);
                    pattern.active.insert(nb);
                    self.connect(current, nb);
                    pattern.edges.push((current, nb));
                }

                // Move focus to one neighbour
                current = n1;
                pattern.exit = Some(current);

            } else {
                // CHANGE 5: Only mark as gap if NOT already fired
                if self.neurons[current].role == NeuronRole::Passive {
                    self.assign_role(current, NeuronRole::SilentGap);
                    pattern.gaps.insert(current);
                    println!(
                        "bit 0: neuron {} marked as silent gap (role set to SilentGap)",
                        current
                    );
                } else {
                    println!(
                        "bit 0: neuron {} already fired, skipping gap assignment",
                        current
                    );
                }

                // Skip forward
                current = self.neighbour(current, seed, bit_index, 0xC3);
            }
        }

        pattern
    }

    fn bind_word_pattern(&mut self, word: &str, parts: &[Pattern]) -> Pattern {
        let mut word_pattern = Pattern::new(word.to_string());

        println!("\nBinding word pattern '{}'", word);

        let mut previous_exit: Option<usize> = None;

        for part in parts {
            println!(
                "Adding alphabet cloud '{}' into word cloud '{}'",
                part.label, word
            );

            // Add word cloud label to every visited neuron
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

            // Create bridge from previous alphabet to current alphabet
            if let (Some(prev), Some(entry)) = (previous_exit, part.entry) {
                self.connect(prev, entry);
                word_pattern.edges.push((prev, entry));

                println!(
                    "Word bridge created: neuron {} -> neuron {}",
                    prev, entry
                );
            }

            if word_pattern.entry.is_none() {
                word_pattern.entry = part.entry;
            }

            previous_exit = part.exit;
            word_pattern.exit = part.exit;
        }

        word_pattern
    }

    fn print_pattern(&self, pattern: &Pattern) {
        println!("\n===============================");
        println!("Pattern Cloud: '{}'", pattern.label);
        println!("Entry: {:?}", pattern.entry);
        println!("Exit: {:?}", pattern.exit);
        println!("Visited neurons: {:?}", pattern.visited);
        println!("Active firing neurons: {:?}", pattern.active);
        println!("Silent gap neurons: {:?}", pattern.gaps);
        println!("Edges: {:?}", pattern.edges);
        println!("===============================");
    }

    // CHANGE 6: Use is_firing() method in print
    fn print_neuron_map(&self) {
        println!("\n===== NETWORK STATE =====");

        for neuron in &self.neurons {
            if !neuron.clouds.is_empty() {
                println!(
                    "Neuron {:02} | firing: {:5} | role: {:?} | clouds: {:?} | synapses: {:?}",
                    neuron.id,
                    neuron.is_firing(),  // ← CHANGE: Call method
                    neuron.role,         // ← Also show role
                    neuron.clouds,
                    neuron.synapses
                );
            }
        }
    }
}

fn main() {
    let mut network = Network::new(80);

    let h_pattern = network.create_alphabet_pattern('h');
    let i_pattern = network.create_alphabet_pattern('i');

    let hi_pattern = network.bind_word_pattern("hi", &[h_pattern.clone(), i_pattern.clone()]);

    network.print_pattern(&h_pattern);
    network.print_pattern(&i_pattern);
    network.print_pattern(&hi_pattern);

    network.print_neuron_map();
}
