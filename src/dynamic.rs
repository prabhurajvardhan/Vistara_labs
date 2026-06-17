use std::{thread, time, io::{self, Write}};

// --- VISTARA EXP 4: DYNAMIC SEGMENTATION ---

#[derive(Clone, Debug)]
struct NeuroAgent {
    char_val: char,
    voltage: i32,
    is_active: bool,
}

struct Cortex {
    // LAYER 1: The "Retina" (Sensory Input)
    sensory_buffer: Vec<NeuroAgent>,
    
    // LAYER 2: The "Current Word" (Working Memory)
    // This holds the pattern currently being built
    working_memory: Vec<char>,
    
    // LAYER 3: The "Vocabulary" (Long Term Memory)
    // Stores patterns we have successfully segmented
    known_patterns: Vec<String>,
}

impl Cortex {
    fn new() -> Self {
        Self {
            sensory_buffer: Vec::new(),
            working_memory: Vec::new(),
            known_patterns: Vec::new(),
        }
    }

    // The Logic: Input Processing
    fn process_char(&mut self, c: char) {
        // 1. IS IT A SEPARATOR? (Space, Comma, Period)
        if c == ' ' || c == ',' || c == '.' {
            self.fire_inhibitory_interneuron();
        } else {
            // 2. IS IT DATA? Accumulate into Working Memory
            self.excite_neuron(c);
        }
    }

    fn excite_neuron(&mut self, c: char) {
        // Visual: Light up the sensory neuron
        self.sensory_buffer.push(NeuroAgent { 
            char_val: c, 
            voltage: 100, 
            is_active: true 
        });
        
        // Logical: Add to the current electrical pattern group
        self.working_memory.push(c);
    }

    // THE MAGIC: The "Space" Neuron fires (GABA Spike)
    fn fire_inhibitory_interneuron(&mut self) {
        if self.working_memory.is_empty() { return; }

        // 1. BUNDLE: Take everything currently active
        let word: String = self.working_memory.iter().collect();
        
        // 2. RECOGNIZE or LEARN:
        if self.known_patterns.contains(&word) {
            println!("\n[🧠 RECOGNIZED]: Pattern ID found for '{}'", word);
        } else {
            println!("\n[✨ ONE-SHOT LEARNING]: New Object Detected -> '{}'", word);
            self.known_patterns.push(word.clone()); // Save to Long Term
        }

        // 3. RESET: Wipe the Working Memory for the next word
        self.working_memory.clear();
        self.sensory_buffer.clear(); // The "GABA" wipe
        
        // Visual Delay to let user see the "Cut"
        thread::sleep(time::Duration::from_millis(500));
    }

    fn render(&self) {
        // Termux Clear Screen
        print!("\x1B[2J\x1B[1;1H"); 
        println!("--- EXP 4: DYNAMIC SEGMENTATION ---");
        println!("Type a full sentence. Watch the 'Space' neuron cut the stream.\n");

        // Show Long Term Memory
        println!("LONG TERM MEMORY (Learned Concepts):");
        print!("[ ");
        for word in &self.known_patterns {
            print!("'{}' ", word);
        }
        println!("]");
        println!("----------------------------------");

        // Show Working Memory (The "Now")
        print!("\nCURRENT STREAM: ");
        for agent in &self.sensory_buffer {
            // Visualizing the "Binding" - they are glowing together
            print!("(⚡{})-", agent.char_val);
        }
        println!(" [Waiting for Space...]");
        
        println!("\n----------------------------------");
    }
}

fn main() {
    let mut brain = Cortex::new();
    let mut input_buffer = String::new();

    loop {
        brain.render();
        print!("Input > ");
        io::stdout().flush().unwrap();
        
        input_buffer.clear();
        io::stdin().read_line(&mut input_buffer).expect("Err");
        let input = input_buffer.trim().to_string(); // Keep spaces inside!
        
        if input == "EXIT" { break; }

        // Process stream character by character
        // We add a ' ' at the end to ensure the last word gets processed
        let full_stream = input + " "; 
        
        for char in full_stream.chars() {
            brain.render();
            println!("Signal Arriving: '{}'", char);
            
            brain.process_char(char);
            
            thread::sleep(time::Duration::from_millis(150)); // Speed of thought
        }
    }
}
