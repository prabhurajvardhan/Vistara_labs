use std::{thread, time, io::{self, Write}};

// --- VISTARA: PURE RELATIONAL GEOMETRIC PARADIGM ---

#[derive(Clone, Debug)]
pub struct Synapse {
    pub target_id: usize,
}

#[derive(Clone, Debug, Default)]
pub struct NeuronCell {
    pub id: usize,
    pub is_firing: bool,
    pub pattern_cloud: Option<char>,
    pub synapses: Vec<Synapse>, // Direct physical axonic wires
}

// =========================================================================
// 1. THE VOLATILE LABORATORY WORKSPACE (Transient Fluid Medium)
// =========================================================================
pub struct LabWorkspace {
    pub pool: Vec<NeuronCell>,
}

impl LabWorkspace {
    pub fn new(size: usize) -> Self {
        let mut pool = Vec::new();
        for i in 0..size {
            let mut neuron = NeuronCell {
                id: i,
                is_firing: false,
                pattern_cloud: None,
                synapses: Vec::new(),
            };
            
            // Establish localized structural neighbor wiring (Permanent Tissue)
            // No HashMaps: Each node holds a raw vector of direct connections
            neuron.synapses.push(Synapse { target_id: (i + 1) % size });
            neuron.synapses.push(Synapse { target_id: (i + 2) % size });
            neuron.synapses.push(Synapse { target_id: (i + 5) % size });
            
            pool.push(neuron);
        }
        Self { pool }
    }

    pub fn reset_medium(&mut self) {
        for n in &mut self.pool {
            n.is_firing = false;
            n.pattern_cloud = None;
        }
    }

    /// Projects the binary signature to ignite real-time floating trajectories
    pub fn project_trajectory(&mut self, alphabet: char) {
        self.reset_medium();
        let byte = alphabet as u8;
        
        let mut current_idx = (byte % 7) as usize;
        let pool_len = self.pool.len();

        for bit_index in (0..8).rev() {
            let bit = (byte >> bit_index) & 1;
            
            // Mark the neuron as a participant in this alphabet cloud boundary
            self.pool[current_idx].pattern_cloud = Some(alphabet);

            if bit == 1 {
                // Rule: Neuron fires and forces its wired physical neighbor to fire
                self.pool[current_idx].is_firing = true;
                
                if !self.pool[current_idx].synapses.is_empty() {
                    let target_neighbor = self.pool[current_idx].synapses[bit_index % 3].target_id;
                    self.pool[target_neighbor].is_firing = true;
                    self.pool[target_neighbor].pattern_cloud = Some(alphabet);
                    current_idx = target_neighbor;
                }
            } else {
                // Rule: 0 GAP. Skip execution wiring, momentum moves forward silently
                current_idx = (current_idx + 3) % pool_len;
            }
        }
    }

    // Displays a spatial cloud block visualization directly in Termux
    pub fn render_visual_cloud(&self, width: usize) {
        println!("\n🌌 --- VISUAL GEOMETRIC COGNITIVE CANVAS ---");
        for (i, neuron) in self.pool.iter().enumerate() {
            if i > 0 && i % width == 0 {
                println!();
            }

            if neuron.is_firing {
                print!("● "); // Active Firing Pathway Node
            } else if neuron.pattern_cloud.is_some() {
                print!("○ "); // Isolated 0-Gap Node inside the Cloud Boundary
            } else {
                print!("· "); // Background resting field neuron
            }
        }
        println!("\n--------------------------------------------");
    }
}

// =========================================================================
// 2. THE PERMANENT NEOCORTEX (Isolated Cluster Genesis Vault)
// =========================================================================
pub struct NeocortexCluster {
    pub label: String,
    pub target_cloud: char,
    pub permanent_neurons: Vec<NeuronCell>,
}

pub struct Neocortex {
    pub permanent_vault: Vec<NeocortexCluster>,
}

impl Neocortex {
    pub fn new() -> Self {
        Self { permanent_vault: Vec::new() }
    }

    /// CLUSTER GENESIS: Copy-pastes the live active topology from the lab 
    /// straight into a freshly allocated pool of permanent neurons
    pub fn execute_cluster_genesis(&mut self, lab: &LabWorkspace, label: &str, target_cloud: char) {
        let mut pristine_neurons = Vec::new();

        // Remap only the nodes that participated in the pattern cloud
        for workspace_node in &lab.pool {
            if workspace_node.pattern_cloud == Some(target_cloud) {
                let copied_neuron = NeuronCell {
                    id: workspace_node.id,
                    is_firing: workspace_node.is_firing,
                    pattern_cloud: workspace_node.pattern_cloud,
                    synapses: workspace_node.synapses.clone(), // Mirror direct axonic wires
                };
                pristine_neurons.push(copied_neuron);
            }
        }

        let new_cluster = NeocortexCluster {
            label: label.to_string(),
            target_cloud,
            permanent_neurons: pristine_neurons,
        };

        self.permanent_vault.push(new_cluster);
        println!("🧠 [CLUSTER GENESIS]: Permanently archived topology for '{}'", label);
    }

    pub fn inspect_vault(&self) {
        println!("\n🏛️  === VISTARA NEOCORTEX VAULT RECONNAISSANCE ===");
        for cluster in &self.permanent_vault {
            println!("🔒 Cluster ID: '{}' (Key: '{}')", cluster.label, cluster.target_cloud);
            print!("   ├─ Active Nodes: [ ");
            for n in &cluster.permanent_neurons {
                if n.is_firing { print!("●{} ", n.id); }
            }
            print!("]\n   └─ Isolated 0-Gaps: [ ");
            for n in &cluster.permanent_neurons {
                if !n.is_firing { print!("○{} ", n.id); }
            }
            println!("]\n");
        }
        println!("==================================================");
    }
}

fn main() {
    print!("\x1B[2J\x1B[1;1H");
    println!("--- VISTARA: PURE DYNAMIC GEOMETRIC CLOUD PARADIGM ---");
    println!("CEO: Batha Prabhu Raj Vardhan | Nanoware AI");
    println!("------------------------------------------------------");

    let mut laboratory = LabWorkspace::new(100); // 100 floating field neurons
    let mut neocortex = Neocortex::new();

    // 1. Project the geometric signature of 'a' into the fluid workspace
    laboratory.project_trajectory('a');
    laboratory.render_visual_cloud(10); // Print a 10x10 matrix visualization

    // Lock the geometry permanently inside the Neocortex via Cluster Genesis
    neocortex.execute_cluster_genesis(&laboratory, "Alpha_Pattern_Cloud", 'a');

    // 2. Clear the lab workspace completely back to baseline tissue
    laboratory.reset_medium();

    // 3. Project the geometric signature of 'h' into the fresh workspace
    laboratory.project_trajectory('h');
    laboratory.render_visual_cloud(10);

    // Lock 'h' permanently inside the Neocortex
    neocortex.execute_cluster_genesis(&laboratory, "Hotel_Pattern_Cloud", 'h');
    
    laboratory.reset_medium();

    // 4. Inspect the structural integrity of the permanent Neocortex vault
    neocortex.inspect_vault();
}

