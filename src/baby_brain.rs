use std::collections::HashMap;
use std::io::{self, Write};
use std::time::{SystemTime, UNIX_EPOCH};

// --- BIOLOGICAL STRUCTURES ---

#[derive(Clone, Debug)]
struct Synapse {
    target_id: usize,
    strength: f32, // The "Thickness" of the wire
}

#[derive(Clone, Debug)]
struct NeuroAgent {
    id: usize,
    label: String,
    synapses: Vec<Synapse>,
    activation_count: u32, // How often this neuron fires
}

struct Cortex {
    agents: Vec<NeuroAgent>,
    label_to_id: HashMap<String, usize>,
    rng_state: u64, // For internal randomness
}

impl Cortex {
    fn new() -> Self {
        // Seed the random number generator with current time
        let start = SystemTime::now().duration_since(UNIX_EPOCH).unwrap().as_millis();
        Self {
            agents: Vec::new(),
            label_to_id: HashMap::new(),
            rng_state: start as u64,
        }
    }

    // A simple biological random number generator (Linear Congruential Generator)
    // We do this to avoid needing external 'rand' crate dependencies.
    fn random_float(&mut self) -> f32 {
        self.rng_state = (self.rng_state.wrapping_mul(6364136223846793005)).wrapping_add(1);
        let x = (self.rng_state >> 32) as u32;
        (x as f32) / (u32::MAX as f32) // Returns 0.0 to 1.0
    }

    fn get_or_birth_neuron(&mut self, label: &str) -> usize {
        let label_cleaned = label.trim().to_lowercase();
        // Remove punctuation for cleaner learning
        let label_cleaned = label_cleaned.replace(&[',', '.', '!', '?'][..], "");
        
        if label_cleaned.is_empty() { return usize::MAX; } // Ignore empty noise

        if let Some(&id) = self.label_to_id.get(&label_cleaned) {
            self.agents[id].activation_count += 1;
            id
        } else {
            let id = self.agents.len();
            let neuron = NeuroAgent {
                id,
                label: label_cleaned.clone(),
                synapses: Vec::new(),
                activation_count: 1,
            };
            self.agents.push(neuron);
            self.label_to_id.insert(label_cleaned, id);
            id
        }
    }

    // --- 1. THE STREAM LEARNER (Gated STDP) ---
    // attention: 1.0 = Focus (Parent), 0.1 = Background Noise
    fn process_stream(&mut self, text: &str, attention: f32) {
        let words: Vec<&str> = text.split_whitespace().collect();
        let mut previous_id = usize::MAX;

        for word in words {
            let current_id = self.get_or_birth_neuron(word);
            if current_id == usize::MAX { continue; }

            // If we have a sequence (A -> B)
            if previous_id != usize::MAX {
                self.strengthen_connection(previous_id, current_id, attention);
            }
            
            previous_id = current_id;
        }
    }

    fn strengthen_connection(&mut self, source: usize, target: usize, attention: f32) {
        // Check if synapse exists
        let mut found = false;
        for syn in &mut self.agents[source].synapses {
            if syn.target_id == target {
                // Hebbian Reinforcement: Fire together, wire gets thicker
                syn.strength += 1.0 * attention;
                found = true;
                break;
            }
        }

        // If not, grow a new wire
        if !found {
            self.agents[source].synapses.push(Synapse {
                target_id: target,
                strength: 1.0 * attention, // Initial weak connection
            });
        }
    }

    // --- 2. THE GARDENER (Synaptic Pruning) ---
    // This runs when the brain "Sleeps". It deletes weak connections.
    fn sleep_and_prune(&mut self, threshold: f32) {
        println!("\n💤 [SLEEP MODE]: Scanning for weak memories (Threshold: {:.1})...", threshold);
        let mut pruned_count = 0;

        for agent in &mut self.agents {
            let initial_len = agent.synapses.len();
            
            // Retain only strong synapses
            agent.synapses.retain(|syn| {
                if syn.strength < threshold {
                    // Logic to print what is being forgotten (Simulating loss)
                    // We can't easily print the target label inside retain due to borrow rules,
                    // but we know it's happening.
                    false // DROP
                } else {
                    true // KEEP
                }
            });

            pruned_count += initial_len - agent.synapses.len();
        }
        println!("✂️ [PRUNING COMPLETE]: Removed {} weak synaptic connections.", pruned_count);
        println!("✨ The brain is now cleaner and more efficient.");
    }

    // --- 3. THE BABBLER (Probabilistic Speaking) ---
    fn babble(&mut self, start_word: &str) {
        print!("🗣️ VISTARA: {}", start_word);
        io::stdout().flush().unwrap();

        let mut current_id = match self.label_to_id.get(&start_word.to_lowercase()) {
            Some(&id) => id,
            None => {
                println!(" ... (I don't know that word)");
                return;
            }
        };

        // Generate a chain of thought (Max 15 words)
        for _ in 0..15 {
            let agent = &self.agents[current_id];
            if agent.synapses.is_empty() { break; }

            // Weighted Random Selection (Roulette Wheel)
            let total_strength: f32 = agent.synapses.iter().map(|s| s.strength).sum();
            let mut r = self.random_float() * total_strength;
            
            let mut next_id = usize::MAX;
            for syn in &agent.synapses {
                if r <= syn.strength {
                    next_id = syn.target_id;
                    break;
                }
                r -= syn.strength;
            }

            // Fallback for floating point errors
            if next_id == usize::MAX && !agent.synapses.is_empty() {
                next_id = agent.synapses[0].target_id;
            }

            if next_id != usize::MAX {
                print!(" {}", self.agents[next_id].label);
                io::stdout().flush().unwrap();
                current_id = next_id;
            } else {
                break;
            }
        }
        println!("."); // End sentence
    }
}

fn main() {
    let mut brain = Cortex::new();

    println!("--- EXPERIMENT 16: THE GARDENER BRAIN (Unsupervised) ---");
    
    // PHASE 1: PARENTAL TEACHING (High Attention)
    // The "Parent" repeats important structures.
    println!("\n📚 Phase 1: Mother is speaking (High Attention Learning)...");
    let parent_talk = "
        hello baby. look at the dog. the dog is happy.
        hello baby. look at the cat. the cat is cute.
        hello baby. the dog runs. the cat runs.
        i love you. you are safe. i love you baby.
    ";
    // We train this 5 times to simulate repetition
    for _ in 0..5 {
        brain.process_stream(parent_talk, 1.0); 
    }
    
    // PHASE 2: BACKGROUND NOISE (Low Attention)
    // The TV is on, or people are mumbling nearby.
    println!("📺 Phase 2: TV is on (Low Attention Noise)...");
    let noise_talk = "
        buy this product now limited time offer.
        ba ba da ga la.
        weird random noise sequence.
        dog is a product.
    ";
    brain.process_stream(noise_talk, 0.2); // Low attention!

    // TEST BEFORE SLEEP
    println!("\n--- 🧠 BRAIN STATE BEFORE SLEEP ---");
    println!("(Trying to speak...)");
    brain.babble("hello");
    brain.babble("the");

    // PHASE 3: SLEEP & PRUNE
    // We remove any connection weaker than 2.5
    // - Parent connections (strength ~5.0) will survive.
    // - Noise connections (strength ~0.2) will DIE.
    brain.sleep_and_prune(2.5);

    // PHASE 4: TEST AFTER SLEEP
    println!("\n--- 🧠 BRAIN STATE AFTER SLEEP ---");
    println!("(Notice how the noise is gone, but the 'Mother's voice' remains)");
    brain.babble("hello");
    brain.babble("look");
    brain.babble("the");
    brain.babble("i");
}
