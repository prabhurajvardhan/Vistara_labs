use std::io::{self, Write};
use std::collections::HashMap;

// --- BIOLOGICAL STATE MACHINE ---
#[derive(PartialEq, Clone, Copy)]
enum BrainState {
    Train,
    Chat,
}

#[derive(Clone, Copy, Debug)]
struct Synapse {
    target_id: usize,
    strength: f32,
    delay: usize, 
}

struct NeuroAgent {
    id: usize,
    voltage: f32,
    synapses: Vec<Synapse>,
    // The chemical "tag" that remembers the question while you type the answer
    eligibility_trace: f32, 
}

struct VistaraBrain {
    pool: Vec<NeuroAgent>,
    in_flight: Vec<(usize, f32, usize)>, 
    tick: usize,
}

impl VistaraBrain {
    fn new(size: usize) -> Self {
        let mut pool = Vec::with_capacity(size);
        // We use a simple Xorshift for the "Initial Chaos" (Reservoir)
        let mut seed: u64 = 123456789;

        for i in 0..size {
            let mut synapses = Vec::new();
            // --- RESERVOIR GENESIS ---
            // We pre-wire the "Hidden neurons" (512+) into a random web
            if i >= 512 {
                for _ in 0..15 {
                    seed ^= seed << 13;
                    seed ^= seed >> 7;
                    seed ^= seed << 17;
                    let target = (seed as usize) % size;
                    let delay = (seed % 5) as usize + 1;
                    synapses.push(Synapse {
                        target_id: target,
                        strength: 5.0,
                        delay,
                    });
                }
            }

            pool.push(NeuroAgent {
                id: i,
                voltage: 0.0,
                synapses,
                eligibility_trace: 0.0,
            });
        }
        Self { pool, in_flight: Vec::new(), tick: 0 }
    }

    fn pulse(&mut self) -> Vec<usize> {
        self.tick += 1;
        let mut spikes = Vec::new();

        // 1. INTEGRATION
        for n in &mut self.pool {
            if n.voltage >= 100.0 {
                spikes.push(n.id);
                n.voltage = 0.0;
                n.eligibility_trace = 1.0; // Tag this neuron as "active context"
            } else {
                n.voltage *= 0.95; // Leak
                n.eligibility_trace *= 0.995; // The "Memory" of the question
            }
        }

        // 2. SIGNAL PROPAGATION
        let mut arriving = vec![0.0; self.pool.len()];
        self.in_flight.retain(|&(target, strength, arrival)| {
            if arrival <= self.tick {
                arriving[target] += strength;
                false
            } else { true }
        });
        for (idx, v) in arriving.iter().enumerate() {
            self.pool[idx].voltage += v;
        }

        // 3. SYNAPTIC TRANSMISSION
        for &src in &spikes {
            for i in 0..self.pool[src].synapses.len() {
                let syn = self.pool[src].synapses[i];
                self.in_flight.push((syn.target_id, syn.strength, self.tick + syn.delay));
            }
        }

        spikes
    }

    // --- BIOLOGICAL ASSOCIATION ---
    // Links the "Current Liquid State" (The question) to a "Motor Action" (The answer)
    fn associate(&mut self, motor_char: char) {
        let motor_id = 256 + (motor_char as usize % 256);
        let mut connections_to_grow = Vec::new();

        for n in &self.pool {
            // If the neuron is still "Vibrating" from the question
            if n.eligibility_trace > 0.1 && n.id != motor_id {
                connections_to_grow.push(n.id);
            }
        }

        for src_id in connections_to_grow {
            let synapses = &mut self.pool[src_id].synapses;
            if let Some(s) = synapses.iter_mut().find(|s| s.target_id == motor_id) {
                s.strength = (s.strength + 15.0).min(100.0);
            } else if synapses.len() < 50 {
                synapses.push(Synapse { target_id: motor_id, strength: 25.0, delay: 1 });
            }
        }
    }
}

fn main() {
    let mut brain = VistaraBrain::new(2000); 
    let mut current_state = BrainState::Train;

    println!("✅ VISTARA V.52: LIQUID RESERVOIR ONLINE.");
    println!("Chaos Connectome: 22,500 random initial synapses.");

    loop {
        let state_label = if current_state == BrainState::Train { "TRAIN" } else { "CHAT" };
        print!("\n[{}] YOU > ", state_label);
        io::stdout().flush().ok();

        let mut input = String::new();
        io::stdin().read_line(&mut input).ok();
        let trimmed = input.trim();

        if trimmed == "TRAIN" { current_state = BrainState::Train; continue; }
        if trimmed == "CHAT" { current_state = BrainState::Chat; continue; }
        if trimmed == "STATUS" {
            let s: usize = brain.pool.iter().map(|n| n.synapses.len()).sum();
            println!("📊 Connectome: {} synapses.", s);
            continue;
        }
        if trimmed == "exit" { break; }

        match current_state {
            BrainState::Train => {
                // SENSORY INPUT (Splash the Reservoir)
                for c in trimmed.chars() {
                    let id = c as usize % 256;
                    brain.pool[id].voltage = 150.0;
                    for _ in 0..10 { brain.pulse(); }
                }

                print!("💡 TEACH RESPONSE > ");
                io::stdout().flush().ok();
                let mut resp = String::new();
                io::stdin().read_line(&mut resp).ok();
                
                for c in resp.trim().chars() {
                    brain.associate(c); // Associative Binding
                    for _ in 0..5 { brain.pulse(); }
                }
            }
            BrainState::Chat => {
                for c in trimmed.chars() {
                    let id = c as usize % 256;
                    brain.pool[id].voltage = 150.0;
                    for _ in 0..5 { brain.pulse(); }
                }

                print!("🧠 VISTARA > ");
                let mut count = 0;
                for _ in 0..200 {
                    let spikes = brain.pulse();
                    for id in spikes {
                        if id >= 256 && id < 512 && count < 50 {
                            print!("{}", (id - 256) as u8 as char);
                            io::stdout().flush().ok();
                            count += 1;
                        }
                    }
                }
                println!();
            }
        }
    }
}

fn u64_hash(s: &str) -> u64 {
    use std::collections::hash_map::DefaultHasher;
    use std::hash::{Hash, Hasher};
    let mut hasher = DefaultHasher::new();
    s.hash(&mut hasher);
    hasher.finish()
}
