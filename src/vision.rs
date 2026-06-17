use std::{thread, time, io::{self, Write}};
use rand::Rng;

// --- VISTARA EXP 12: HEBBIAN VISION ---

#[derive(Clone, Debug)]
struct Synapse {
    target_id: usize,
    strength: f32,
}

struct NeuroAgent {
    id: usize,
    label: String,
    voltage: f32,
    synapses: Vec<Synapse>,
}

struct VisualCortex {
    agents: Vec<NeuroAgent>,
    retina_size: usize,  // 64 (8x8)
    output_size: usize,  // 10 (0-9)
}

impl VisualCortex {
    fn new() -> Self {
        let mut agents = Vec::new();
        let retina_size = 64;
        let output_size = 10;

        // 1. Initialize Retina Neurons (IDs 0-63)
        for i in 0..retina_size {
            agents.push(NeuroAgent {
                id: i,
                label: format!("P{}", i),
                voltage: 0.0,
                synapses: Vec::new(),
            });
        }

        // 2. Initialize Concept Neurons (IDs 64-73)
        for i in 0..output_size {
            agents.push(NeuroAgent {
                id: 64 + i,
                label: format!("Digit {}", i),
                voltage: 0.0,
                synapses: Vec::new(),
            });
        }

        Self { agents, retina_size, output_size }
    }

    // --- HEBBIAN SUPERVISED LEARNING ---
    // Rule: "Fire together, wire together."
    fn train(&mut self, digit: u8) {
        let pattern = get_digit_pattern(digit);
        let output_neuron_id = 64 + digit as usize;

        println!("🧠 Training Concept: {}...", digit);

        for (pixel_idx, &is_active) in pattern.iter().enumerate() {
            if is_active {
                // Strengthening the link from Retina[pixel_idx] -> Concept[digit]
                let source_neuron = &mut self.agents[pixel_idx];
                
                // Check if synapse exists, if not, create it.
                let mut found = false;
                for syn in &mut source_neuron.synapses {
                    if syn.target_id == output_neuron_id {
                        syn.strength = 100.0; // Instant one-shot learning
                        found = true;
                    }
                }
                
                if !found {
                    source_neuron.synapses.push(Synapse {
                        target_id: output_neuron_id,
                        strength: 100.0,
                    });
                }
            }
        }
    }

    // --- INFERENCE (PROTOTYPE MATCHING) ---
    fn infer(&mut self, pattern: &Vec<bool>) -> u8 {
        // Reset Output Voltages
        for i in 64..74 { self.agents[i].voltage = 0.0; }

        // 1. PROPAGATION phase
        for (idx, &is_active) in pattern.iter().enumerate() {
            if is_active {
                // This pixel fires! Send voltage down its synapses.
                // Note: We use a shadow-copy to satisfy the borrow checker.
                let synapses = self.agents[idx].synapses.clone();
                for syn in synapses {
                    self.agents[syn.target_id].voltage += syn.strength;
                }
            }
        }

        // 2. LATERAL INHIBITION (Winner-Take-All) phase
        let mut winner_id = 0;
        let mut max_voltage = -1.0;

        for i in 64..74 {
            let v = self.agents[i].voltage;
            if v > max_voltage {
                max_voltage = v;
                winner_id = i;
            }
        }

        (winner_id - 64) as u8
    }
}

// --- UTILS ---

fn get_digit_pattern(n: u8) -> Vec<bool> {
    // 8x8 Grid Patterns
    match n {
        1 => vec![
            false,false,false,true ,true ,false,false,false,
            false,false,false,true ,true ,false,false,false,
            false,false,false,true ,true ,false,false,false,
            false,false,false,true ,true ,false,false,false,
            false,false,false,true ,true ,false,false,false,
            false,false,false,true ,true ,false,false,false,
            false,false,false,true ,true ,false,false,false,
            false,false,false,true ,true ,false,false,false,
        ],
        5 => vec![
            true ,true ,true ,true ,true ,true ,false,false,
            true ,false,false,false,false,false,false,false,
            true ,true ,true ,true ,true ,false,false,false,
            false,false,false,false,false,true ,false,false,
            false,false,false,false,false,true ,false,false,
            false,false,false,false,false,true ,false,false,
            true ,true ,true ,true ,true ,false,false,false,
            false,false,false,false,false,false,false,false,
        ],
        // Default to a simple square for '0'
        _ => vec![
            false,true ,true ,true ,true ,true ,true ,false,
            true ,false,false,false,false,false,false,true ,
            true ,false,false,false,false,false,false,true ,
            true ,false,false,false,false,false,false,true ,
            true ,false,false,false,false,false,false,true ,
            true ,false,false,false,false,false,false,true ,
            true ,false,false,false,false,false,false,true ,
            false,true ,true ,true ,true ,true ,true ,false,
        ],
    }
}

fn add_noise(pattern: &Vec<bool>, amount: usize) -> Vec<bool> {
    let mut noisy = pattern.clone();
    let mut rng = rand::thread_rng();
    for _ in 0..amount {
        let idx = rng.gen_range(0..64);
        noisy[idx] = !noisy[idx]; // Flip the bit
    }
    noisy
}

fn print_grid(pixels: &Vec<bool>) {
    for r in 0..8 {
        for c in 0..8 {
            if pixels[r * 8 + c] { print!("██"); }
            else { print!(".."); }
        }
        println!();
    }
}

// --- MAIN LOOP ---

fn main() {
    let mut brain = VisualCortex::new();

    print!("\x1B[2J\x1B[1;1H"); 
    println!("--- EXP 12: VISUAL HEBBIAN ASSOCIATION ---");

    // 1. One-Shot Training
    brain.train(1);
    brain.train(5);
    brain.train(0);

    println!("\nLearning complete. Entering Inference Mode...");
    thread::sleep(time::Duration::from_secs(2));

    loop {
        let target_digit = if rand::thread_rng().gen_bool(0.5) { 1 } else { 5 };
        let clean_pattern = get_digit_pattern(target_digit);
        
        // 2. Add 15% Noise (Corrupt ~10 pixels)
        let noisy_pattern = add_noise(&clean_pattern, 10);

        print!("\x1B[2J\x1B[1;1H");
        println!("BRAIN INPUT (Noisy Pattern):");
        print_grid(&noisy_pattern);
        println!("----------------------------");

        // 3. Inference
        let result = brain.infer(&noisy_pattern);

        println!("RETINA DATA: Signal received.");
        println!("CORTEX RESPONSE: Concept '{}' fired most strongly.", result);
        
        if result == target_digit {
            println!("RESULT: ✅ SUCCESS (Match found despite noise)");
        } else {
            println!("RESULT: ❌ FAILURE (Confusion in association)");
        }

        println!("\nPress Enter for next test (or 'exit' to quit)...");
        let mut input = String::new();
        io::stdin().read_line(&mut input).unwrap();
        if input.trim() == "exit" { break; }
    }
}
