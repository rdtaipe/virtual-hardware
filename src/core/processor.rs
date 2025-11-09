use super::bit::Bit;
use super::memory::Memory;

pub struct VirtualProcessor {
    pub id: u64,
    pub instruction_set: Vec<String>,
    pub logical_cores: Vec<LogicalCore>,
}

pub struct LogicalCore {
    pub state: ProcessorState,
    pub bit_registry: Vec<Bit>,
}

#[derive(Clone, Debug)]
pub enum ProcessorState {
    Active,
    Idle,
    Replicating,
    Compressing,
}

impl VirtualProcessor {
    pub fn new(id: u64) -> Self {
        VirtualProcessor {
            id,
            instruction_set: vec!["ACTIVATE".to_string(), "REPLICATE".to_string()],
            logical_cores: vec![LogicalCore::new()],
        }
    }

    pub fn replicate(&mut self) -> VirtualProcessor {
        let new_id = self.id * 2 + 1;
        let mut new_processor = VirtualProcessor::new(new_id);

        new_processor.logical_cores.push(LogicalCore::new());

        log::info!("🔄 Procesador virtual {} replicado", new_id);
        new_processor
    }

    pub fn execute_instruction(&mut self, instruction: &str, memory: &mut Memory) {
        match instruction {
            "ACTIVATE" => self.activate_bits(memory),
            "REPLICATE" => {
                let _new_processor = self.replicate();
                // En un sistema completo, agregaríamos el nuevo procesador a la red
            }
            _ => log::warn!("Instrucción desconocida: {}", instruction),
        }
    }

    fn activate_bits(&mut self, _memory: &mut Memory) {
        // Usamos _memory para indicar que está intencionalmente sin uso por ahora
        for core in &mut self.logical_cores {
            for bit in &mut core.bit_registry {
                bit.activate();
            }
        }
    }
}

impl LogicalCore {
    pub fn new() -> Self {
        LogicalCore {
            state: ProcessorState::Idle,
            bit_registry: Vec::new(),
        }
    }
}
