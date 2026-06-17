use std::{thread, time, io::{self, Write}, collections::HashMap};

// --- EXP 10: NEURAL CHUNKING WITH ENTROPY ---

#[derive(Clone, Debug)]
struct Synapse {
    target_id: usize,
    strength: i32, // Hebbian Weight (0-100)
}

struct NeuroAgent {
    id: usize,
    word: String,
    voltage: i32,
    threshold: i32,
    // The physical wires connecting this word to others
    synapses: Vec<Synapse>,
}

struct Cortex {
    agents: Vec<NeuroAgent>,
    // A quick map to find agent IDs by word (The "Index")
    word_to_id: HashMap<String, usize>,
    last_fired_id: Option<usize>,
}

impl Cortex {
    fn new() -> Self {
        let mut cortex = Self {
            agents: Vec::new(),
            word_to_id: HashMap::new(),
            last_fired_id: None,
        };
        
        // GENESIS: Implant the basic neurons
        cortex.birth_neuron("the");
        cortex.birth_neuron("over");
        cortex.birth_neuron("all");
        cortex.birth_neuron("percentage");
        cortex.birth_neuron("cat"); // Added to make 'the' promiscuous
        cortex.birth_neuron("dog"); // Added to make 'the' promiscuous
        
        // PRE-WIRE 'THE' (Simulating that 'the' is already common)
        // We connect 'the' to cat and dog so the brain knows it's a "loose" word
        cortex.force_connect("the", "cat");
        cortex.force_connect("the", "dog");
        
        cortex
    }

    fn birth_neuron(&mut self, word: &str) -> usize {
        let id = self.agents.len();
        self.agents.push(NeuroAgent {
            id,
            word: word.to_string(),
            voltage: 0,
            threshold: 50,
            synapses: Vec::new(),
        });
        self.word_to_id.insert(word.to_string(), id);
        id
    }

    fn force_connect(&mut self, from: &str, to: &str) {
        let from_id = *self.word_to_id.get(from).unwrap();
        let to_id = *self.word_to_id.get(to).unwrap();
        self.agents[from_id].synapses.push(Synapse { target_id: to_id, strength: 50 });
    }

    fn process_stream(&mut self, stream: &str) {
        println!("\n[🧠 CORTEX]: Processing '{}'", stream);
        self.last_fired_id = None; // Reset context

        // Simple tokenization for this demo (assuming we fixed Exp 8)
        // We simulate reading the stream word by word
        let words = vec!["the", "over", "all", "percentage"]; 

        for word in words {
            // 1. ACTIVATE NEURON
            if let Some(&current_id) = self.word_to_id.get(word) {
                print!("(⚡{}) ", word);
                io::stdout().flush().unwrap();
                thread::sleep(time::Duration::from_millis(100));

                // 2. HEBBIAN LEARNING (Grow Synapse)
                if let Some(prev_id) = self.last_fired_id {
                    self.strengthen_synapse(prev_id, current_id);
                }

                self.last_fired_id = Some(current_id);
            }
        }
        println!("\n-----------------------------");
    }

    fn strengthen_synapse(&mut self, source_id: usize, target_id: usize) {
        let source_neuron = &mut self.agents[source_id];
        
        // Check if connection exists
        let mut found = false;
        for syn in &mut source_neuron.synapses {
            if syn.target_id == target_id {
                syn.strength += 25; // Grow stronger
                if syn.strength > 100 { syn.strength = 100; }
                found = true;
                break;
            }
        }
        if !found {
            // New connection
            source_neuron.synapses.push(Synapse { target_id, strength: 25 });
        }

        // 3. THE CHECK (Entropy Filter)
        // We only fuse if the connection is strong AND EXCLUSIVE.
        self.check_for_fusion(source_id, target_id);
    }

    fn check_for_fusion(&mut self, source_id: usize, target_id: usize) {
        let source_neuron = &self.agents[source_id];
        
        // Find the specific synapse
        let synapse = source_neuron.synapses.iter().find(|s| s.target_id == target_id).unwrap();

        // CONDITION A: Strength must be Max (Critical Mass)
        if synapse.strength < 100 { return; }

        // CONDITION B: PROMISCUITY CHECK (The Fix!)
        // If the source neuron talks to TOO MANY people, don't fuse.
        // "The" talks to cat, dog, over... (Count > 2). It is promiscuous.
        // "Over" talks only to "all". (Count == 1). It is faithful.
        let connection_count = source_neuron.synapses.len();
        
        if connection_count > 2 {
            // print!("[❌ REJECT]: '{}' is too promiscuous. Won't fuse.", source_neuron.word);
            return; 
        }

        // If we passed both checks -> FUSE!
        let target_word = self.agents[target_id].word.clone();
        let new_concept = format!("{}{}", source_neuron.word, target_word);
        
        // Check if we already birthed this concept
        if !self.word_to_id.contains_key(&new_concept) {
            println!("\n✨ [NEUROGENESIS]: Fusing '{}' + '{}' -> '{}'", source_neuron.word, target_word, new_concept);
            self.birth_neuron(&new_concept);
        }
    }
}

fn main() {
    print!("\x1B[2J\x1B[1;1H"); 
    println!("--- EXP 10: NEURAL ENTROPY ---");
    println!("Pre-Loaded Knowledge: 'the' connects to [cat, dog].");
    println!("Goal: Fuse 'overall', but REJECT 'theover'.\n");

    let mut brain = Cortex::new();

    // Run the training loop 4 times
    for i in 1..=4 {
        println!("\n--- RUN {} ---", i);
        brain.process_stream("theoverallpercentage");
    }
}
