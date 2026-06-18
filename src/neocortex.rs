use std::fs;
use std::collections::{HashMap, BTreeSet};
use std::path::Path;

#[derive(Clone, Debug, serde::Serialize, serde::Deserialize)]
pub struct StoredPattern {
    pub label: String,
    pub visited: BTreeSet<usize>,
    pub active: BTreeSet<usize>,
    pub gaps: BTreeSet<usize>,
    pub edges: Vec<(usize, usize)>,
    pub entry: Option<usize>,
    pub exit: Option<usize>,
}

pub struct Neocortex {
    patterns: HashMap<String, StoredPattern>,
    storage_path: String,
}

impl Neocortex {
    pub fn new(path: &str) -> Self {
        // Create neocortex directory if it doesn't exist
        fs::create_dir_all(path).ok();

        let mut cortex = Self {
            patterns: HashMap::new(),
            storage_path: path.to_string(),
        };

        cortex.load_from_disk();
        cortex
    }

    pub fn store_pattern(&mut self, pattern: StoredPattern) {
        println!(
            "🧠 [NEOCORTEX GENESIS]: Storing pattern '{}' permanently",
            pattern.label
        );
        self.patterns.insert(pattern.label.clone(), pattern);
        self.save_to_disk();
    }

    pub fn retrieve_pattern(&self, label: &str) -> Option<StoredPattern> {
        self.patterns.get(label).cloned()
    }

    pub fn list_patterns(&self) {
        if self.patterns.is_empty() {
            println!("📭 Neocortex is empty. No patterns stored yet.");
            return;
        }

        println!("\n🏛️  ===== NEOCORTEX VAULT =====");
        for (label, pattern) in &self.patterns {
            println!(
                "  📍 Pattern '{}' | {} neurons | {} edges | Entry: {:?} | Exit: {:?}",
                label,
                pattern.visited.len(),
                pattern.edges.len(),
                pattern.entry,
                pattern.exit
            );
        }
        println!("===============================\n");
    }

    pub fn pattern_exists(&self, label: &str) -> bool {
        self.patterns.contains_key(label)
    }

    fn save_to_disk(&self) {
        let file_path = format!("{}/patterns.json", self.storage_path);
        if let Ok(json) = serde_json::to_string_pretty(&self.patterns) {
            fs::write(&file_path, json).ok();
            println!("💾 Neocortex saved to disk: {}", file_path);
        }
    }

    fn load_from_disk(&mut self) {
        let file_path = format!("{}/patterns.json", self.storage_path);
        if Path::new(&file_path).exists() {
            if let Ok(contents) = fs::read_to_string(&file_path) {
                if let Ok(loaded) = serde_json::from_str(&contents) {
                    self.patterns = loaded;
                    println!("📂 Loaded {} patterns from disk", self.patterns.len());
                }
            }
        }
    }

    pub fn clear_all(&mut self) {
        self.patterns.clear();
        let file_path = format!("{}/patterns.json", self.storage_path);
        fs::remove_file(&file_path).ok();
        println!("🔄 Neocortex cleared completely");
    }
}
