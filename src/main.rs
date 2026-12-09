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
use network::NetworkError;

use std::cmp;
use std::error::Error;
use std::io;
use std::io::Write;

const DEFAULT_NETWORK_SIZE: usize = 50;
/// For valid chances between 0 and 100.
const DEFAULT_CONNECTION_CHANCE: usize = 30;
/// For valid chances between 0 and 100.
const DEFAULT_INFECTION_CHANCE: usize = 30;
const DEFAULT_DETECTION_CHANCE: usize = 20;
const DEFAULT_STEPS: usize = 5;

/// Minimum step increment allowed for the simulation.
const MIN_STEPS: usize = 1;
/// Maximum step increment allowed for the simulation.
const MAX_STEPS: usize = 1000;

/// The entry point of the network simulation.
///
/// Returns true if the entire network has been infected during the simulation, or false if the infection has failed to infect the entire network.
/// Allows user to run one network simulation at the time with different allowed configurations.
fn main() -> Result<(), Box<dyn Error>> {
    println!("Welcome to `infectionode`!");

    let mut engine: NetworkEngine = NetworkEngine::configure_simulation()?;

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
    is_finished: bool,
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
    /// Configures the simulation.
    ///
    /// Configuration of the network rebuilds the network from scratch.
    pub fn configure_simulation() -> Result<Self, NetworkError> {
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

        let detection_chance: usize = usize_input!(
            format!(
                "Configure the detection chance. \n\tMIN: {}\n\tMAX: {}",
                0, 100
            ),
            DEFAULT_DETECTION_CHANCE,
            0,
            100
        );

        // Configuration for the network.
        let config: NetworkConfig = NetworkConfig {
            network_size,
            connection_chance,
            infection_chance,
            starting_infected_nodes,
            detection_chance,
        };

        // Network instance configured by the user.
        let configured_network: Network = Network::new(config)?;

        // Final simulation creation.
        let sim: Result<NetworkEngine, NetworkError> = Ok(Self {
            network: configured_network,
            current_step: 0,
            step_increment: DEFAULT_STEPS,
            previous_option: 0,
            is_finished: false,
        });

        sim
    }

    /// Provides the user interface for running and analyzing the simulation.
    ///
    /// Returns true if the user interface wants to stop.
    pub fn user_interface(&mut self) -> bool {
        let optional_denial: &str = if self.is_finished { "\u{1F6AB} " } else { "" };
        let network_infected: bool = self.network.get_healthy_count() == 0;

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

        // When the finished is finished
        if self.is_finished {
            // Append characters
            let preap: &str = "\u{25B6}";
            let postap: &str = "\u{25C0}";

            println!("-----------------------------");
            println!("{} Simulation is finished. {}\n", preap, postap);
            if network_infected {
                println!("{} Entire network has been infected! {}", preap, postap);
            } else {
                println!(
                    "{} Infection failed to spread to every node. {}",
                    preap, postap
                );
            }
            println!("-----------------------------");
        }
        println!("\n\tPress `Enter` to continue... (or any non-number).");
        println!(
            "{}1: Progress Simulation by {} Steps.",
            optional_denial, self.step_increment
        );
        println!("{}2: Skip Simulation to the End.", optional_denial);
        println!("{}3: Configure Step Increment.", optional_denial);
        println!("4: Print Network Legend.");
        println!("5: Print Network Adjacency List.");
        println!("6: Print Network Statistics.");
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
                if self.is_finished {
                    println!("Cannot continue, simulation is finished.");
                } else {
                    println!("--> Making {} steps...", self.step_increment);
                    println!("{}", delimiter);
                    self.progress_steps();
                }
            }
            2 => {
                if self.is_finished {
                    println!("Cannot continue, simulation is finished.");
                } else {
                    println!("--X Performing Entire Simulation...");
                    println!("{}", delimiter);
                    let mut steps_done: usize = 1;
                    while !self.network.are_all_infected() && !self.network.is_stalled() {
                        if let Err(e) = self.step() {
                            println!("Error occured at step {}, aborting...\n{}", steps_done, e);
                            break;
                        }
                        steps_done += 1;
                    }
                    self.is_finished = true;
                    println!("Simulation is finished.");
                    self.print_status();
                    println!("=> Completed {} steps.", self.current_step);
                }
            }
            3 => {
                if self.is_finished {
                    println!("Cannot continue, simulation is finished.");
                } else {
                    println!("--> Configuring Step Increments...");
                    let increments: usize = usize_input!(
                        format!(
                            "Configure the step increments.\n\tMIN: {}\n\tMAX: {}",
                            MIN_STEPS, MAX_STEPS
                        ),
                        DEFAULT_STEPS,
                        MIN_STEPS,
                        MAX_STEPS
                    );
                    self.step_increment = increments;
                    println!("Using {} step incremenets.", increments);
                }
            }
            4 => {
                println!("--> Printing Legend...");
                println!("{}", delimiter);
                Network::print_legend();
            }
            5 => {
                println!("--> Printing Network...");
                println!("{}", delimiter);
                self.print_network();
            }
            6 => {
                println!("--> Printing Statistics...");
                println!("{}", delimiter);
                self.print_status();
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

    /// Progresses the simulation by the steps specified by `step_increment`.
    pub fn progress_steps(&mut self) {
        let errors: usize = 0;
        let mut infected_nodes: usize = 0;
        for _step in self.current_step..self.current_step + self.step_increment {
            match self.step() {
                Ok(is_infected) => {
                    if is_infected {
                        infected_nodes += 1;
                    }
                }
                Err(e) => {
                    println!("{}", e);
                    break;
                }
            }
        }
        self.print_status();

        println!("=> {} errors occured", errors);
        println!("=> {} new infected nodes", infected_nodes);
        println!("=> Completed {} steps.", self.current_step);
    }

    /// Advances the simulation by one step.
    fn step(&mut self) -> Result<bool, NetworkError> {
        // Stop if the simulation is done.
        if self.network.are_all_infected() {
            self.is_finished = true;
            println!("\u{26A0}\u{FE0F} Ending the simulation...\nAll nodes have been infected!");
            return Err(NetworkError::InfectionDeadend {});
        } else if self.network.is_stalled() {
            self.is_finished = true;
            println!(
                "\u{26A0}\u{FE0F} Ending the simulation...\nInfected nodes cannot infect any more nodes!"
            );
            return Err(NetworkError::InfectionDeadend {});
        }
        // Give every previously active infected node one attempt.
        let to_return: Result<bool, NetworkError> = match self.network.attempt_infection() {
            Ok((source, target, 0)) => {
                println!(
                    "\u{2705} Node #{} succeeded infected node #{}.",
                    source, target
                );
                Ok(true)
            }
            Ok((source, target, 1)) => {
                println!(
                    "\u{274C} Node #{} failed to infect Node #{}.",
                    source, target
                );
                Ok(false)
            }
            Ok((source, target, 2)) => {
                println!(
                    "\u{2757} Node #{} banned trying to infect Node #{}.",
                    source, target
                );
                Ok(false)
            }
            Ok((_, _, _)) => {
                println!("Unknown result of the step!");
                Err(NetworkError::InvalidAction {})
            }
            Err(error) => {
                println!("\u{2757} Infection error:==>\n{}\n<==", error);
                Err(error)
            }
        };

        // Advance simulation clock.
        self.current_step += 1;

        to_return
    }

    /// Prints the network.
    pub fn print_network(&self) {
        self.network.print_adjacency_list()
    }

    /// Prints the current network statistics.
    ///
    /// AI was used to create the print formatting.
    fn print_status(&self) {
        let total = self.network.get_node_count();
        let infected = self.network.get_infected_count();
        let healthy = self.network.get_healthy_count();
        let active_infected = self.network.get_active_infected_count();
        let banned_infected = self.network.get_banned_count();

        println!();
        println!("+--------------------------------------+");
        println!("|          NETWORK STATISTICS          |");
        println!("+--------------------------------------+");
        println!("| Current Step:    {:>5} |", self.current_step);
        println!("| Step Increment:   {:>5} |", self.step_increment);
        println!("+--------------------------------------+");
        println!("| Total Nodes:     {:>5} |", total);
        println!(
            "| Healthy Nodes: {}  {:>5} |",
            crate::network::Status::Healthy.to_icon(),
            healthy
        );
        println!(
            "| Infected Nodes: {} {:>5} |",
            crate::network::Status::Dangerous.to_icon(),
            infected
        );
        println!("| Active Infected Nodes:  {:>5} |", active_infected);
        println!(
            "| Banned Infected Nodes: {}  {:>5} |",
            crate::network::Status::Banned.to_icon(),
            banned_infected
        );
        println!("+--------------------------------------+");
        println!();
    }
}
