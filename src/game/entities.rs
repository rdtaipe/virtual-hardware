use crate::core::bit::Bit;

pub struct DigitalOrganism {
    pub pattern: Vec<Bit>,
    pub energy: u32,
    pub replication_threshold: u32,
}

impl DigitalOrganism {
    pub fn new() -> Self {
        DigitalOrganism {
            pattern: Vec::new(),
            energy: 10,
            replication_threshold: 100,
        }
    }

    pub fn mutate(&mut self) {
        // Cambia aleatoriamente algunos bits del patrón
        for bit in &mut self.pattern {
            if rand::random() {
                bit.toggle();
            }
        }
    }

    pub fn replicate(&self) -> Option<DigitalOrganism> {
        if self.energy >= self.replication_threshold {
            let mut offspring = DigitalOrganism::new();
            offspring.pattern = self.pattern.clone();
            offspring.mutate();
            Some(offspring)
        } else {
            None
        }
    }
}