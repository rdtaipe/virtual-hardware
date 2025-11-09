use crate::virtual_hw::network::VirtualNetwork;
use crate::virtual_hw::node::VirtualNode;
use crate::core::memory::Memory;

pub struct GameSimulator {
    pub network: VirtualNetwork,
    pub cycle_count: u64,
    pub total_bits_activated: u64,
    pub total_processors_created: u64,
}

impl GameSimulator {
    pub fn new() -> Self {
        let mut network = VirtualNetwork::new();
        let initial_node = VirtualNode::new(0);
        network.add_node(initial_node);

        GameSimulator {
            network,
            cycle_count: 0,
            total_bits_activated: 0,
            total_processors_created: 1,
        }
    }

    pub fn run_cycle(&mut self) {
        self.cycle_count += 1;
        println!("🎮 Ciclo de juego {}", self.cycle_count);

        // Ejecutar un ciclo de procesamiento en todos los nodos
        let node_ids: Vec<u64> = self.network.nodes.keys().cloned().collect();
        for id in node_ids {
            if let Some(node) = self.network.nodes.get_mut(&id) {
                node.process_cycle();
                // Contar bits activados
                self.total_bits_activated += node.memory.storage.iter().filter(|bit| bit.state).count() as u64;
            }
        }

        // Auto-replicación aleatoria
        if self.cycle_count % 3 == 0 {
            self.replicate_random_node();
        }

        // Compresión periódica
        if self.cycle_count % 5 == 0 {
            for node in self.network.nodes.values_mut() {
                node.memory.compress();
            }
        }

        self.print_status();
    }

    fn replicate_random_node(&mut self) {
        if let Some(&id) = self.network.nodes.keys().next() {
            if let Some(node) = self.network.nodes.get_mut(&id) {
                let new_processor = node.processor.replicate();
                let new_id = new_processor.id;
                
                let new_node = VirtualNode::new(new_id);
                self.network.add_node(new_node);
                self.total_processors_created += 1;
                
                println!("🔄 Nodo {} se ha replicado en nodo {}", id, new_id);
            }
        }
    }

    fn print_status(&self) {
        println!("=== ESTADO DEL SISTEMA ===");
        println!("Nodos activos: {}", self.network.nodes.len());
        println!("Total de procesadores creados: {}", self.total_processors_created);
        println!("Bits activos totales: {}", self.total_bits_activated);
        println!("Ciclos ejecutados: {}", self.cycle_count);
        println!("==========================");
    }

    pub fn expand_memory(&mut self, additional_bits: usize) {
        for node in self.network.nodes.values_mut() {
            node.memory.expand(additional_bits);
        }
        println!("🧠 Memoria expandida en {} bits por nodo", additional_bits);
    }
}