use std::{thread, time, io::{self, Write}, collections::HashMap};

// --- VISTARA EXP 12: SEMANTIC PATHFINDING & ENTROPY ---

#[derive(Clone, Debug)]
struct Synapse {
    target_id: usize,
    strength: f32,
    is_permanent: bool,
}

struct NeuroAgent {
    id: usize,
    label: String,
    voltage: f32,
    synapses: Vec<Synapse>,
}

impl NeuroAgent {
    // 1. THE MATURITY & ENTROPY ENGINE
    fn calculate_entropy(&self) -> f32 {
        let total_weight: f32 = self.synapses.iter().map(|s| s.strength).sum();
        
        // FIX 1: The "Small Sample Illusion" 
        // If the neuron hasn't experienced enough of the world, we artificially 
        // give it High Entropy to PREVENT premature fusion.
        if total_weight < 100.0 {
            return 5.0; // Safe default (Blocks fusion, acts as bridge)
        }

        let mut entropy = 0.0;
        for syn in &self.synapses {
            let p = syn.strength / total_weight;
            if p > 0.0 {
                // Shannon Entropy Formula: -Sum( P * log2(P) )
                entropy -= p * p.log2();
            }
        }
        entropy
    }

    fn specificity(&self) -> f32 {
        1.0 / (1.0 + self.calculate_entropy())
    }
}

struct Cortex {
    agents: Vec<NeuroAgent>,
    label_to_id: HashMap<String, usize>,
}

impl Cortex {
    fn new() -> Self {
        let mut cortex = Self {
            agents: Vec::new(),
            label_to_id: HashMap::new(),
        };
        cortex.implant_mock_knowledge();
        cortex
    }

    // --- FIX 2: DUAL-PHASE SENTENCE ASSEMBLY ---

    fn generate_response(&self, activated_ids: Vec<usize>) {
        println!("\n🧠 [COGNITIVE PROCESS STARTING]");
        
        // PHASE A: EXTRACT PILLARS (Low Entropy, High Meaning)
        let mut pillars = Vec::new();
        
        for &id in &activated_ids {
            let agent = &self.agents[id];
            let spec = agent.specificity();
            let relevance = agent.voltage * spec;
            
            // If it's highly specific (Entropy < 1.58), it's a Pillar.
            if agent.calculate_entropy() < 1.58 {
                pillars.push((id, relevance));
                println!("🏛️ [PILLAR IDENTIFIED]: '{}' (Relevance: {:.2})", agent.label, relevance);
            } else {
                println!("🌉 [GRAMMAR BYPASSED]: '{}' is high-entropy structural glue.", agent.label);
            }
        }

        // Sort Pillars by Relevance
        pillars.sort_by(|a, b| b.1.partial_cmp(&a.1).unwrap());

        if pillars.is_empty() {
            println!("Output: (Silence - No meaningful concepts activated)");
            return;
        }

        // PHASE B: ASSEMBLE WITH BRIDGES (Using High-Entropy Nodes)
        print!("\n🗣️ [OUTPUT STREAM]: ");
        io::stdout().flush().unwrap();

        // For this experiment, we simulate finding the path between Pillar 1 and Pillar 2.
        // In a real biological brain, activation ripples through the high-entropy bridges.
        let mut current_node = pillars[0].0;
        let target_node = if pillars.len() > 1 { pillars[1].0 } else { current_node };

        self.traverse_and_speak(current_node, target_node);
        println!("\n----------------------------------");
    }

    fn traverse_and_speak(&self, start: usize, end: usize) {
        let mut current = start;
        let mut sentence = vec![self.agents[current].label.clone()];
        
        // Simple greedy pathfinding to simulate signal propagation
        for _ in 0..5 { // Max length safeguard
            if current == end { break; }

            let agent = &self.agents[current];
            let mut best_next = current;
            let mut best_score = -1.0;

            for syn in &agent.synapses {
                let target_agent = &self.agents[syn.target_id];
                
                // THE BRIDGE SCORING LOGIC
                // We *REWARD* high entropy for intermediate steps. We want grammar!
                // Score = Synapse Strength * Target's Entropy (Higher is better for bridges)
                let bridge_score = syn.strength * target_agent.calculate_entropy();
                
                // If the target IS our end destination, we prioritize it immediately
                if syn.target_id == end {
                    best_next = syn.target_id;
                    break;
                }

                if bridge_score > best_score {
                    best_score = bridge_score;
                    best_next = syn.target_id;
                }
            }

            if best_next == current { break; } // Dead end
            
            current = best_next;
            sentence.push(self.agents[current].label.clone());
            thread::sleep(time::Duration::from_millis(300));
        }

        // Print the final assembled thought
        for word in sentence {
            print!("{} ", word);
            io::stdout().flush().unwrap();
        }
    }

    // Helper to test the logic
    fn implant_mock_knowledge(&mut self) {
        let make_agent = |id, label: &str, v| NeuroAgent { 
            id, label: label.to_string(), voltage: v, synapses: vec![] 
        };
        
        // 0: cat (Pillar), 1: mat (Pillar), 2: is (Bridge), 3: the (Bridge)
        let mut cat = make_agent(0, "cat", 100.0);
        let mut mat = make_agent(1, "mat", 90.0);
        let mut is_node = make_agent(2, "is", 50.0);
        let mut the_node = make_agent(3, "the", 50.0);

        // Wire them: Cat -> is -> the -> mat
        cat.synapses.push(Synapse { target_id: 2, strength: 80.0, is_permanent: true }); // Cat connects to 'is'
        cat.synapses.push(Synapse { target_id: 3, strength: 40.0, is_permanent: true }); // Cat connects to 'the'
        
        is_node.synapses.push(Synapse { target_id: 3, strength: 100.0, is_permanent: true }); // 'is' connects to 'the'
        the_node.synapses.push(Synapse { target_id: 1, strength: 150.0, is_permanent: true }); // 'the' connects to 'mat'
        
        // Add fake weights to 'is' and 'the' to simulate high entropy/maturity
        for i in 4..10 {
            is_node.synapses.push(Synapse { target_id: i, strength: 20.0, is_permanent: true });
            the_node.synapses.push(Synapse { target_id: i, strength: 30.0, is_permanent: true });
        }

        self.agents = vec![cat, mat, is_node, the_node];
    }
}

fn main() {
    let brain = Cortex::new();
    
    print!("\x1B[2J\x1B[1;1H"); 
    println!("--- EXP 12: SEMANTIC PATHFINDING ---");
    println!("Scenario: The concepts 'Cat' and 'Mat' have spiked.");
    println!("Goal: Brain must extract them as Pillars and use 'is/the' as Bridges.\n");

    // Simulating that "cat" (0) and "mat" (1) and "the" (3) got activated by a query.
    brain.generate_response(vec![0, 1, 3]);
}
