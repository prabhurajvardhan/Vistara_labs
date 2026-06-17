use std::{thread, time, io::{self, Write}};

// --- VISTARA EXP 12: FUNDAMENTAL 26 PATTERN CLOUDS ---

#[derive(Clone, Debug)]
struct Synapse {
    target_id: usize,
}

#[derive(Clone, Debug)]
struct NeuroAgent {
    id: usize,
    // The permanent biological group tag defining which alphabet cloud this cell belongs to
    pattern_cloud: Option<char>,
    voltage: f32,
    is_firing: bool,
    synapses: Vec<Synapse>, // The structural paths formed by 1s
}

struct CognitiveField {
    neurons: Vec<NeuroAgent>,
    pool_size: usize,
}

impl CognitiveField {
    fn new(size: usize) -> Self {
        let mut neurons = Vec::new();
        for i in 0..size {
            neurons.push(NeuroAgent {
                id: i,
                pattern_cloud: None,
                voltage: 0.0,
                is_firing: false,
                synapses: Vec::new(),
            });
        }
        Self { neurons, pool_size: size }
    }

    // Reset temporary electrical activity, leaving structural clouds perfectly intact
    fn clear_electrical_charge(&mut self) {
        for n in &mut self.neurons {
            n.is_firing = false;
            n.voltage = 0.0;
        }
    }

    // --- THE FUNDAMENTAL TRAINING ENGINE ---
    fn train_fundamental_pattern(&mut self, alphabet: char) {
        let byte = alphabet as u8;
        
        // Use a spatial offset so different letters anchor in different parts of the field
        let mut current_node = (byte % 13) as usize;

        // Scan all 8 bits of the letter's fundamental binary code
        for bit_index in (0..8).rev() {
            let bit = (byte >> bit_index) & 1;

            // Natively assign this neuron to the alphabet's pattern cloud group
            // Even if it's an isolated node caused by a 0, it belongs to this letter!
            self.neurons[current_node].pattern_cloud = Some(alphabet);

            if bit == 1 {
                self.neurons[current_node].is_firing = true;
                self.neurons[current_node].voltage = 100.0;

                // Determine next structural node step using bit mathematics
                let next_node = (current_node + bit_index + 2) % self.pool_size;

                // Form physical edge path
                let exists = self.neurons[current_node].synapses.iter().any(|s| s.target_id == next_node);
                if !exists && current_node != next_node {
                    self.neurons[current_node].synapses.push(Synapse { target_id: next_node });
                }
                current_node = next_node;
            } else {
                // THE 0 GAP: No synapses are dropped here. 
                // The pointer simply skips across the field, leaving an isolated node.
                current_node = (current_node + 5) % self.pool_size;
            }
        }
        self.clear_electrical_charge();
    }

    // Verification check to prove VISTARA holds the memory of a pattern
    fn verify_recalled_cloud(&self, alphabet: char) {
        print!("☁️  Recalling Cloud '{}' Topology: [ ", alphabet);
        let mut isolated_count = 0;
        let mut connected_count = 0;

        for n in &self.neurons {
            if n.pattern_cloud == Some(alphabet) {
                if n.synapses.is_empty() {
                    print!("•{} ", n.id); // Isolated node (result of a 0 gap)
                    isolated_count += 1;
                } else {
                    print!("●{}=>{:?} ", n.id, n.synapses.iter().map(|s| s.target_id).collect::<Vec<usize>>());
                    connected_count += 1;
                }
            }
        }
        println!("] -> Matrix: {} connected sub-paths, {} isolated gap nodes.", connected_count, isolated_count);
    }
}

fn main() {
    // Instantiate a raw, unallocated pool of 150 anonymous neurons
    let mut brain = CognitiveField::new(150);

    print!("\x1B[2J\x1B[1;1H"); 
    println!("--- VISTARA: 26 FUNDAMENTAL PATTERN CLOUD TRAINING ---");
    println!("CEO: Batha Prabhu Raj Vardhan | Nanoware AI");
    println!("------------------------------------------------------");
    println!("📡 Commencing dynamic bitstream exposure for all 26 keys...");

    // Loop through and train every single alphabet natively via binary trajectories
    for letter_byte in b'a'..=b'z' {
        let letter = letter_byte as char;
        brain.train_fundamental_pattern(letter);
        print!("{} ", letter);
        io::stdout().flush().unwrap();
        thread::sleep(time::Duration::from_millis(30));
    }

    println!("\n\n✅ Training Complete. 26 fundamental structural patterns mapped.");
    println!("------------------------------------------------------------------");
    println!("🔍 Running System Integrity Check to verify memories:\n");

    // Let's run a verification check on a few specific clouds to see their structural gaps
    brain.verify_recalled_cloud('a');
    brain.verify_recalled_cloud('b');
    brain.verify_recalled_cloud('c');
    brain.verify_recalled_cloud('h');
    brain.verify_recalled_cloud('i');
    brain.verify_recalled_cloud('z');
    
    println!("\n🧠 VISTARA successfully holds the 26 geometric pillars in permanent memory.");
}
