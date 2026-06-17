use std::collections::{HashMap, HashSet};
use std::fs::File;
use std::io::{self, BufRead, BufReader, BufWriter, Write};
use std::path::Path;
use std::time::{SystemTime, UNIX_EPOCH};

// --- BIOLOGICAL STRUCTURES ---

#[derive(Clone, Debug)]
struct Synapse {
    target_id: usize,
    strength: f32,
}

#[derive(Clone, Debug)]
struct NeuroAgent {
    id: usize,
    label: String,
    synapses: Option<Vec<Synapse>>,
    is_response: bool, // TRUE if this neuron represents a whole response phrase
}

struct Cortex {
    agents: Vec<NeuroAgent>,
    label_to_id: HashMap<String, usize>,
    // TEMPORARY: To learn patterns
    pair_frequency: HashMap<String, u32>,
    rng_state: u64,
}

impl Cortex {
    fn new() -> Self {
        let start = SystemTime::now().duration_since(UNIX_EPOCH).unwrap_or_default().as_millis();
        Self {
            agents: Vec::new(),
            label_to_id: HashMap::new(),
            pair_frequency: HashMap::new(),
            rng_state: start as u64,
        }
    }

    fn random_float(&mut self) -> f32 {
        self.rng_state = (self.rng_state.wrapping_mul(6364136223846793005)).wrapping_add(1);
        let x = (self.rng_state >> 32) as u32;
        (x as f32) / (u32::MAX as f32)
    }

    // --- PHASE 1: LEARNING CONVERSATIONAL PAIRS ---
    // Instead of A->B word links, we learn Input_Line -> Output_Line links.
    fn learn_conversation_flow(&mut self, filename: &str) {
        println!("🧠 Analyzing conversation flow in '{}'...", filename);
        
        let file = match File::open(filename) { Ok(f) => f, Err(_) => return };
        let reader = BufReader::new(file);
        let lines: Vec<String> = reader.lines().filter_map(|l| l.ok()).collect();
        
        // We will treat each LINE as a "Concept".
        // Line N (Input) -> Line N+1 (Response)
        
        let mut prev_concept_id = usize::MAX;

        for line in lines {
            let clean = line.trim().to_lowercase().replace(&['.', ',', '?', '!', '"'][..], "");
            if clean.is_empty() { continue; }

            // 1. Create a Neuron for the WHOLE PHRASE (Chunking)
            // This represents the "Meaning" of the sentence.
            // For very long sentences, we might just take the first few words to identify the topic.
            let words: Vec<&str> = clean.split_whitespace().collect();
            let chunk_label = if words.len() > 5 {
                // Take first 5 words as the "Gist"
                words[0..5].join("_") 
            } else {
                words.join("_")
            };

            let curr_concept_id = self.get_or_birth_neuron(&chunk_label, true);

            // 2. Link Previous Line -> Current Line (Call & Response)
            if prev_concept_id != usize::MAX {
                // This mimics: Hearing "Hi" triggers the memory of saying "Hello"
                self.strengthen_connection(prev_concept_id, curr_concept_id, 1.0);
            }

            prev_concept_id = curr_concept_id;
        }
        println!("✨ Cortex wired {} Conversational Concepts!", self.agents.len());
    }

    fn get_id(&self, label: &str) -> Option<usize> {
        self.label_to_id.get(label).cloned()
    }

    fn get_or_birth_neuron(&mut self, label: &str, is_resp: bool) -> usize {
        if let Some(&id) = self.label_to_id.get(label) {
            if self.agents[id].synapses.is_none() {
                self.agents[id].synapses = Some(Vec::new());
            }
            return id;
        }

        let id = self.agents.len();
        let neuron = NeuroAgent { 
            id, 
            label: label.to_string(), 
            synapses: Some(Vec::new()), 
            is_response: is_resp,
        };
        self.agents.push(neuron);
        self.label_to_id.insert(label.to_string(), id);
        id
    }

    fn strengthen_connection(&mut self, source: usize, target: usize, weight: f32) {
        if source >= self.agents.len() { return; }
        if self.agents[source].synapses.is_none() { self.agents[source].synapses = Some(Vec::new()); }
        
        let synapses = self.agents[source].synapses.as_mut().unwrap();
        let mut found = false;
        for syn in synapses.iter_mut() {
            if syn.target_id == target {
                syn.strength += weight;
                if syn.strength > 1000.0 { syn.strength = 1000.0; }
                found = true;
                break;
            }
        }
        if !found && weight > 0.0 {
            synapses.push(Synapse { target_id: target, strength: weight });
        }
    }

    // --- PHASE 2: UNDERSTANDING & RESPONDING ---
    fn react_conceptually(&mut self, user_input: &str) {
        let clean_input = user_input.trim().to_lowercase().replace(&['.', ',', '?', '!', '"'][..], "");
        let input_words: Vec<&str> = clean_input.split_whitespace().collect();
        
        if input_words.is_empty() { return; }

        println!("🧠 NLU: Searching for meaning of '{}'...", clean_input);

        // 1. PATTERN MATCHING (Fuzzy Search)
        // We look for a Concept Neuron that *matches* the user's input words.
        // We calculate an overlap score.
        
        let mut best_match_id = usize::MAX;
        let mut best_score = 0;

        for agent in &self.agents {
            // Split the agent's label back into words (it was stored as word_word_word)
            let agent_words: Vec<&str> = agent.label.split('_').collect();
            
            // Count overlaps
            let mut matches = 0;
            for w in &input_words {
                if agent_words.contains(w) {
                    matches += 1;
                }
            }

            // Reward exact phrase matches
            if agent.label.replace("_", " ") == clean_input {
                matches += 10;
            }

            if matches > best_score {
                best_score = matches;
                best_match_id = agent.id;
            }
        }

        if best_match_id == usize::MAX || best_score == 0 {
            println!("🧠 VISTARA: (I don't understand that concept yet)");
            return;
        }

        // 2. ACTIVATION (The Spark)
        // We found the concept representing the User's Input.
        // Now we follow the synapse to the RESPONSE Concept.
        
        let input_concept = &self.agents[best_match_id];
        println!("✨ RECOGNITION: Matches Memory '{}' (Score: {})", input_concept.label, best_score);
        
        print!("🧠 VISTARA: ");

        if let Some(syns) = &input_concept.synapses {
             // Pick the strongest response connected to this input
             if let Some(best_response) = syns.iter().max_by(|a, b| a.strength.partial_cmp(&b.strength).unwrap()) {
                 let response_id = best_response.target_id;
                 let response_text = self.agents[response_id].label.replace("_", " ");
                 println!("{}", response_text);
             } else {
                 println!("(...)");
             }
        } else {
             println!("(...)");
        }
    }

    fn save(&self, filename: &str) {
        let file = File::create(filename).expect("File error");
        let mut writer = BufWriter::new(file);
        writeln!(writer, "VISTARA-CONCEPT").ok();
        for agent in &self.agents {
            let syn_str = if let Some(syns) = &agent.synapses {
                syns.iter().filter(|s| s.strength > 0.5)
                    .map(|s| format!("{}:{:.1}", s.target_id, s.strength))
                    .collect::<Vec<String>>().join(",")
            } else { String::new() };
            writeln!(writer, "{}|{}|{}", agent.id, agent.label, syn_str).ok();
        }
        writer.flush().ok();
        println!("✅ Brain Saved.");
    }
    
    fn load(&mut self, filename: &str) -> bool {
        // Force re-learning for this experiment to visualize the wiring
        false 
    }
}

fn main() {
    let mut brain = Cortex::new();
    let data_file = "huge_chat.txt";
    
    // 1. LEARN (Wire Inputs to Outputs)
    brain.learn_conversation_flow(data_file);
    
    println!("\n✅ VISTARA ONLINE (Concept-Response Mode).");
    
    loop {
        print!("\nYOU > ");
        io::stdout().flush().ok();
        let mut input = String::new();
        io::stdin().read_line(&mut input).ok();
        let clean = input.trim();

        if clean == "exit" { break; }
        else { brain.react_conceptually(clean); }
    }
}

