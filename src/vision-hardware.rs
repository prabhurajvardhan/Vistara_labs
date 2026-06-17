use std::process::Command;
use std::fs;
use image::{GenericImageView, DynamicImage};
use std::collections::HashMap;
use std::io::{self, Write};
use std::{thread, time};

#[derive(Clone, Debug)]
struct Synapse {
    target_id: usize,
    strength: f32,
}

struct NeuroAgent {
    id: usize,
    label: String,
    voltage: f32,
    synapses: Vec<Synapse>,
}

struct VistaraBrain {
    agents: Vec<NeuroAgent>,
    label_to_id: HashMap<String, usize>,
    retina_size: usize, // 256
}

impl VistaraBrain {
    fn new() -> Self {
        let mut agents = Vec::new();
        for i in 0..256 {
            agents.push(NeuroAgent { id: i, label: format!("P{}", i), voltage: 0.0, synapses: Vec::new() });
        }
        Self { agents, label_to_id: HashMap::new(), retina_size: 256 }
    }

    fn get_or_create_concept(&mut self, label: &str) -> usize {
        if let Some(&id) = self.label_to_id.get(label) { id }
        else {
            let id = self.agents.len();
            self.agents.push(NeuroAgent { id, label: label.to_string(), voltage: 0.0, synapses: Vec::new() });
            self.label_to_id.insert(label.to_string(), id);
            id
        }
    }

    // --- BIOLOGICAL UPGRADE: FEATURE EXTRACTION ---
    // Instead of raw pixels, we find "Lines"
    fn extract_features(&self, pattern: &[bool]) -> Vec<f32> {
        let mut feature_map = vec![0.0; 256];
        for y in 1..15 {
            for x in 1..15 {
                let idx = y * 16 + x;
                if !pattern[idx] { continue; }

                // Check for Vertical Line (V1 Simple Cell)
                if pattern[idx-16] && pattern[idx+16] { feature_map[idx] += 1.0; }
                // Check for Horizontal Line (V1 Simple Cell)
                if pattern[idx-1] && pattern[idx+1] { feature_map[idx] += 1.0; }
            }
        }
        feature_map
    }

    fn train(&mut self, label: &str, pattern: Vec<bool>) {
        let concept_id = self.get_or_create_concept(label);
        let features = self.extract_features(&pattern);

        for (i, &intensity) in features.iter().enumerate() {
            if intensity > 0.0 {
                let source = &mut self.agents[i];
                source.synapses.push(Synapse { target_id: concept_id, strength: 100.0 });
            }
        }
        println!("✨ [LEARNING]: Associated '{}' with structural features.", label);
    }

    fn recognize(&mut self, pattern: Vec<bool>) -> (String, f32) {
        for i in self.retina_size..self.agents.len() { self.agents[i].voltage = 0.0; }
        
        let features = self.extract_features(&pattern);
        let total_input_features = features.iter().filter(|&&f| f > 0.0).count() as f32;

        for (i, &intensity) in features.iter().enumerate() {
            if intensity > 0.0 {
                let synapses = self.agents[i].synapses.clone();
                for syn in synapses {
                    self.agents[syn.target_id].voltage += syn.strength;
                }
            }
        }

        let mut winner = "Unknown".to_string();
        let mut max_score = 0.0;

        for i in self.retina_size..self.agents.len() {
            let v = self.agents[i].voltage;
            // BIOLOGICAL PENALTY: 
            // If the concept has 500 wires, but we only hit 10, it's not a match.
            // This prevents '1' from being mistaken for '144'
            let total_wires = self.agents[i].synapses.len() as f32;
            let match_percentage = if total_wires > 0.0 { v / total_wires } else { 0.0 };

            if match_percentage > 0.6 && match_percentage > max_score {
                max_score = match_percentage;
                winner = self.agents[i].label.clone();
            }
        }
        (winner, max_score * 100.0)
    }
}

// --- HARDWARE ---
fn capture() -> Vec<bool> {
    let _ = fs::remove_file("eye.jpg");
    let _ = Command::new("termux-camera-photo").arg("-c").arg("0").arg("eye.jpg").output();
    thread::sleep(time::Duration::from_millis(500));

    if let Ok(img) = image::open("eye.jpg") {
        let small = img.resize_exact(16, 16, image::imageops::FilterType::Nearest).to_luma8();
        let mut pattern = Vec::new();
        println!("\n[VISTARA V1 VIEW]");
        for y in 0..16 {
            for x in 0..16 {
                let pixel = small.get_pixel(x, y)[0];
                let is_ink = pixel < 115; 
                pattern.push(is_ink);
                print!("{}", if is_ink { "██" } else { "  " });
            }
            println!();
        }
        pattern
    } else { vec![false; 256] }
}

fn main() {
    let mut brain = VistaraBrain::new();
    loop {
        println!("\n--- VISTARA V13: FEATURE BRAIN ---");
        println!("1. TRAIN  2. TEST  3. EXIT");
        let mut cmd = String::new();
        io::stdin().read_line(&mut cmd).unwrap();
        match cmd.trim() {
            "1" => {
                print!("Label: "); io::stdout().flush().unwrap();
                let mut l = String::new(); io::stdin().read_line(&mut l).unwrap();
                brain.train(l.trim(), capture());
            }
            "2" => {
                let (res, conf) = brain.recognize(capture());
                println!("\n🧠 RESULT: {} (Match: {:.1}%)", res, conf);
            }
            "3" => break,
            _ => {}
        }
    }
}
