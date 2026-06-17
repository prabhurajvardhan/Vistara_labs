use std::fs::File;
use std::io::{self, BufRead, BufReader, Write};

fn main() -> io::Result<()> {
    println!("🧹 Starting Data Pipeline...");
    
    // Input File (The messy raw data)
    let input_path = "movie_lines.txt";
    // Output File (The clean Vistara food)
    let output_path = "huge_chat.txt";

    let file = File::open(input_path)?;
    let reader = BufReader::new(file);
    let mut writer = File::create(output_path)?;

    let mut count = 0;

    for line in reader.lines() {
        if let Ok(text) = line {
            // The format is: ID +++$+++ USER +++$+++ MOVIE +++$+++ NAME +++$+++ TEXT
            // We split by "+++$+++" and take the LAST part (index 4)
            let parts: Vec<&str> = text.split("+++$+++").collect();
            
            if parts.len() >= 5 {
                let dialogue = parts[4].trim();
                if !dialogue.is_empty() {
                    writeln!(writer, "{}", dialogue)?;
                    count += 1;
                }
            }
        }
    }

    println!("✅ Pipeline Complete.");
    println!("📝 Extracted {} lines of dialogue to '{}'", count, output_path);
    Ok(())
}
