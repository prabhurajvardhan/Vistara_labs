mod neocortex;
mod engine;

use std::io::{self, Write};
use engine::{WorkspaceEngine, Pattern};
use neocortex::Neocortex;

fn initialize_alphabets(workspace: &mut WorkspaceEngine, neocortex: &mut Neocortex) {
    // Check if alphabets already stored
    if neocortex.retrieve_pattern("a").is_some() {
        println!("✓ Alphabets already trained. Loading from Neocortex...");
        return;
    }

    println!("🧬 Generating 52 alphabet patterns (A-Z, a-z)...");
    
    // Lowercase a-z
    for ch in 'a'..='z' {
        let pattern = workspace.create_alphabet_pattern(ch);
        neocortex.store_pattern(pattern.to_stored());
    }

    // Uppercase A-Z
    for ch in 'A'..='Z' {
        let pattern = workspace.create_alphabet_pattern(ch);
        neocortex.store_pattern(pattern.to_stored());
    }

    println!("✓ All 52 alphabets trained and stored");
}

fn main() {
    println!("\n🧠 ═══════════════════════════════════════");
    println!("   VISTARA v0.2.0 - Interactive Neural Engine");
    println!("   Persistent Neocortex Memory System");
    println!("═══════════════════════════════════════\n");

    let mut workspace = WorkspaceEngine::new(150);
    let mut neocortex = Neocortex::new("neocortex");
    let mut trained_patterns: Vec<Pattern> = Vec::new();

    loop {
        print!("\n📡 vistara> ");
        io::stdout().flush().unwrap();

        let mut input = String::new();
        io::stdin().read_line(&mut input).unwrap();
        let input = input.trim();

        match input {
            "" => continue,

            "help" => {
                println!("\n📖 Available commands:");
                println!("  train <chars>     - Train individual alphabets (e.g., 'train h e l l o')");
                println!("  compose <word>    - Compose word from trained alphabets (e.g., 'compose hello')");
                println!("  query <word>      - Retrieve and display stored pattern");
                println!("  ripple <word>     - Trace energy ripple through pattern");
                println!("  list              - Show all patterns in Neocortex");
                println!("  reset             - Clear workspace (keep Neocortex)");
                println!("  clear             - Clear everything");
                println!("  exit              - Quit VISTARA");
            }

            "list" => {
                neocortex.list_patterns();
            }

            "reset" => {
                workspace.reset_workspace();
                trained_patterns.clear();
                println!("🔄 Workspace reset. Neocortex preserved.");
            }

            "clear" => {
                workspace.reset_workspace();
                trained_patterns.clear();
                neocortex.clear_all();
                println!("🔄 Complete reset.");
            }

            "exit" => {
                println!("\n👋 VISTARA shutting down. Neocortex saved.");
                break;
            }

            input if input.starts_with("train ") => {
                let chars_str = input.strip_prefix("train ").unwrap();
                let chars: Vec<char> = chars_str.split_whitespace()
                    .flat_map(|s| s.chars())
                    .collect();

                for ch in chars {
                    if ch.is_alphabetic() {
                        let pattern = workspace.create_alphabet_pattern(ch);
                        trained_patterns.push(pattern);
                    }
                }
            }

            input if input.starts_with("compose ") => {
                let word = input.strip_prefix("compose ").unwrap();

                // Check all required characters are trained
                let required_chars: Vec<char> = word.chars().collect();
                let trained_chars: Vec<char> = trained_patterns
                    .iter()
                    .map(|p| p.label.chars().next().unwrap())
                    .collect();

                let mut missing = Vec::new();
                for ch in &required_chars {
                    if !trained_chars.contains(ch) {
                        missing.push(*ch);
                    }
                }

                if !missing.is_empty() {
                    println!("❌ Missing trained patterns for: {:?}", missing);
                    println!("   Train them first with: train {}", missing.iter().collect::<String>());
                    continue;
                }

                // Compose word from character patterns
                let mut char_patterns = Vec::new();
                for ch in required_chars {
                    if let Some(pattern) = trained_patterns
                        .iter()
                        .find(|p| p.label.chars().next() == Some(ch))
                    {
                        char_patterns.push(pattern.clone());
                    }
                }

                let word_pattern = workspace.bind_word_pattern(word, &char_patterns);
                workspace.print_pattern(&word_pattern);

                // Store in Neocortex
                neocortex.store_pattern(word_pattern.to_stored());
            }

            input if input.starts_with("query ") => {
                let word = input.strip_prefix("query ").unwrap();

                match neocortex.retrieve_pattern(word) {
                    Some(pattern) => {
                        println!("\n📖 Retrieved pattern '{}':", word);
                        println!("   Entry: {:?} | Exit: {:?}", pattern.entry, pattern.exit);
                        println!("   Neurons visited: {} | Active: {} | Gaps: {}",
                            pattern.visited.len(),
                            pattern.active.len(),
                            pattern.gaps.len()
                        );
                        println!("   Edges: {}", pattern.edges.len());
                    }
                    None => {
                        println!("❌ Pattern '{}' not found in Neocortex", word);
                        println!("   Available patterns:");
                        neocortex.list_patterns();
                    }
                }
            }

            input if input.starts_with("ripple ") => {
                let word = input.strip_prefix("ripple ").unwrap();

                match neocortex.retrieve_pattern(word) {
                    Some(pattern) => {
                        let firing_path = workspace.ripple_query(&pattern);
                        println!("\n⚡ Energy ripple through pattern '{}': ", word);
                        println!("   Firing path: {:?}", firing_path);
                        println!("   Total neurons activated: {}", firing_path.len());
                    }
                    None => {
                        println!("❌ Pattern '{}' not found", word);
                    }
                }
            }

            _ => {
                println!("❓ Unknown command. Type 'help' for available commands.");
            }
        }
    }
}
