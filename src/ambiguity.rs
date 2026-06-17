use std::{thread, time, io::{self, Write}, collections::HashSet};

// --- EXP 8: THE MAXIMAL REACH RESOLVER ---

struct Cortex {
    known_words: HashSet<String>,
    buffer: String,
}

impl Cortex {
    fn new() -> Self {
        let mut words = HashSet::new();
        // PRELOAD THE CONFUSING WORDS
        words.insert("hello".to_string());
        words.insert("world".to_string());
        words.insert("over".to_string());
        words.insert("all".to_string());
        words.insert("overall".to_string()); // The longer word!
        words.insert("the".to_string());
        
        Self {
            known_words: words,
            buffer: String::new(),
        }
    }

    fn process_stream(&mut self, full_input: String) {
        println!("\n[🧠 ANALYZING]: '{}'", full_input);
        
        let chars: Vec<char> = full_input.chars().collect();
        let mut i = 0;

        while i < chars.len() {
            let c = chars[i];

            // 1. HANDLE SPACES (Explicit Separation)
            if c == ' ' {
                if !self.buffer.is_empty() {
                    self.recognize("Space");
                }
                i += 1;
                continue;
            }

            self.buffer.push(c);
            
            // 2. CHECK: Is buffer a word?
            if self.known_words.contains(&self.buffer) {
                
                // 3. THE CRITICAL CHECK (Maximal Reach)
                // Look ahead at the next character
                if i + 1 < chars.len() {
                    let next_char = chars[i+1];
                    
                    if next_char != ' ' {
                        // Create a hypothetical future buffer
                        let mut potential_future = self.buffer.clone();
                        potential_future.push(next_char);
                        
                        // ASK MEMORY: "Do I know any word that starts with this?"
                        // e.g., If buffer is "over" and next is 'a' -> "overa..." matches "overall"
                        let can_grow = self.known_words.iter().any(|w| w.starts_with(&potential_future));
                        
                        if can_grow {
                            // "over" is a word, but "overall" is possible.
                            // DO NOT CUT. BE GREEDY.
                            // print!("(Waiting... could be longer)"); 
                        } else {
                            // "hello" is a word, and "hellow" matches nothing.
                            // CUT NOW.
                            self.recognize("Knowledge Cut");
                        }
                    } else {
                        // Next char is space, so we MUST cut here.
                        self.recognize("End of Word");
                    }
                } else {
                    // End of string
                    self.recognize("End of Stream");
                }
            }
            i += 1;
        }
    }

    fn recognize(&mut self, reason: &str) {
        println!("⚡ FOUND: '{}'  (Trigger: {})", self.buffer, reason);
        self.buffer.clear();
        thread::sleep(time::Duration::from_millis(200));
    }
}

fn main() {
    let mut brain = Cortex::new();

    print!("\x1B[2J\x1B[1;1H"); 
    println!("--- EXP 8: AMBIGUITY RESOLVER ---");
    println!("Memory contains: [hello, world, over, all, overall, the]");
    println!("-------------------------------------------------------");

    // TEST CASE 1: The Standard Split
    println!("\nTest 1: 'helloworld' (Should split)");
    brain.process_stream("helloworld".to_string());

    // TEST CASE 2: The Greedy Match
    println!("\nTest 2: 'overall' (Should NOT split)");
    brain.process_stream("overall".to_string());

    // TEST CASE 3: The Explicit Split
    println!("\nTest 3: 'over all' (Should split because of space)");
    brain.process_stream("over all".to_string());
    
    // TEST CASE 4: The Chaos Sentence (No spaces)
    println!("\nTest 4: 'theoverallhelloworld' (Complex)");
    brain.process_stream("theoverallhelloworld".to_string());
}
