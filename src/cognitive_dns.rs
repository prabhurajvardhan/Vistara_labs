use std::collections::HashMap;
use std::io::{self, Write, BufRead, BufReader};
use std::fs::File;

// --- THE BIOLOGICAL ATOM ---
#[derive(Clone, Debug)]
struct Synapse {
    target_id: usize,
    strength: f32,
}

#[derive(Clone, Debug)]
struct NeuroAgent {
    synapses: Vec<Synapse>,
    voltage: f32,
}

struct VistaraCortex {
    pool: Vec<NeuroAgent>, 
    word_to_sdr: HashMap<String, Vec<usize>>,
    pool_size: usize,
    // High-speed plasticity buffer
    plastic_synapses: Vec<HashMap<usize, f32>>,
}

impl VistaraCortex {
    fn new(size: usize) -> Self {
        let mut plastic = Vec::with_capacity(size);
        for _ in 0..size { plastic.push(HashMap::with_capacity(32)); }
        
        Self { 
            pool: Vec::new(), 
            word_to_sdr: HashMap::new(), 
            pool_size: size,
            plastic_synapses: plastic,
        }
    }

    // --- SPATIAL ENCODING (Word -> Pattern) ---
    fn encode(&mut self, word: &str) -> Vec<usize> {
        let clean = word.to_lowercase().replace(&['.', ',', '?', '!', '"', '(', ')'][..], "");
        if clean.is_empty() { return vec![]; }
        
        if let Some(pattern) = self.word_to_sdr.get(&clean) {
            return pattern.clone();
        }

        let mut pattern = Vec::new();
        let mut h = u64_hash(&clean);
        while pattern.len() < 40 {
            h = (h.wrapping_mul(6364136223846793005)).wrapping_add(1);
            let id = (h as usize) % self.pool_size;
            if !pattern.contains(&id) { pattern.push(id); }
        }
        pattern.sort();
        self.word_to_sdr.insert(clean, pattern.clone());
        pattern
    }

    // --- PREDICTIVE TRAINING (A -> B physical wiring) ---
    fn train(&mut self, filename: &str) {
        println!("🧠 VISTARA: Growing Predictive Neural Field...");
        let file = File::open(filename).expect("huge_chat.txt missing");
        let reader = BufReader::new(file);

        let mut line_count = 0;
        for line in reader.lines() {
            if let Ok(text) = line {
                let mut last_sdr: Vec<usize> = Vec::new();
                for word in text.split_whitespace() {
                    let current_sdr = self.encode(word);
                    if current_sdr.is_empty() { continue; }

                    if !last_sdr.is_empty() {
                        // PREDICTIVE WIRING: Last word's neurons wire to Current word's neurons
                        for &src in &last_sdr {
                            let targets: &mut HashMap<usize, f32> = &mut self.plastic_synapses[src];
                            for &tgt in &current_sdr {
                                *targets.entry(tgt).or_insert(0.0) += 1.0;
                            }
                        }
                    }
                    last_sdr = current_sdr;
                }
            }
            line_count += 1;
            if line_count % 10000 == 0 {
                print!("\r⚡ Sequencing line {}...", line_count);
                io::stdout().flush().ok();
            }
        }

        println!("\n🌙 [SLEEP]: Hard-wiring Temporal Causality...");
        for i in 0..self.pool_size {
            let mut crystallized = Vec::new();
            for (tid, strn) in self.plastic_synapses[i].drain() {
                if strn > 2.0 { // Pruning noise
                    crystallized.push(Synapse { target_id: tid, strength: strn });
                }
            }
            self.pool.push(NeuroAgent { synapses: crystallized, voltage: 0.0 });
        }
        println!("✅ VISTARA AWAKE. Predictive Memory Online.");
    }

    // --- COGNITIVE THOUGHT (Resonant Prediction) ---
    fn think(&mut self, input: &str) {
        let mut history = Vec::new();
        let words: Vec<&str> = input.split_whitespace().collect();

        // 1. PRIME THE BRAIN: Spark the whole user question
        for n in &mut self.pool { n.voltage = 0.0; }
        for w in &words {
            let pattern = self.encode(w);
            for &id in &pattern { self.pool[id].voltage += 100.0; }
        }

        print!("🧠 VISTARA: ");

        for _ in 0..12 {
            // 2. PREDICTION PULSE: Energy flows into the expected future pattern
            let mut future_voltages = vec![0.0; self.pool_size];
            for (src_id, neuron) in self.pool.iter().enumerate() {
                if neuron.voltage > 1.0 {
                    for syn in &neuron.synapses {
                        // Future patterns receive voltage weighted by predictive strength
                        future_voltages[syn.target_id] += neuron.voltage * (syn.strength / 40.0);
                    }
                }
            }

            // 3. COLLAPSE: Which word's SDR matches the future voltage field?
            let mut best_word = String::new();
            let mut max_match = 0.1;

            for (word, sdr) in &self.word_to_sdr {
                if history.contains(word) { continue; }
                
                let mut match_energy = 0.0;
                for &id in sdr { match_energy += future_voltages[id]; }

                // Hub inhibition (penalty for very common words)
                let bias = 1.0 / (sdr.len() as f32).sqrt(); 
                let score = match_energy * bias;

                if score > max_match {
                    max_match = score;
                    best_word = word.clone();
                }
            }

            if best_word.is_empty() { break; }

            print!("{} ", best_word);
            io::stdout().flush().ok();
            history.push(best_word.clone());

            // 4. TRANSITION: The predicted word becomes the new reality (Feedback)
            let winner_sdr = self.encode(&best_word);
            for n in &mut self.pool { n.voltage *= 0.1; } // Decay old state
            for &id in &winner_sdr { self.pool[id].voltage = 100.0; } // New stimulus
        }
        println!();
    }
}

fn u64_hash(s: &str) -> u64 {
    use std::collections::hash_map::DefaultHasher;
    let mut hasher = DefaultHasher::new();
    s.hash(&mut hasher);
    hasher.finish()
}

fn main() {
    let mut brain = VistaraCortex::new(10000); 
    brain.train("huge_chat.txt");

    println!("\n✅ PREDICTIVE DISTRIBUTED CORTEX ONLINE.");
    println!("Intelligence is now defined as physical anticipation.");

    loop {
        print!("\nYOU > ");
        io::stdout().flush().ok();
        let mut input = String::new();
        io::stdin().read_line(&mut input).ok();
        let clean = input.trim();
        if clean == "exit" { break; }
        brain.think(clean);
    }
}
