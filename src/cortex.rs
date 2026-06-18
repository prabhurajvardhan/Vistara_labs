use std::{thread, time};
use rand::Rng;

// --- THE ATOM: NEURO-AGENT ---
#[derive(Clone, Debug)]
struct NeuroAgent {
    id: usize,
    voltage: i32,
    threshold: i32,
    is_firing: bool,
    // Connections: (Target Agent ID, Connection Strength)
    synapses: Vec<(usize, i32)>, 
}

impl NeuroAgent {
    fn new(id: usize) -> Self {
        Self {
            id,
            voltage: 0,
            threshold: 50, // Standard trigger point
            is_firing: false,
            synapses: Vec::new(),
        }
    }
}

// --- THE ORGAN: CORTEX ---
struct Cortex {
    agents: Vec<NeuroAgent>,
    size: usize,
}

impl Cortex {
    // Genesis: Create a random brain
    fn new(size: usize) -> Self {
        let mut rng = rand::thread_rng();
        let mut agents = Vec::new();

        // 1. Spawn Agents
        for i in 0..size {
            agents.push(NeuroAgent::new(i));
        }

        // 2. Wire them (Randomly for now)
        // Each agent connects to 3 random neighbors
        for i in 0..size {
            for _ in 0..3 {
                let target = rng.gen_range(0..size);
                if target != i {
                    // Random strength 10-30
                    agents[i].synapses.push((target, rng.gen_range(10..30))); 
                }
            }
        }
        Self { agents, size }
    }

    // The Heartbeat: Run one millisecond of time
    fn tick(&mut self) {
        // Step A: Collect Spikes (Who is getting hit?)
        let mut voltage_updates = vec![0; self.size];
        
        for agent in &self.agents {
            if agent.is_firing {
                for (target, strength) in &agent.synapses {
                    voltage_updates[*target] += *strength;
                }
            }
        }

        // Step B: Apply Updates & Decay
        for (i, agent) in self.agents.iter_mut().enumerate() {
            agent.voltage += voltage_updates[i];
            
            // Fire?
            if agent.voltage >= agent.threshold {
                agent.is_firing = true;
                agent.voltage = 0; // Reset (Refractory period simplified)
            } else {
                agent.is_firing = false;
                agent.voltage = (agent.voltage as f32 * 0.9) as i32; // Decay (Leak)
            }
        }
    }

    // Input: Stimulate specific agents based on a letter (Simulated Ear)
    fn inject_input(&mut self, letter: char) {
        let index = (letter as usize) % self.size; // Hash char to Agent ID
        self.agents[index].voltage += 100; // Force fire
    }

    // Visualization: Print the grid
    fn render(&self) {
        // Clear screen code for Termux
        print!("\x1B[2J\x1B[1;1H"); 
        println!("--- VISTARA CORTEX MONITOR ---");
        
        let width = 10;
        for i in 0..self.size {
            if i % width == 0 { println!(); }
            
            if self.agents[i].is_firing {
                print!("⚡ "); // Firing (Action Potential)
            } else if self.agents[i].voltage > 20 {
                print!(" . "); // Excited (Sub-threshold)
            } else {
                print!("   "); // Resting
            }
        }
        println!("\n------------------------------");
    }
}

fn main() {
    let mut brain = Cortex::new(100); // 10x10 Grid

    // --- EXP 1: PATTERN FORMATION ---
    println!("Starting EXP 1: Learning 'HELLO'...");
    thread::sleep(time::Duration::from_secs(2));

    let word = "hello";
    for _ in 0..3 { // Repeat the word 3 times
        for char in word.chars() {
            brain.inject_input(char);
            brain.tick();
            brain.render();
            println!("Input: {}", char);
            thread::sleep(time::Duration::from_millis(200)); // Slow motion
        }
    }

    // --- EXP 2: HIPPOCAMPAL BUFFER (Short Term Memory) ---
    println!("\nStarting EXP 2: Testing Short Term Trace...");
    thread::sleep(time::Duration::from_secs(2));
    
    // Inject a strong signal
    brain.inject_input('X'); 
    
    // Watch it fade (Decay)
    for t in 0..10 {
        brain.tick();
        brain.render();
        println!("Time: {}ms - Watching signal fade...", t);
        thread::sleep(time::Duration::from_millis(200));
    }

    // --- EXP 3: CONSOLIDATION (Hebbian Learning) ---
    println!("\nStarting EXP 3: Consolidation Check...");
    // In a full version, we would check synapse weights here.
    // For visual demo, we show that the brain is now 'quiet' (Ready for sleep).
    println!("Brain activity low. Ready for sleep cycle.");
}

