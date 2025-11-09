use super::node::VirtualNode;
use std::collections::HashMap;

pub struct VirtualNetwork {
    pub nodes: HashMap<u64, VirtualNode>,
    pub topology: NetworkTopology,
}

pub enum NetworkTopology {
    Mesh,
    Fractal,
    Dynamic,
}

impl VirtualNetwork {
    pub fn new() -> Self {
        VirtualNetwork {
            nodes: HashMap::new(),
            topology: NetworkTopology::Dynamic,
        }
    }

    pub fn add_node(&mut self, node: VirtualNode) {
        self.nodes.insert(node.id, node);
    }

    pub fn create_fractal_connection(&mut self) {
        let node_ids: Vec<u64> = self.nodes.keys().cloned().collect();

        for &id in &node_ids {
            if let Some(node) = self.nodes.get_mut(&id) {
                for &other_id in &node_ids {
                    if id != other_id {
                        node.connect_to(other_id);
                    }
                }
            }
        }
    }

    pub fn propagate_signal(&mut self, start_node_id: u64) {
        // Solución al error de borrow: primero recolectamos los IDs conectados
        let connected_ids: Vec<u64> = {
            if let Some(start_node) = self.nodes.get(&start_node_id) {
                start_node.connected_nodes.clone()
            } else {
                Vec::new()
            }
        };

        // Luego procesamos cada nodo conectado
        for connected_id in connected_ids {
            if let Some(connected_node) = self.nodes.get_mut(&connected_id) {
                connected_node.process_cycle();
            }
        }
    }
}
