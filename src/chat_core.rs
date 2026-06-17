use std::collections::{HashMap, HashSet, VecDeque};
use std::fs::{File, OpenOptions};
use std::io::{self, BufRead, Write};
use std::path::Path;
use rand::Rng; // Requirement: add `rand = "0.8"` to Cargo.toml

// --- VISTARA BIOLOGICAL ATOMS ---

#[derive(Clone, Debug)]
struct Synapse {
    target_id: usize,
    strength: f32,
}

#[derive(Clone, Debug)]
struct NeuroAgent {
    id: usize,
    label: String,
    voltage: f32,
    synapses: Vec<Synapse>,
    refractory: bool, // THE ANTI-LOOP FIX
}

struct Cortex {
    agents: Vec<NeuroAgent>,
    label_to_id: HashMap<String, usize>,
    sensory_neurons: HashSet<usize>, 
    motor_neurons: HashSet<usize>,   
}

impl Cortex {
    fn new() -> Self {
        Self {
            agents: Vec::new(),
            label_to_id: HashMap::new(),
            sensory_neurons: HashSet::new(),
            motor_neurons: HashSet::new(),
        }
    }

    fn get_or_birth_neuron(&mut self, label: &str, is_sensory: bool) -> usize {
        let label_cleaned = label.trim().to_lowercase();
        if let Some(&id) = self.label_to_id.get(&label_cleaned) {
            id
        } else {
            let id = self.agents.len();
            let neuron = NeuroAgent {
                id,
                label: label_cleaned.clone(),
                voltage: 0.0,
                synapses: Vec::new(),
                refractory: false,
            };
            self.agents.push(neuron);
            self.label_to_id.insert(label_cleaned, id);
            if is_sensory { self.sensory_neurons.insert(id); } 
            else { self.motor_neurons.insert(id); }
            id
        }
    }

    // --- UPGRADE 1: THE CLUSTER LEARNER (Concept Formation) ---
    fn learn(&mut self, input: &str, output: &str) {
        let in_id = self.get_or_birth_neuron(input, true);
        let out_id = self.get_or_birth_neuron(output, false);

        // 1. Wire Input -> Output
        self.agents[in_id].synapses.push(Synapse { target_id: out_id, strength: 100.0 });

        // 2. RETROSPECTIVE ASSOCIATION:
        // Look for "Friends" - other neurons that already point to this output
        let mut friends = Vec::new();
        for (idx, agent) in self.agents.iter().enumerate() {
            if idx == in_id { continue; }
            if agent.synapses.iter().any(|s| s.target_id == out_id) {
                friends.push(idx);
            }
        }

        // 3. WIRE CLUSTER: Connect Input <-> Friends
        for &f_id in &friends {
            println!("🔗 [ASSOCIATION]: '{}' linked to '{}' via common response '{}'", 
                     self.agents[in_id].label, self.agents[f_id].label, output);
            
            // Reciprocal wiring (Bi-directional)
            self.agents[in_id].synapses.push(Synapse { target_id: f_id, strength: 50.0 });
            self.agents[f_id].synapses.push(Synapse { target_id: in_id, strength: 50.0 });
        }

        self.save_to_disk(input, output);
    }

    // --- UPGRADE 2: THE ANTI-LOOP PROPAGATOR (Thought Cycle) ---
    fn propagate(&mut self, start_id: usize) {
        // Reset state for new thought cycle
        for a in &mut self.agents { 
            a.voltage = 0.0; 
            a.refractory = false; 
        }

        let mut queue = VecDeque::new();
        
        // Initial Spark
        self.agents[start_id].voltage = 100.0;
        queue.push_back(start_id);

        while let Some(current_id) = queue.pop_front() {
            // Refractory Rule: A neuron can only fire once per thought
            if self.agents[current_id].refractory { continue; }
            self.agents[current_id].refractory = true;

            let source_voltage = self.agents[current_id].voltage;
            
            // Spread energy to neighbors
            // We use a clone of synapses to satisfy the borrow checker
            let synapses = self.agents[current_id].synapses.clone();
            for syn in synapses {
                let transfer = source_voltage * (syn.strength / 100.0);
                self.agents[syn.target_id].voltage += transfer;
                
                // If the target hasn't fired yet, add to thought queue
                if !self.agents[syn.target_id].refractory {
                    queue.push_back(syn.target_id);
                }
            }
        }
    }

    // --- UPGRADE 3: THE STOCHASTIC SELECTOR (Human Selection) ---
    fn select_response(&self) -> Option<(String, f32)> {
        let mut rng = rand::thread_rng();
        
        // Collect candidates (Motor neurons with energy)
        let mut candidates: Vec<(usize, f32)> = self.motor_neurons.iter()
            .map(|&id| (id, self.agents[id].voltage))
            .filter(|&(_, v)| v > 0.0)
            .collect();

        if candidates.is_empty() { return None; }

        let total_voltage: f32 = candidates.iter().map(|(_, v)| v).sum();
        
        // Weighted Random Selection (Stochastic)
        let mut r = rng.gen_range(0.0..total_voltage);
        
        for (id, v) in candidates {
            if r <= v {
                let probability = (v / total_voltage) * 100.0;
                return Some((self.agents[id].label.clone(), probability));
            }
            r -= v;
        }
        None
    }

    fn save_to_disk(&self, i: &str, o: &str) {
        let mut file = OpenOptions::new().create(true).append(true).open("training_v2.txt").unwrap();
        let _ = writeln!(file, "{}|{}", i, o);
    }

    fn load_disk(&mut self) {
        if let Ok(file) = File::open("training_v2.txt") {
            let reader = io::BufReader::new(file);
            for line in reader.lines() {
                if let Ok(l) = line {
                    let p: Vec<&str> = l.split('|').collect();
                    if p.len() == 2 { self.learn(p[0], p[1]); }
                }
            }
        }
    }
}

fn main() {
    let mut brain = Cortex::new();
    brain.load_disk();

    println!("\n--- VISTARA EXP 15: STOCHASTIC ASSOCIATIVE CORTEX ---");
    println!("Type words to spark thoughts. If unknown, teach the brain.");

    loop {
        print!("\nUser > ");
        io::stdout().flush().unwrap();
        let mut input = String::new();
        io::stdin().read_line(&mut input).unwrap();
        let input = input.trim();

        if input == "exit" { break; }

        if let Some(&id) = brain.label_to_id.get(&input.to_lowercase()) {
            brain.propagate(id);
            if let Some((reply, prob)) = brain.select_response() {
                println!("🧠 VISTARA: {}  [Probability Match: {:.1}%]", reply, prob);
            } else {
                println!("🌑 VISTARA: Path found, but no motor response activated.");
            }
        } else {
            println!("❓ VISTARA: No sensory neuron for '{}'.", input);
            print!("💡 TEACH: Response? > ");
            io::stdout().flush().unwrap();
            let mut resp = String::new();
            io::stdin().read_line(&mut resp).unwrap();
            brain.learn(input, resp.trim());
        }
    }
}
