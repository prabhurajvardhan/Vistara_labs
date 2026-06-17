use std::io::{self, Write};
use rand::Rng;

// --- THE BIOLOGICAL ATOM ---
#[derive(Clone, Copy, Debug)]
struct Synapse {
    target_id: usize,
    strength: f32,
    delay: usize, 
}

struct NeuroAgent {
    id: usize,
    v_proximal: f32, // Sequence
    v_distal: f32,   // Intent/Context
    threshold: f32,
    synapses: Vec<Synapse>,
    last_fired: usize,
    layer: u8, // 0: Ear, 1: Mouth, 2: Associative, 3: PFC
}

struct VistaraBrain {
    pool: Vec<NeuroAgent>,
    in_flight: Vec<(usize, f32, usize, bool)>, 
    tick: usize,
}

impl VistaraBrain {
    fn new(size: usize) -> Self {
        let mut pool = Vec::with_capacity(size);
        let mut rng = rand::thread_rng();

        for i in 0..size {
            let layer = if i < 256 { 0 } else if i < 512 { 1 } else if i < 8000 { 2 } else { 3 };
            pool.push(NeuroAgent {
                id: i, v_proximal: 0.0, v_distal: 0.0, threshold: 80.0, synapses: Vec::new(), last_fired: 0, layer,
            });
        }

        // --- CORTICAL CONNECTOME (Reservoir) ---
        for i in 512..8000 {
            for _ in 0..15 {
                let target = rng.gen_range(0..size);
                let delay = rng.gen_range(1..5);
                pool[i].synapses.push(Synapse { target_id: target, strength: 5.0, delay });
            }
        }
        Self { pool, in_flight: Vec::new(), tick: 0 }
    }

    fn stimulate(&mut self, c: char, is_context: bool) {
        if is_context {
            // Context sparks the PFC Layer (3)
            let pfc_id = 8000 + (c as usize % 2000);
            self.pool[pfc_id].v_distal = 300.0; 
        } else {
            // Sequence sparks the Sensory Layer (0)
            let id = c as usize % 256;
            self.pool[id].v_proximal = 200.0;
        }
    }

    fn pulse(&mut self) -> Vec<usize> {
        self.tick += 1;
        let mut spikes = Vec::new();
        let mut rng = rand::thread_rng();

        // 1. STOCHASTIC RESONANCE (The Heartbeat)
        // A tiny bit of random energy keeps the brain "alive"
        for _ in 0..10 {
            let id = rng.gen_range(512..8000);
            self.pool[id].v_proximal += 5.0;
        }

        for n in &mut self.pool {
            // 2. DENDRITIC SHUNTING (Intent-Gated Integration)
            // If distal (intent) is high, the gate opens (threshold effectively drops)
            let gate = (n.v_distal / 50.0).max(0.1).min(5.0);
            let effective_voltage = n.v_proximal * gate;

            // Refractory Period Check (Wait 5 ticks before firing again)
            if self.tick - n.last_fired < 5 {
                n.v_proximal = 0.0;
                continue;
            }

            if effective_voltage >= n.threshold {
                spikes.push(n.id);
                n.v_proximal = 0.0;
                n.last_fired = self.tick;
            } else {
                n.v_proximal *= 0.90; // Sequence leaks fast
                n.v_distal *= 0.98;   // Context leaks very slow (Memory)
            }
        }

        // 3. PROPAGATION
        let mut arriving_p = vec![0.0; self.pool.len()];
        let mut arriving_d = vec![0.0; self.pool.len()];
        self.in_flight.retain(|&(target, strength, arrival, is_distal)| {
            if arrival <= self.tick {
                if is_distal { arriving_d[target] += strength; }
                else { arriving_p[target] += strength; }
                false
            } else { true }
        });

        for i in 0..self.pool.len() {
            self.pool[i].v_proximal += arriving_p[i];
            self.pool[i].v_distal += arriving_d[i];
        }

        // 4. TRANSMISSION
        for &src_id in &spikes {
            let is_pfc = self.pool[src_id].layer == 3;
            for i in 0..self.pool[src_id].synapses.len() {
                let syn = self.pool[src_id].synapses[i];
                self.in_flight.push((syn.target_id, syn.strength, self.tick + syn.delay, is_pfc));
            }
        }
        spikes
    }

    fn self_wire(&mut self, motor_char: char) {
        let motor_id = 256 + (motor_char as usize % 256);
        let mut candidates = Vec::new();
        for n in &self.pool {
            if n.last_fired > 0 && (self.tick - n.last_fired) < 30 {
                candidates.push((n.id, n.layer));
            }
        }
        for (src_id, layer) in candidates {
            let synapses = &mut self.pool[src_id].synapses;
            let weight = if layer == 3 { 60.0 } else { 20.0 };
            if let Some(s) = synapses.iter_mut().find(|s| s.target_id == motor_id) {
                s.strength = (s.strength + 15.0).min(200.0);
            } else if synapses.len() < 40 {
                synapses.push(Synapse { target_id: motor_id, strength: weight, delay: 1 });
            }
        }
    }
}

fn main() {
    let mut brain = VistaraBrain::new(10000);
    println!("✅ VISTARA V.60: RESONANT AGI BUILD ONLINE.");
    println!("Physics: Dendritic Shunting + Stochastic Resonance.");

    let mut training = true;
    loop {
        let mode = if training { "TRAIN" } else { "CHAT" };
        print!("\n[{}] YOU > ", mode);
        io::stdout().flush().ok();

        let mut input = String::new();
        io::stdin().read_line(&mut input).ok();
        let trimmed = input.trim();

        if trimmed == "CHAT" { training = false; continue; }
        if trimmed == "TRAIN" { training = true; continue; }
        if trimmed == "exit" { break; }

        if training {
            // SENSORY & INTENT INJECTION
            for c in trimmed.chars() {
                brain.stimulate(c, true); // Set the "Intent"
                brain.stimulate(c, false); // Spark the sequence
                for _ in 0..5 { brain.pulse(); }
            }
            print!("💡 TEACH RESPONSE > ");
            io::stdout().flush().ok();
            let mut resp = String::new();
            io::stdin().read_line(&mut resp).ok();
            for c in resp.trim().chars() {
                brain.self_wire(c); 
                let motor_id = 256 + (c as usize % 256);
                brain.pool[motor_id].v_proximal = 150.0;
                for _ in 0..12 { brain.pulse(); }
            }
        } else {
            for c in trimmed.chars() {
                brain.stimulate(c, true);
                brain.stimulate(c, false);
                for _ in 0..5 { brain.pulse(); }
            }
            print!("🧠 VISTARA > ");
            let mut count = 0;
            for _ in 0..500 {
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
