use super::bit::Bit;

pub struct Memory {
    pub storage: Vec<Bit>,
    pub capacity: usize,
    pub address_space: Vec<u64>,
}

impl Memory {
    pub fn new() -> Self {
        Memory {
            storage: Vec::new(),
            capacity: usize::MAX, // Capacidad teóricamente infinita
            address_space: Vec::new(),
        }
    }

    pub fn allocate_bit(&mut self, position: Vec<u64>) -> Result<(), &'static str> {
        if self.storage.len() < self.capacity {
            let bit = Bit::new(false, position);
            self.storage.push(bit);
            Ok(())
        } else {
            Err("Capacidad de memoria excedida")
        }
    }

    pub fn compress(&mut self) {
        // Algoritmo de auto-compresión
        self.storage = self
            .storage
            .iter()
            .filter(|bit| bit.state)
            .cloned()
            .collect();

        log::info!("🧠 Memoria comprimida: {} bits activos", self.storage.len());
    }

    pub fn expand(&mut self, additional_bits: usize) {
        for i in 0..additional_bits {
            let position = vec![i as u64];
            self.allocate_bit(position).unwrap();
        }
    }
}
