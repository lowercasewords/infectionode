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

const MIN_STEPS: usize = 1;

/// The entry point of the network simulation.
///
/// Allows user to run one network simulation at the time with different allowed configurations.
fn main() -> Result<(), Box<dyn Error>> {
    println!("Welcome to `infectionode`!");

    let mut engine: NetworkEngine = NetworkEngine::new(DEFAULT_NETWORK_SIZE, DEFAULT_STEPS)?;

    engine.run();

    Ok(())
}

/// Engine that controls the primary simulation through puppeting the given network. Entire simulation is encapsulated in this engine.
struct NetworkEngine {
    network: Network,
    current_step: usize,
    steps: usize,
}

impl NetworkEngine {
    /// Creates the simulation, alongside with encapsulated Network.
    pub fn new(network_size: usize, steps: usize) -> Result<Self, String> {
        if steps < MIN_STEPS {
            Err(format!("Steps {steps} cannot be below {MIN_STEPS}."))
        } else {
            Ok(Self {
                network: Network::new(network_size)?,
                current_step: 0,
                steps,
            })
        }
    }

    /// Starts the simulation.
    pub fn run(&mut self) {
        todo!()
    }

    /// Ends the simulation.
    pub fn exit(&mut self) {
        todo!()
    }

    /// Advances the simulation by one step.
    pub fn step(&mut self) {
        todo!()
    }

    /// Determines whether the simulation should terminate.
    fn is_finished(&self) -> bool {
        todo!()
    }

    /// Prints the current network statistics.
    fn print_status(&self) {
        todo!()
    }

    /// Generates the final simulation report.
    fn print_report(&self) {
        todo!()
    }
}
