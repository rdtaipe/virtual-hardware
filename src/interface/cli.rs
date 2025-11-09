use crate::virtual_hw::network::VirtualNetwork;
use crate::virtual_hw::node::VirtualNode;

pub fn run_cli() {
    println!("🌐 Sistema de Hardware Virtual - Modo CLI");
    
    let mut network = VirtualNetwork::new();
    
    // Crear nodos iniciales
    for i in 0..3 {
        let node = VirtualNode::new(i);
        network.add_node(node);
    }
    
    // Configurar topología fractal
    network.create_fractal_connection();
    
    println!("✅ Red virtual inicializada con {} nodos", network.nodes.len());
    
    // Simular ciclos de procesamiento
    for cycle in 0..5 {
        println!("\n🔄 Ciclo de procesamiento {}", cycle + 1);
        simulate_processing_cycle(&mut network);
    }
}

fn simulate_processing_cycle(network: &mut VirtualNetwork) {
    let node_ids: Vec<u64> = network.nodes.keys().cloned().collect();
    
    for id in node_ids {
        if let Some(node) = network.nodes.get_mut(&id) {
            println!("Procesando nodo {}...", id);
            node.process_cycle();
        }
        
        // Compresión automática de memoria después de cada nodo
        if let Some(node) = network.nodes.get_mut(&id) {
            node.memory.compress();
        }
    }
}