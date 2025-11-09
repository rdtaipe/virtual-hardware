use crate::core::processor::VirtualProcessor;
use crate::core::memory::Memory;

pub struct VirtualNode {
    pub id: u64,
    pub processor: VirtualProcessor,
    pub memory: Memory,
    pub connected_nodes: Vec<u64>,
}

impl VirtualNode {
    pub fn new(id: u64) -> Self {
        VirtualNode {
            id,
            processor: VirtualProcessor::new(id),
            memory: Memory::new(),
            connected_nodes: Vec::new(),
        }
    }

    pub fn connect_to(&mut self, node_id: u64) {
        self.connected_nodes.push(node_id);
    }

    pub fn process_cycle(&mut self) {
        // Ciclo de procesamiento autónomo
        self.processor.execute_instruction("ACTIVATE", &mut self.memory);
        
        // Auto-expansión cuando sea necesario
        if self.memory.storage.len() > 1000 {
            self.processor.execute_instruction("REPLICATE", &mut self.memory);
        }
    }
}