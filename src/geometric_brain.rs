use std::{io::{self, Write}, thread, time};

// --- VISTARA: GEOMETRIC PATTERN CLOUD ENGINE ---

#[derive(Clone, Debug)]
struct Synapse {
    target_id: usize,
    strength: f32,
}

#[derive(Clone, Debug)]
struct NeuroAgent {
    id: usize,
    // The fundamental alphabet cloud identifier (e.g., Some('h'))
    pattern_cloud: Option<char>,
    // The compound associative word cluster (e.g., Some("hi"))
    pattern_cluster: Option<String>,
    voltage: f32,
    synapses: Vec<Synapse>,
}

struct CognitiveField {
    neurons: Vec<NeuroAgent>,
    size: usize,
}

impl CognitiveField {
    fn new(size: usize) -> Self {
        let mut neurons = Vec::new();
        for i in 0..size {
            neurons.push(NeuroAgent {
                id: i,
                pattern_cloud: None,
                pattern_cluster: None,
                voltage: 0.0,
                synapses: Vec::new(),
            });
        }
        Self { neurons, size }
    }

    // --- INGESTION BY BINARY EXCITATION PATTERNS ---
    fn project_alphabet_cloud(&mut self, alphabet: char, cluster_name: Option<&str>) {
        let byte = alphabet as u8;
        
        // Use byte features to choose a deterministic start region in the field
        let mut current_node = (byte % 5) as usize;

        println!("\n📡 Ingesting Bitstream for '{}' ({:08b})...", alphabet, byte);

        for bit_index in (0..8).rev() {
            let bit = (byte >> bit_index) & 1;

            // Mark the node as part of this specific alphabet cloud
            self.neurons[current_node].pattern_cloud = Some(alphabet);
            
            // Assign cluster property if part of an active phrase combination
            if let Some(cluster) = cluster_name {
                self.neurons[current_node].pattern_cluster = Some(cluster.to_string());
            }

            if bit == 1 {
                // Ignite the neuron
                self.neurons[current_node].voltage = 100.0;
                
                // Jump to form a structural connection path component
                let next_node = (current_node + bit_index + 2) % self.size;
                
                let exists = self.neurons[current_node].synapses.iter().any(|s| s.target_id == next_node);
                if !exists && current_node != next_node {
                    self.neurons[current_node].synapses.push(Synapse { target_id: next_node, strength: 10.0 });
                }
                current_node = next_node;
            } else {
                // THE ZERO GAP: Spatial momentum jumps across the pool, leaving an isolated node
                current_node = (current_node + 3) % self.size;
            }
        }
    }

    fn analyze_and_print_state(&self) {
        println!("\n🔍 FIELD TOPOLOGY MATRIX DUMP:");
        for agent in &self.neurons {
            if agent.pattern_cloud.is_some() {
                println!(
                    " Node [{:02}] | Cloud: {:?} | Cluster: {:<4} | Connections: {:?}",
                    agent.id,
                    agent.pattern_cloud.unwrap(),
                    agent.pattern_cluster.as_deref().unwrap_or("None"),
                    agent.synapses.iter().map(|s| s.target_id).collect::<Vec<usize>>()
                );
            }
        }
        println!("--------------------------------------------------");
    }
}

fn main() {
    let mut field = CognitiveField::new(40);
    
    print!("\x1B[2J\x1B[1;1H");
    println!("--- VISTARA: PATTERN CLOUD INITIALIZATION ---");
    println!("Neurons map structural cluster combinations directly into field states.\n");

    // Form 'hi' cluster by projecting 'h' and 'i' sequentially into the shared field space
    field.project_alphabet_cloud('h', Some("hi"));
    field.project_alphabet_cloud('i', Some("hi"));

    // Project an unassociated 'a' pattern to demonstrate isolation
    field.project_alphabet_cloud('a', None);

    field.analyze_and_print_state();
}

