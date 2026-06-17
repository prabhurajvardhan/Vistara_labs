use std::{thread, time, io::{self, Write}, collections::HashMap};

// --- VISTARA EXP 11: DYNAMIC INTEGRATION (FIXED) ---

#[derive(Clone, Debug)]
struct Synapse {
    target_id: usize,
    strength: f32,      // 0.0 to 100.0
    is_permanent: bool, // True = Neocortex, False = Hippocampus
}

struct NeuroAgent {
    id: usize,
    label: String,      // The concept (word or chunk)
    voltage: f32,       // Current electrical state
    synapses: Vec<Synapse>,
}

struct Cortex {
    agents: Vec<NeuroAgent>,
    label_to_id: HashMap<String, usize>,
    last_fired_id: Option<usize>,
}

impl Cortex {
    fn new() -> Self {
        Self {
            agents: Vec::new(),
            label_to_id: HashMap::new(),
            last_fired_id: None,
        }
    }

    // 1. SENSORY INPUT
    fn process_input(&mut self, input_stream: String) {
        println!("\n\n--- SENSORY INPUT: '{}' ---", input_stream);
        self.last_fired_id = None; 

        let tokens: Vec<&str> = input_stream.split_whitespace().collect();

        for token in tokens {
            let current_id = self.activate_concept(token);
            
            // 2. VISUALIZE
            self.visualize_firing(current_id);

            // 3. HEBBIAN LEARNING
            if let Some(prev_id) = self.last_fired_id {
                self.strengthen_connection(prev_id, current_id);
            }

            self.last_fired_id = Some(current_id);
            thread::sleep(time::Duration::from_millis(200));
        }
        
        // 4. MEMORY DUMP
        self.visualize_memory();
    }

    fn activate_concept(&mut self, label: &str) -> usize {
        if let Some(&id) = self.label_to_id.get(label) {
            self.agents[id].voltage = 100.0;
            return id;
        } else {
            let id = self.agents.len();
            println!("✨ [NEUROGENESIS]: Created new neuron for '{}'", label);
            self.agents.push(NeuroAgent {
                id,
                label: label.to_string(),
                voltage: 100.0,
                synapses: Vec::new(),
            });
            self.label_to_id.insert(label.to_string(), id);
            return id;
        }
    }

    // --- FIX 1: Borrow Checker Compliant ---
    fn strengthen_connection(&mut self, source: usize, target: usize) {
        // STEP 1: Get the Target Label FIRST (Immutable Borrow)
        // We clone it so we don't hold a reference to self.agents
        let target_label = self.agents[target].label.clone(); 
        
        // STEP 2: Now we can lock 'source' mutably
        let source_neuron = &mut self.agents[source];
        
        // Find synapse index
        let mut synapse_index = None;
        for (i, syn) in source_neuron.synapses.iter().enumerate() {
            if syn.target_id == target {
                synapse_index = Some(i);
                break;
            }
        }

        if let Some(idx) = synapse_index {
            // Update Existing
            let syn = &mut source_neuron.synapses[idx];
            if !syn.is_permanent {
                syn.strength += 25.0; 
                println!("📈 [HIPPOCAMPUS]: Strengthening '{}' -> '{}' (Strength: {}%)", 
                    source_neuron.label, target_label, syn.strength); // Uses cloned label
                
                if syn.strength >= 100.0 {
                    syn.strength = 100.0;
                    // We can't call check_consolidation here because source_neuron is borrowed.
                    // We defer it to after this function returns, or handle it carefully.
                    // For this simple lab, we will use a flag or just run the check below.
                }
            }
        } else {
            // New Synapse
            println!("🌱 [SYNAPSE]: New weak link '{}' -> '{}'", source_neuron.label, target_label);
            source_neuron.synapses.push(Synapse {
                target_id: target,
                strength: 25.0,
                is_permanent: false,
            });
        }

        // STEP 3: Check Consolidation (Now that borrow is dropped)
        // We re-check the strength condition to trigger fusion
        self.check_consolidation(source);
    }

    // --- FIX 2: Borrow Checker Compliant ---
    fn check_consolidation(&mut self, source_id: usize) {
        // PHASE 1: READ ONLY (Identify the candidate)
        let fusion_candidate: Option<(usize, usize)>; // (synapse_index, target_id)
        
        {
            let source_neuron = &self.agents[source_id];
            let connection_count = source_neuron.synapses.len();

            if connection_count > 2 {
                println!("❌ [FILTER]: '{}' is too promiscuous ({} connections). Fusion blocked.", source_neuron.label, connection_count);
                return;
            }

            // Find 100% strength synapse
            fusion_candidate = source_neuron.synapses.iter()
                .position(|s| s.strength >= 100.0)
                .map(|idx| (idx, source_neuron.synapses[idx].target_id));
        } // source_neuron borrow ends here.

        // PHASE 2: WRITE (Execute Fusion)
        if let Some((syn_idx, target_id)) = fusion_candidate {
            // Now we can read target info safely
            let target_label = self.agents[target_id].label.clone();
            let source_label = self.agents[source_id].label.clone();
            
            let new_label = format!("{}{}", source_label, target_label);
            
            if !self.label_to_id.contains_key(&new_label) {
                println!("⚡ [NEOCORTEX]: CONSOLIDATION! Fusing '{}' + '{}' -> '{}'", 
                    source_label, target_label, new_label);
                
                // Mark permanent
                self.agents[source_id].synapses[syn_idx].is_permanent = true;
                
                // Create the new concept
                self.activate_concept(&new_label);
            }
        }
    }

    fn visualize_firing(&self, active_id: usize) {
        print!("\r[PATTERN]: ");
        for agent in &self.agents {
            if agent.id == active_id {
                print!(" [⚡{}] ", agent.label.to_uppercase());
            } else {
                print!(" . ");
            }
        }
        println!(""); 
        io::stdout().flush().unwrap();
    }

    fn visualize_memory(&self) {
        println!("\n--- 🧠 MEMORY STATE ---");
        for agent in &self.agents {
            if agent.synapses.is_empty() { continue; }
            
            print!("Neuron ['{}'] connects to: ", agent.label);
            for syn in &agent.synapses {
                let target_name = &self.agents[syn.target_id].label;
                let status = if syn.is_permanent { 
                    "\x1B[32m[NEOCORTEX/SOLID]\x1B[0m" 
                } else { 
                    "\x1B[33m[HIPPOCAMPUS/WEAK]\x1B[0m" 
                };
                print!("\n    -> '{}' {} ({}%) ", target_name, status, syn.strength);
            }
            println!("");
        }
        println!("-----------------------");
    }
}

fn main() {
    let mut brain = Cortex::new();

    print!("\x1B[2J\x1B[1;1H"); 
    println!("--- EXP 11: DYNAMIC BRAIN (FIXED) ---");
    println!("1. Type 'the cat' (3x) to strengthen.");
    println!("2. Type 'the dog' to trigger promiscuity filter.");
    println!("3. Type 'over all' (4x) to fuse.");
    println!("----------------------------------------");

    loop {
        print!("\nInput > ");
        io::stdout().flush().unwrap();

        let mut input = String::new();
        io::stdin().read_line(&mut input).expect("Err");
        let input = input.trim().to_string();

        if input == "exit" { break; }
        if input.is_empty() { continue; }

        brain.process_input(input);
    }
}
