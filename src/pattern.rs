use std::{thread, time, io::{self, Write}};

// --- VISTARA EXP 3: SEQUENCE RECOGNITION ---

#[derive(Clone, Debug)]
struct Signal {
    strength: i32,
    ticks_remaining: usize, // The "Travel Time"
}

struct NeuroAgent {
    id: usize,
    label: char,        // For visualization ('R', 'U', etc.)
    voltage: i32,
    threshold: i32,
    // Outgoing Connections: (Target ID, Weight, DELAY)
    synapses: Vec<(usize, i32, usize)>, 
    // Incoming Signals waiting to arrive
    incoming_queue: Vec<Signal>, 
}

impl NeuroAgent {
    fn new(id: usize, label: char) -> Self {
        Self {
            id,
            label,
            voltage: 0,
            threshold: 90, // High threshold! Needs 4 inputs to fire.
            synapses: Vec::new(),
            incoming_queue: Vec::new(),
        }
    }
}

struct Cortex {
    agents: Vec<NeuroAgent>,
}

impl Cortex {
    fn new() -> Self {
        let mut agents = Vec::new();
        
        // LAYER 1: SENSORY INPUTS (ID 0-3)
        agents.push(NeuroAgent::new(0, 'R'));
        agents.push(NeuroAgent::new(1, 'U'));
        agents.push(NeuroAgent::new(2, 'S'));
        agents.push(NeuroAgent::new(3, 'T'));
        
        // LAYER 2: CONCEPT NEURON (ID 4)
        // This neuron represents the *idea* of "RUST"
        agents.push(NeuroAgent::new(4, 'Ω')); // Omega represents the Concept

        // --- THE WIRING (Polychronization) ---
        // We wire Layer 1 to Layer 2 with SPECIFIC DELAYS
        
        // 'R' (First letter) -> Needs longest delay to wait for others
        agents[0].synapses.push((4, 25, 4)); // Weight 25, Delay 4 ticks
        
        // 'U' (Second letter) -> Medium delay
        agents[1].synapses.push((4, 25, 3)); // Weight 25, Delay 3 ticks
        
        // 'S' (Third letter) -> Short delay
        agents[2].synapses.push((4, 25, 2)); // Weight 25, Delay 2 ticks
        
        // 'T' (Last letter) -> Arrives instantly
        agents[3].synapses.push((4, 25, 1)); // Weight 25, Delay 1 tick

        Self { agents }
    }

    fn tick(&mut self) {
        // Phase 1: Fire & Send Signals
        // We need to collect signals first to avoid "double borrowing" errors
        let mut new_signals: Vec<(usize, Signal)> = Vec::new();

        for agent in &mut self.agents {
            // FIRE?
            if agent.voltage >= agent.threshold || (agent.id < 4 && agent.voltage > 0) {
                // (Layer 1 agents fire if stimulated at all for this demo)
                
                for (target, weight, delay) in &agent.synapses {
                    new_signals.push((*target, Signal {
                        strength: *weight,
                        ticks_remaining: *delay,
                    }));
                }
                agent.voltage = 0; // Reset
            }
        }

        // Phase 2: Add new signals to queues
        for (target_id, signal) in new_signals {
            self.agents[target_id].incoming_queue.push(signal);
        }

        // Phase 3: Process Traveling Signals (The "Time" Step)
        for agent in &mut self.agents {
            let mut arrived_voltage = 0;
            
            // Advance all signals
            for signal in &mut agent.incoming_queue {
                if signal.ticks_remaining > 0 {
                    signal.ticks_remaining -= 1;
                }
            }

            // Absorb arrived signals
            agent.incoming_queue.retain(|signal| {
                if signal.ticks_remaining == 0 {
                    arrived_voltage += signal.strength;
                    false // Remove from queue
                } else {
                    true // Keep waiting
                }
            });

            // Add voltage from arrived signals
            agent.voltage += arrived_voltage;
            
            // Decay voltage (Leak)
            // If inputs don't arrive TOGETHER, the voltage leaks away!
            if agent.voltage > 0 {
                agent.voltage -= 10; 
            }
            if agent.voltage < 0 { agent.voltage = 0; }
        }
    }

    fn inject(&mut self, char: char) {
        // Find the agent for this char and stimulate it
        for agent in &mut self.agents {
            if agent.label == char {
                agent.voltage = 100; // Force fire
            }
        }
    }

    fn render(&self) {
        print!("\x1B[2J\x1B[1;1H"); 
        println!("--- EXP 3: SEQUENCE DETECTOR ---");
        println!("Passcode is 'RUST'. Try 'RUTS' or 'R UST'.\n");

        // Render Layer 1 (Sensory)
        print!("LAYER 1: ");
        for i in 0..4 {
            let a = &self.agents[i];
            if a.voltage > 50 { print!("[⚡{}] ", a.label); }
            else { print!("[ {} ] ", a.label); }
        }
        println!("\n");

        // Render The Gap (Synaptic Delays)
        println!("       (Signals Traveling...)");
        let concept_agent = &self.agents[4];
        let pending = concept_agent.incoming_queue.len();
        println!("       [ {} packets in flight ]", pending);
        println!("\n");

        // Render Layer 2 (Concept)
        print!("LAYER 2: ");
        if concept_agent.voltage >= concept_agent.threshold {
            println!(" [ !!! UNLOCKED !!! ] ");
            println!("       (Pattern Recognized)");
        } else {
            // Show the voltage building up
            let bars = concept_agent.voltage / 10;
            let visual = "█".repeat(bars as usize);
            println!(" [ {} ] (Voltage: {})", visual, concept_agent.voltage);
        }
        println!("\n------------------------------");
    }
}

fn main() {
    let mut brain = Cortex::new();
    let mut input_buffer = String::new();

    loop {
        brain.render();
        print!("Enter sequence > ");
        io::stdout().flush().unwrap();
        
        input_buffer.clear();
        io::stdin().read_line(&mut input_buffer).expect("Err");
        let input = input_buffer.trim().to_uppercase();
        
        if input == "EXIT" { break; }

        // Process the sequence one char at a time
        for char in input.chars() {
            brain.inject(char);
            
            // Tick forward (Time passes)
            brain.tick();
            brain.render();
            thread::sleep(time::Duration::from_millis(400)); // Slow for visual
        }
        
        // Let remaining signals arrive
        for _ in 0..5 {
            brain.tick();
            brain.render();
            thread::sleep(time::Duration::from_millis(400));
        }
    }
}
