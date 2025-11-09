#[derive(Clone, Debug)]
pub struct Bit {
    pub state: bool,
    pub logical_position: Vec<u64>, // Coordenadas en el espacio lógico infinito
}

impl Bit {
    pub fn new(state: bool, position: Vec<u64>) -> Self {
        Bit {
            state,
            logical_position: position,
        }
    }

    pub fn activate(&mut self) {
        self.state = true;
    }

    pub fn deactivate(&mut self) {
        self.state = false;
    }

    pub fn toggle(&mut self) {
        self.state = !self.state;
    }
}