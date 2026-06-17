use std::{thread, time, io::{self, Write}, collections::{HashSet, HashMap}};

// --- EXP 9: HEBBIAN CHUNKING (The Merger) ---

struct Cortex {
    known_words: HashSet<String>,
    // Memory of transitions: "word1+word2" -> frequency count
    transition_memory: HashMap<String, i32>,
    last_word: String,
}

impl Cortex {
    fn new() -> Self {
        let mut words = HashSet::new();
        // INITIAL STATE: Brain is naive. It does NOT know "overall".
        words.insert("over".to_string());
        words.insert("all".to_string());
        words.insert("the".to_string());
        words.insert("percentage".to_string());
        
        Self {
            known_words: words,
            transition_memory: HashMap::new(),
            last_word: String::new(),
        }
    }

    // 1. THE READING PROCESS (From Exp 8)
    fn read_stream(&mut self, full_input: String) {
        println!("\n[📖 READING]: '{}'", full_input);
        
        let chars: Vec<char> = full_input.chars().collect();
        let mut i = 0;
        let mut buffer = String::new();

        while i < chars.len() {
            buffer.push(chars[i]);

            // Check if buffer is a known word
            if self.known_words.contains(&buffer) {
                // MAXIMAL REACH CHECK (Can it grow?)
                let mut can_grow = false;
                if i + 1 < chars.len() {
                     let mut potential = buffer.clone();
                     potential.push(chars[i+1]);
                     // Check if any KNOWN word starts with this
                     can_grow = self.known_words.iter().any(|w| w.starts_with(&potential));
                }

                if !can_grow {
                    // It can't grow into anything we KNOW. So we cut.
                    self.process_word(buffer.clone());
                    buffer.clear();
                }
            }
            i += 1;
        }
        
        // Cleanup end of string
        if !buffer.is_empty() {
             // If we have leftovers we don't know, we ignore/guess for this demo
             // Or if it matched a word at the very end:
             if self.known_words.contains(&buffer) {
                 self.process_word(buffer);
             }
        }
    }

    // 2. THE LEARNING PROCESS (Hebbian Fusion)
    fn process_word(&mut self, current_word: String) {
        print!("[{}] ", current_word);
        io::stdout().flush().unwrap();
        thread::sleep(time::Duration::from_millis(100));

        // If we have a previous word, check the pair
        if !self.last_word.is_empty() {
            let pair_key = format!("{}{}", self.last_word, current_word); // e.g. "overall"
            
            // Increment the "glue" strength
            let count = self.transition_memory.entry(pair_key.clone()).or_insert(0);
            *count += 1;

            // 3. THE CRITICAL THRESHOLD (Fusion)
            // If they appear together 3 times, MERGE THEM!
            if *count == 3 {
                println!("\n\n⚡ [BRAIN PLASTICITY]: Synapse Critical Mass Reached!");
                println!("⚡ [MERGER]: Fusing '{}' + '{}' -> '{}'", self.last_word, current_word, pair_key);
                println!("⚡ [NEW CONCEPT]: '{}' added to Long Term Memory.\n", pair_key);
                
                self.known_words.insert(pair_key); // The Brain just grew smarter!
            }
        }

        self.last_word = current_word;
    }
}

fn main() {
    let mut brain = Cortex::new();

    print!("\x1B[2J\x1B[1;1H"); 
    println!("--- EXP 9: AUTO-CHUNKING ---");
    println!("Memory: [over, all, the, percentage]");
    println!("MISSING: [overall]");
    println!("--------------------------------------");

    // PASS 1: The Failure
    println!("\n--- Attempt 1 (Brain is Naive) ---");
    println!("Input: 'theoverallpercentage'");
    // Brain will see: the + over + all + percentage
    brain.read_stream("theoverallpercentage".to_string());
    
    // PASS 2: Repetition (Reinforcement)
    println!("\n\n--- Attempt 2 (Reinforcing Synapse) ---");
    brain.read_stream("theoverallpercentage".to_string());

    // PASS 3: The Fusion Moment
    println!("\n\n--- Attempt 3 (Critical Mass) ---");
    brain.read_stream("theoverallpercentage".to_string());

    // PASS 4: The Success
    println!("\n--- Attempt 4 (Brain is Smart) ---");
    println!("Input: 'theoverallpercentage'");
    // Now that 'overall' is in memory, the Maximal Reach rule (Exp 8) 
    // will see 'over'... wait... and find 'overall'.
    brain.read_stream("theoverallpercentage".to_string());
    
    println!("\n\nResult: The brain fixed its own error through repetition.");
}
