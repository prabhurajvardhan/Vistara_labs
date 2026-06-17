use std::collections::HashMap;
use std::fs::File;
use std::io::{self, BufRead, BufReader, Write};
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
    synapses: Vec<Synapse>,
    activation_count: u32,
}

struct Cortex {
    agents: Vec<NeuroAgent>,
    label_to_id: HashMap<String, usize>,
    rng_state: u64,
}

impl Cortex {
    fn new() -> Self {
        let start = SystemTime::now().duration_since(UNIX_EPOCH).unwrap().as_millis();
        Self {
            agents: Vec::new(),
            label_to_id: HashMap::new(),
            rng_state: start as u64,
        }
    }

    fn random_float(&mut self) -> f32 {
        self.rng_state = (self.rng_state.wrapping_mul(6364136223846793005)).wrapping_add(1);
        let x = (self.rng_state >> 32) as u32;
        (x as f32) / (u32::MAX as f32)
    }

    fn get_or_birth_neuron(&mut self, label: &str) -> usize {
        let label_cleaned = label.trim().to_lowercase();
        // 🟢 PATCH 1: Aggressive cleaning. "Hello!" becomes "hello".
        let label_cleaned = label_cleaned.replace(&['(', ')', '"', '\'', '.', ',', '!', '?', ';', ':', '_', '-'][..], "");
        
        if label_cleaned.is_empty() { return usize::MAX; }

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

    // --- IMMORTALITY: SAVE SYSTEM ---
    fn save_brain(&self, filename: &str) {
        println!("💾 Saving Cortex to '{}'...", filename);
        let mut file = File::create(filename).expect("Could not create save file");
        
        writeln!(file, "VISTARA-V1").unwrap();

        for agent in &self.agents {
            let mut line = format!("{}|{}|{}|", agent.id, agent.label, agent.activation_count);
            let synapse_strings: Vec<String> = agent.synapses.iter()
                .map(|s| format!("{}:{:.3}", s.target_id, s.strength))
                .collect();
            line.push_str(&synapse_strings.join(","));
            writeln!(file, "{}", line).unwrap();
        }
        println!("✅ Brain Freezed Successfully.");
    }

    // --- IMMORTALITY: LOAD SYSTEM ---
    fn load_brain(&mut self, filename: &str) -> bool {
        if !Path::new(filename).exists() {
            println!("📂 No saved brain found at '{}'. Starting fresh.", filename);
            return false;
        }

        println!("⚡ Thawing Cortex from '{}'...", filename);
        let file = File::open(filename).expect("Could not open file");
        let reader = BufReader::new(file);
        let mut lines = reader.lines();

        if let Some(Ok(header)) = lines.next() {
            if header != "VISTARA-V1" {
                println!("❌ Error: Incompatible Brain Format.");
                return false;
            }
        }

        for line in lines {
            if let Ok(content) = line {
                let parts: Vec<&str> = content.split('|').collect();
                if parts.len() < 4 { continue; }

                let id: usize = parts[0].parse().unwrap();
                let label = parts[1].to_string();
                let activation: u32 = parts[2].parse().unwrap();
                let synapse_data = parts[3];

                let mut synapses = Vec::new();
                if !synapse_data.is_empty() {
                    for s_str in synapse_data.split(',') {
                        let s_parts: Vec<&str> = s_str.split(':').collect();
                        if s_parts.len() == 2 {
                            synapses.push(Synapse {
                                target_id: s_parts[0].parse().unwrap(),
                                strength: s_parts[1].parse().unwrap(),
                            });
                        }
                    }
                }

                let neuron = NeuroAgent { id, label: label.clone(), synapses, activation_count: activation };
                self.label_to_id.insert(label, id);
                if self.agents.len() <= id {
                    self.agents.resize(id + 1, neuron.clone());
                }
                self.agents[id] = neuron;
            }
        }
        println!("✅ Resurrection Complete. {} Neurons online.", self.agents.len());
        return true;
    }

    fn digest_book(&mut self, filename: &str) {
        println!("📖 Digesting '{}'...", filename);
        let file = match File::open(filename) {
            Ok(f) => f,
            Err(_) => { println!("❌ Error: File not found."); return; }
        };

        let reader = BufReader::new(file);
        let mut previous_id = usize::MAX;

        for line in reader.lines() {
            if let Ok(text) = line {
                let words: Vec<&str> = text.split_whitespace().collect();
                for word in words {
                    let current_id = self.get_or_birth_neuron(word);
                    if current_id == usize::MAX { continue; }
                    if previous_id != usize::MAX {
                        self.strengthen_connection(previous_id, current_id);
                    }
                    previous_id = current_id;
                }
            }
        }
    }

    fn strengthen_connection(&mut self, source: usize, target: usize) {
        let mut found = false;
        for syn in &mut self.agents[source].synapses {
            if syn.target_id == target {
                syn.strength += 1.0;
                found = true;
                break;
            }
        }
        if !found {
            self.agents[source].synapses.push(Synapse { target_id: target, strength: 1.0 });
        }
    }

    fn generate_story_with_thalamus(&mut self, start_word: &str, length: usize) {
        let start_id = match self.label_to_id.get(&start_word.to_lowercase()) {
            Some(&id) => id, 
            None => { println!("(Unknown concept '{}')", start_word); return; }
        };

        print!("\n🧠 VISTARA: \"{}", start_word);
        io::stdout().flush().unwrap();
        
        let mut current_id = start_id;
        let thalamus_focus_id = start_id; 

        for _ in 0..length {
            let r_raw = self.random_float();
            let agent = &self.agents[current_id];
            if agent.synapses.is_empty() { break; }

            let mut candidates: Vec<(usize, f32)> = Vec::new();
            let mut total_weight = 0.0;

            for syn in &agent.synapses {
                let mut weight = syn.strength;
                let focus_agent = &self.agents[thalamus_focus_id];
                for focus_syn in &focus_agent.synapses {
                    if focus_syn.target_id == syn.target_id {
                        // 🟢 PATCH 2: High Gravity. Forces the brain to stay on topic.
                        weight *= 10.0; 
                        break;
                    }
                }
                candidates.push((syn.target_id, weight));
                total_weight += weight;
            }

            let mut r = r_raw * total_weight;
            let mut next_id = usize::MAX;
            for (id, w) in candidates {
                if r <= w { next_id = id; break; }
                r -= w;
            }
            if next_id == usize::MAX && !agent.synapses.is_empty() { next_id = agent.synapses[0].target_id; }

            if next_id != usize::MAX {
                print!(" {}", self.agents[next_id].label);
                io::stdout().flush().unwrap();
                current_id = next_id;
            } else { break; }
        }
        println!("...\""); 
    }
}

fn main() {
    let mut brain = Cortex::new();
    // 🟢 CHANGE: We now save to a new file
    let brain_file = "chat_brain.vis";

    // 1. TRY TO LOAD EXISTING BRAIN
    if !brain.load_brain(brain_file) {
        // 2. IF NO BRAIN, TRAIN NEW ONE
        println!("🌱 Starting fresh training sequence...");
        // 🟢 CHANGE: We read chat.txt, not story.txt
        brain.digest_book("huge_chat.txt");
        
        // 3. SAVE FOR NEXT TIME
        brain.save_brain(brain_file);
    } else {
        println!("🚀 Brain loaded instantly! No reading required.");
    }

    // 4. TEST INTELLIGENCE (Using Chat triggers)
    brain.generate_story_with_thalamus("hello", 10);
    brain.generate_story_with_thalamus("what", 10);
    brain.generate_story_with_thalamus("tell", 10);
}
