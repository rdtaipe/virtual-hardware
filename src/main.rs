mod core;
mod game;
mod interface;
mod utils;
mod virtual_hw; // Nuevo módulo del juego

use crate::game::simulator::GameSimulator;
use crate::interface::cli::run_cli;
use crate::utils::logger::init_logger;

fn main() {
    init_logger();
    println!("🚀 Iniciando Sistema de Hardware Virtual Infinita");

    // Ejecutar el simulador de juego
    let mut game = GameSimulator::new();
    for _ in 0..10 {
        game.run_cycle();
    }

    // También podemos ejecutar el CLI original si queremos
    // run_cli();
}
