//! By Artur Agalarian
//!
//! Simulation Plan for a single run
//!
//! 1) Generate a Network Engine
//!    - Let the user configure the Network
//! 2) Run the simulation sequentially
//!    - Print the status of the Network
//!    - Step & speed are determined by the user
//! 3) Generate the final thorough report of the network

mod network;

use network::Network;
use std::error::Error;

const DEFAULT_NETWORK_SIZE: usize = 4;
const DEFAULT_STEPS: usize = 1;

/// The entry point of the network simulation.
///
/// Allows user to run one network simulation at the time with different allowed configurations.
fn main() -> Result<(), Box<dyn Error>> {
    println!("Welcome to `infectionode`!");

    let engine: NetworkEngine = NetworkEngine::new(DEFAULT_NETWORK_SIZE, DEFAULT_STEPS);

    Ok(())
}

/// 1) Controls the Network
/// 2) Moves the simulation along in increments/steps
/// 3) Prints the status/resust table
struct NetworkEngine {
    network: Network,
    steps: usize,
}

impl NetworkEngine {
    pub fn new(network_size: usize, steps: usize) -> Self {
        Self {
            network: Network::new(network_size),
            steps,
        }
    }
}
