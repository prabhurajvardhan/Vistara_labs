use std::{thread, time, io::{self, Write}};
use rand::Rng;

// --- THE ATOM: NEURO-AGENT ---
#[derive(Clone, Debug)]
struct NeuroAgent {
    id: usize,
    voltage: i32,
    threshold: i32,
    is_firing: bool,
    synapses: Vec<(usize, i32)>, 
}

impl NeuroAgent {
    fn new(id: usize) -> Self {
        Self {
            id,
            voltage: 0,
            threshold: 50,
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
    fn new(size: usize) -> Self {
        let mut rng = rand::thread_rng();
        let mut agents = Vec::new();

        // 1. Spawn Agents
        for i in 0..size {
            agents.push(NeuroAgent::new(i));
        }

        // 2. Wire them (Randomly)
        for i in 0..size {
            for _ in 0..3 {
                let target = rng.gen_range(0..size);
                if target != i {
                    agents[i].synapses.push((target, rng.gen_range(10..30))); 
                }
            }
        }
        Self { agents, size }
    }

    fn tick(&mut self) {
        // Step A: Calculate Inputs
        let mut voltage_updates = vec![0; self.size];
        
        for agent in &self.agents {
            if agent.is_firing {
                for (target, strength) in &agent.synapses {
                    voltage_updates[*target] += *strength;
                }
            }
        }

        // Step B: Update & Fire
        for (i, agent) in self.agents.iter_mut().enumerate() {
            agent.voltage += voltage_updates[i];
            
            if agent.voltage >= agent.threshold {
                agent.is_firing = true;
                agent.voltage = 0; // Reset
            } else {
                agent.is_firing = false;
                agent.voltage = (agent.voltage as f32 * 0.8) as i32; // Fast Decay
            }
        }
    }

    // Convert Letter -> Location (Spatial Encoding)
    fn inject_input(&mut self, letter: char) {
        let index = (letter as usize) % self.size; 
        self.agents[index].voltage += 100; // Force Fire
    }

    fn render(&self) {
        // Termux Clear Screen Code
        print!("\x1B[2J\x1B[1;1H"); 
        println!("--- VISTARA LIVE MONITOR ---");
        
        let width = 10;
        for i in 0..self.size {
            if i % width == 0 { println!(); }
            
            if self.agents[i].is_firing {
                print!("⚡ "); 
            } else if self.agents[i].voltage > 10 {
                print!(" . "); 
            } else {
                print!("   "); 
            }
        }
        println!("\n------------------------------");
        println!("Type a word to visualize pattern:");
    }
}

fn main() {
    let mut brain = Cortex::new(100); // 10x10 Grid

    loop {
        // 1. Render the waiting brain
        brain.render();
        print!("> ");
        io::stdout().flush().unwrap();

        // 2. Get User Input
        let mut input = String::new();
        io::stdin().read_line(&mut input).expect("Failed to read");
        let input = input.trim();

        if input == "exit" { break; }

        // 3. Process the Pattern
        for char in input.chars() {
            // A. Inject the signal
            brain.inject_input(char);
            
            // B. Let it ripple for a few frames (Time Encoding)
            for _ in 0..4 {
                brain.tick();
                brain.render();
                println!("Processing Input: '{}'", char);
                thread::sleep(time::Duration::from_millis(100));
            }
        }
        
        // 4. Cool down (let the brain reset)
        for _ in 0..5 {
            brain.tick();
            brain.render();
            println!("Cooling down...");
            thread::sleep(time::Duration::from_millis(100));
        }
    }
}
