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

use network::MAX_NETWORK_SIZE;
use network::MIN_NETWORK_SIZE;
use network::Network;
use std::error::Error;
use std::io;
use std::io::Write;

const DEFAULT_NETWORK_SIZE: usize = 4;
const DEFAULT_STEP_INCREMENT: usize = 1;

const MIN_STEPS: usize = 1;

/// The entry point of the network simulation.
///
/// Allows user to run one network simulation at the time with different allowed configurations.
fn main() -> Result<(), Box<dyn Error>> {
    println!("Welcome to `infectionode`!");

    let mut engine: NetworkEngine = NetworkEngine::configure_simulation();

    engine.run();

    Ok(())
}

/// Engine that controls the primary simulation through puppeting the given network. Entire simulation is encapsulated in this engine.
struct NetworkEngine {
    network: Network,
    current_step: usize,
    step_increment: usize,
}

macro_rules! usize_input {
    ($prompt:expr, $default_value:expr) => {{
        print!("{}", $prompt);
        io::stdout().flush().unwrap();

        let mut stdin_input = String::new();
        io::stdin().read_line(&mut stdin_input).unwrap();

        let received_input: Result<usize, std::num::ParseIntError> = stdin_input.trim().parse();

        match received_input {
            Ok(result) => result,
            Err(_error) => {
                println!("Invalid input.\n\tUsing default value {}", $default_value);
                $default_value
            }
        }
    }};
}

impl NetworkEngine {
    /*
    /// Creates the simulation, alongside with encapsulated Network.
    pub fn new() -> Self {
        Self {
            network: None,
            current_step: 0,
            step_increment: DEFAULT_STEP_INCREMENT,
        }
    }
    */

    /// Starts the simulation.
    pub fn run(&mut self) {
        todo!()
    }

    /// Ends the simulation.
    pub fn exit(&mut self) {
        todo!()
    }

    /// Configures the simulation.
    ///
    /// Configuration of the network rebuilds the network from scratch.
    pub fn configure_simulation() -> Self {
        let network_size: usize = usize_input!(
            format!(
                "Configure # of nodes in the network.\n\tMIN: {}\n\tMAX: {}\n->",
                MIN_NETWORK_SIZE, MAX_NETWORK_SIZE
            ),
            DEFAULT_NETWORK_SIZE
        );
        println!("Network size of {}", network_size);
        Self {
            network: Network::new(network_size).unwrap(),
            current_step: 0,
            step_increment: DEFAULT_STEP_INCREMENT,
        }
    }

    /// Advances the simulation by one step.
    pub fn step(&mut self) {
        todo!()
    }

    /// Determines whether the simulation should terminate.
    fn is_finished(&self) -> bool {
        self.network.all_infected()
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
