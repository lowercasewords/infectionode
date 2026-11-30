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
use network::NetworkConfig;
use std::cmp;
use std::cmp::max;
use std::error::Error;
use std::io;
use std::io::Write;

const DEFAULT_NETWORK_SIZE: usize = 4;
const DEFAULT_STEP_INCREMENT: usize = 1;
/// For valid chances between 0 and 100.
pub const DEFAULT_CONNECTION_CHANCE: usize = 30;
/// For valid chances between 0 and 100.
pub const DEFAULT_INFECTION_CHANCE: usize = 30;

const MIN_STEPS: usize = 1;

/// The entry point of the network simulation.
///
/// Allows user to run one network simulation at the time with different allowed configurations.
fn main() -> Result<(), Box<dyn Error>> {
    println!("Welcome to `infectionode`!");

    let mut engine: NetworkEngine = NetworkEngine::configure_simulation()?;

    let mut option: usize = 0;

    loop {
        if engine.user_interface() {
            println!("Exiting...");
            break;
        }
    }

    Ok(())
}

/// Engine that controls the primary simulation through puppeting the given network. Entire simulation is encapsulated in this engine.
struct NetworkEngine {
    /// Only a valid (and existing) option.
    previous_option: usize,
    network: Network,
    current_step: usize,
    step_increment: usize,
}

/// Checks for invalid input, lower and upper bounds for the input, if any errors encountered, resorting to the default value isntead of user provided value.
macro_rules! usize_input {
    () => {{
        print!("\n\t-> ");
        io::stdout().flush().unwrap();

        let mut stdin_input = String::new();
        io::stdin().read_line(&mut stdin_input).unwrap();

        let received_input: &str = stdin_input.trim();

        if received_input.is_empty() {
            Err("")
        } else {
            match received_input.parse::<usize>() {
                Ok(result) => Ok(result),
                Err(_) => Err(""),
            }
        }
    }};
    ($prompt:expr, $default_value:expr, $min_bound:expr, $max_bound:expr) => {{
        print!("{}\n\t-> ", $prompt);
        io::stdout().flush().unwrap();

        let mut return_value: usize = $default_value;
        let mut stdin_input = String::new();
        io::stdin().read_line(&mut stdin_input).unwrap();

        let received_input: Result<usize, std::num::ParseIntError> = stdin_input.trim().parse();
        let valid_input_range = $min_bound..=$max_bound;

        match received_input {
            Ok(result) => {
                if !valid_input_range.contains(&result) {
                    eprintln!(
                        "Value `{}` must be at least `{}` and at most `{}`",
                        result, $min_bound, $min_bound
                    );
                    eprintln!("\n\tUsing default value `{}`", $default_value);
                } else {
                    return_value = result; // Retrieves user input successfully.
                }
            }
            Err(_error) => {
                eprintln!("Invalid input.");
                // Defaulting...
                eprintln!("\n\tUsing default value `{}`", $default_value);
            }
        }
        return_value
    }};
}

impl NetworkEngine {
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
    pub fn configure_simulation() -> Result<Self, String> {
        let network_size: usize = usize_input!(
            format!(
                "Configure # of nodes in the network.\n\tMIN: {}\n\tMAX: {}",
                MIN_NETWORK_SIZE, MAX_NETWORK_SIZE
            ),
            DEFAULT_NETWORK_SIZE,
            MIN_NETWORK_SIZE,
            MAX_NETWORK_SIZE
        );

        let connection_chance: usize = usize_input!(
            format!(
                "Configure the chance for 2 random nodes to be connected.\n\tMIN: {}\n\tMAX: {}",
                0, 100
            ),
            DEFAULT_CONNECTION_CHANCE,
            0,
            100
        );

        let default_infected_nodes: usize = cmp::max(1, network_size / 2);
        let starting_infected_nodes: usize = usize_input!(
            format!(
                "Configure how many nodes will start as infected.\n\tMIN: {}\n\tMAX: {}",
                1,
                network_size - 1
            ),
            default_infected_nodes,
            1,
            network_size - 1
        );

        let infection_chance: usize = usize_input!(
            format!(
                "Configure the infection chance.\n\tMIN: {}\n\tMAX: {}",
                network::MIN_INFECTION_CHANCE,
                100
            ),
            DEFAULT_INFECTION_CHANCE,
            network::MIN_INFECTION_CHANCE,
            100
        );

        // Configuration for the network.
        let config: NetworkConfig = NetworkConfig {
            network_size,
            connection_chance,
            infection_chance,
            starting_infected_nodes,
        };

        // Network instance configured by the user.
        let mut configured_network: Network = Network::new(config)?;

        // Final simulation creation.
        let mut sim: Result<NetworkEngine, String> = Ok(Self {
            network: configured_network,
            current_step: 0,
            step_increment: 0,
            previous_option: 0,
        });

        sim
    }

    /// Provides the user interface for running and analyzing the simulation.
    ///
    /// Returns true if the user interface wants to stop.
    pub fn user_interface(&mut self) -> bool {
        println!("\n");
        println!("==============================================");
        println!("==============================================");
        println!("==============================================");
        println!(
            "============ Current Step: {} ============",
            self.current_step
        );
        println!(
            "============ Step Increment: {} ============",
            self.step_increment
        );
        println!("\t`Enter` to continue... (or any non-number).");
        println!("1: Step-in");
        println!("2: Print `Network Adjacency List`");
        println!("3: Skip Simulation to the End.");
        println!("4: Print `Network Legend'");
        println!("0: Exit.");
        println!("==============================================");
        println!("==============================================");
        println!("==============================================");

        // Capture user input to execute given option.
        let option: usize = usize_input!().unwrap_or(self.previous_option);
        let mut option_recognized: bool = true;
        let mut should_exit: bool = false;
        let delimiter: String = "=".repeat(40);

        // Some usize number was given, pick from one of the numbered options!
        match option {
            0 => {
                println!("--> Exiting...");
                println!("{}", delimiter);
                should_exit = true;
            }
            1 => {
                println!("--> Stepping...");
                println!("{}", delimiter);
                self.step()
            }
            2 => {
                println!("--> Printing Network...");
                println!("{}", delimiter);
                self.print_network();
            }
            3 => {
                println!("--X Not implemented!");
                println!("{}", delimiter);
            }
            4 => {
                println!("--> Printing Legend...");
                println!("{}", delimiter);
                Network::print_legend();
            }
            _ => {
                println!("--X Option: {} not found!", option);
                println!("{}", delimiter);
                option_recognized = false;
            }
        }
        if option_recognized {
            self.previous_option = option;
        }
        should_exit
    }

    /// Advances the simulation by one step.
    pub fn step(&mut self) {
        // Stop if the simulation is done.
        if self.is_finished() {
            println!("Simulation has already infected every node.");
            self.print_status();
            return;
        }

        // Give every previously active infected node one attempt.
        let mut successful_infection = false;
        let mut success_message: String;

        match self.network.attempt_infection() {
            Ok((source, target, true)) => {
                successful_infection = true;
                success_message = format!("Node {} succeded to infect {}", source, target);
            }
            Ok((source, target, false)) => {
                success_message = format!("Node {} failed to infect {}", source, target);
            }
            Err(error) => {
              success_message = format!("Infection error: {}", error)
            },
        }

        // Advance simulation clock.
        self.current_step += 1;

        println!("Step {} completed. {}", self.current_step, success_message);

        self.print_status();

        if self.is_finished() {
            println!("All nodes have been infected!");
        }
        /*
        } else if !self.network.has_active_infections() {
            println!("Infection spread has stopped.");
        }
        */
    }

    /// Prints the network.
    pub fn print_network(&self) {
        self.network.print_adjacency_list()
    }

    /// Determinea whether the simulation should terminate.
    fn is_finished(&self) -> bool {
        self.network.are_all_infected()
    }

    /// Prints the current network statistics.
    ///
    /// AI was used to create the print formatting.
    fn print_status(&self) {
        let total = self.network.get_node_count();
        let infected = self.network.get_infected_count();
        let healthy = self.network.get_healthy_count();
        let active_infected = self.network.get_active_infected_count();

        println!();
        println!("+--------------------------------------+");
        println!("|          NETWORK STATISTICS          |");
        println!("+--------------------------------------+");
        println!("| Current Step:    {:>19} |", self.current_step);
        println!("| Step Increment:   {:>19} |", self.step_increment);
        println!("+--------------------------------------+");
        println!("| Total Nodes:     {:>19} |", total);
        println!("| Healthy Nodes:   {:>19} |", healthy);
        println!("| Infected Nodes:  {:>19} |", infected);
        println!("| Active Infected Nodes:  {:>19} |", active_infected);
        println!("+--------------------------------------+");
        println!();
    }

    /// Generates the final simulation report.
    fn print_report(&self) {
        todo!()
    }
}
