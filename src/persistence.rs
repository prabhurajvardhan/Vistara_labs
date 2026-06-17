use std::{thread, time, io::{self, Write}};
use rand::Rng;

// --- VISTARA EXP 2: TEMPORAL SUMMATION ---

#[derive(Clone, Debug)]
struct NeuroAgent {
    id: usize,
    voltage: i32,     // Instant electricity (Action Potential)
    calcium_trace: i32, // Short-term chemical memory (The "Ghost")
    threshold: i32,
}

impl NeuroAgent {
    fn new(id: usize) -> Self {
        Self {
            id,
            voltage: 0,
            calcium_trace: 0, // Starts empty
            threshold: 50,
        }
    }
}

struct Cortex {
    agents: Vec<NeuroAgent>,
    size: usize,
}

impl Cortex {
    fn new(size: usize) -> Self {
        let mut agents = Vec::new();
        for i in 0..size {
            agents.push(NeuroAgent::new(i));
        }
        Self { agents, size }
    }

    fn tick(&mut self) {
        for agent in self.agents.iter_mut() {
            // 1. If Firing, boost the "Memory Trace" (Calcium Influx)
            if agent.voltage >= agent.threshold {
                agent.calcium_trace += 20; // Build up memory
                if agent.calcium_trace > 100 { agent.calcium_trace = 100; } // Max saturation
                agent.voltage = 0; // Reset fire
            } else {
                // 2. Decay the Voltage (Fast)
                agent.voltage = (agent.voltage as f32 * 0.5) as i32; 
            }

            // 3. Decay the Memory Trace (Slow)
            // This is the "Hippocampal Fade"
            if agent.calcium_trace > 0 {
                agent.calcium_trace -= 1; // Fades slowly (1 tick at a time)
            }
        }
    }

    fn inject_input(&mut self, letter: char) {
        let index = (letter as usize) % self.size; 
        self.agents[index].voltage += 60; // Trigger a fire
    }

    fn render(&self) {
        print!("\x1B[2J\x1B[1;1H"); 
        println!("--- EXP 2: HIPPOCAMPAL PERSISTENCE ---");
        println!("Type a letter ONCE vs MULTIPLE times to see memory duration.\n");
        
        let width = 10;
        for i in 0..self.size {
            if i % width == 0 { println!(); }
            
            let agent = &self.agents[i];
            
            if agent.voltage >= agent.threshold {
                print!("⚡ "); // Firing NOW
            } else if agent.calcium_trace > 80 {
                print!("█ "); // Strong Memory (Solid)
            } else if agent.calcium_trace > 40 {
                print!("▒ "); // Fading Memory
            } else if agent.calcium_trace > 10 {
                print!("░ "); // Weak Trace
            } else {
                print!("· "); // Empty
            }
        }
        println!("\n------------------------------");
    }
}

fn main() {
    let mut brain = Cortex::new(100);

    // Run in a separate thread so visual loop doesn't block input
    let mut input_buffer = String::new();

    loop {
        brain.render();
        println!("Current Input Buffer: {}", input_buffer);
        println!("(Type keys + Enter. Try 'a' vs 'aaaaa')");
        
        // Non-blocking input trick for Termux is hard, 
        // so we use a simple "Burst" mode here.
        print!("> ");
        io::stdout().flush().unwrap();
        
        let mut input = String::new();
        io::stdin().read_line(&mut input).expect("Failed");
        let input = input.trim();
        if input == "exit" { break; }

        // Process the burst
        for char in input.chars() {
            brain.inject_input(char);
            // Run a few ticks to let it process
            brain.tick();
            brain.tick();
        }

        // WATCH THE DECAY (The Experiment)
        // We run 50 frames to watch the memory fade away
        for _ in 0..50 {
            brain.tick();
            brain.render();
            println!("Watching Memory Decay...");
            thread::sleep(time::Duration::from_millis(100));
        }
    }
}
