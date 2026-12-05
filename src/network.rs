//! By Artur Agalarian
//! Defines and implements the individual parts of the network.

use rand::prelude::*;
use rand::seq::index::sample;
use std::cmp::max;

/// Maximum possible number of nodes in the network.
pub const MAX_NETWORK_SIZE: usize = 1000;
/// Minimum possible number of nodes in the network.
pub const MIN_NETWORK_SIZE: usize = 2;
pub const MIN_INFECTION_CHANCE: usize = 1;

/// Exists to represent the status of a node instance via text icon.
#[derive(Default, Clone, PartialEq)]
enum Status {
    Infected,
    #[default]
    Healthy,
}
impl Status {
    fn to_char(&self) -> char {
        match self {
            Status::Infected => 'X',
            Status::Healthy => '-',
        }
    }
}

/// The smallest object on the network, the network essentially is defined by the nodes. Analagous to an `endpoint` in the network.
///
/// The core idea is that each individual Node does not have any meaningful functionallity on its own. A node does not know about the existance of other nodes. Even though in the real network, a node (endpoint) has at least the knowledge of the gateway and is able to send messages to it, these two aspects are absent in our simulation.
#[derive(Default, Clone)]
struct Node {
    status: Status,
}

impl Node {
    /// Create a healthy node.
    fn new() -> Self {
        Self {
            status: Status::Healthy,
        }
    }
    /// Turns `this` instance of the node into infected node.
    ///
    /// Returns true if the node was not infected beforehand.
    fn become_infected(&mut self) -> bool {
        if self.status == Status::Infected {
            false
        } else {
            self.status = Status::Infected;
            true
        }
    }
    /// Checks if `this` node is infected.
    fn is_infected(&self) -> bool {
        self.status == Status::Infected
    }

    /// Returns the text character representation of the status of this node.
    pub fn get_icon(&self) -> char {
        self.status.to_char()
    }
}

/// The simulated network which has two primary purposes.
///
/// Acts as a collection of the varied number of nodes. Ultimately, nodes are represented as an undirected graph, either cyclic or acyclic.
/// Provides the node communication mechanisms to the Network Engine. All functionallity in this struct is not intended to be used outside the Network Engine.
pub struct Network {
    /// List of real nodes on the network.
    nodes: Vec<Node>,
    /// Basic adjacency list representing connections between nodes via indices. Indices coorelate to nodes in `nodes` list.
    ///
    /// 1) Each index corresponds to a node.
    /// 2) Each inner Vec contains the indices of its neighbors.
    adjacency_list: Vec<Vec<usize>>,
    /// The configuration parameters of the network. Such as number of nodes, infection chances, edge creation in the network
    config: NetworkConfig,
    /// The indices of the infected nodes in the `nodes` list which have at least one uninfected neighbor node.
    active_infected: Vec<usize>,
    /// List of the banned nodes, they must be infected.
    banned_nodes: Vec<usize>,
}

/// Configuration values for the Network applied during the creation of said network.
#[derive(Debug, Clone, Copy)]
pub struct NetworkConfig {
    /// Number of nodes in the network.
    pub network_size: usize,
    /// Chance for two random node to be connected by an edge. Meant to be undirected.
    pub connection_chance: usize,
    /// The chance for an infected node to successfully infect the healthy/non-infected node.
    pub infection_chance: usize,
    /// How many nodes will start out as infected.
    pub starting_infected_nodes: usize,
}

/// Provides the list of erros for the Network and Nodes
#[derive(Debug, Clone)]
pub enum NetworkError {
    /// The provided node by the index was not found in the list of existing nodes.
    NodeNotFound {
        /// The index of the not found node
        node_index: usize,
    },
    /// The provided input for the configuration of the network was invalid.
    InputBound {
        /// Provided invalid input.
        input: usize,
        /// Minimum allowed input (inclusive).
        min: usize,
        /// Maximum allowed input (inclusive).
        max: usize,
    },
}

impl std::fmt::Display for NetworkError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::NodeNotFound { node_index } => {
                write!(f, "The node at index {} does not exist.", node_index)
            }
            Self::InputBound { input, min, max } => write!(
                f,
                "Invalid input size x={input}. Must be bound by {min} <= x <= {max}."
            ),
        }
    }
}

impl std::error::Error for NetworkError {}

impl Network {
    pub fn new(config: NetworkConfig) -> Result<Self, NetworkError> {
        if Self::is_nonvalid_network_size(config.network_size) {
            return Err(NetworkError::InputBound {
                input: config.network_size,
                min: MIN_NETWORK_SIZE,
                max: MAX_NETWORK_SIZE,
            });
        } else if config.connection_chance > 100 {
            return Err(NetworkError::InputBound {
                input: config.connection_chance,
                min: 0,
                max: 100,
            });
        } else if config.infection_chance < MIN_INFECTION_CHANCE || config.infection_chance > 100 {
            return Err(NetworkError::InputBound {
                input: config.infection_chance,
                min: MIN_INFECTION_CHANCE,
                max: 100,
            });
        }

        println!("Generating barebone network...");
        // Network construction.
        let mut network: Network = Self {
            config,
            nodes: vec![Node::new(); config.network_size],
            adjacency_list: vec![Vec::new(); config.network_size],
            active_infected: Vec::with_capacity(max(1, config.network_size / 2)),
            banned_nodes: Vec::with_capacity(max(1, config.network_size / 2)),
        };
        println!(
            "-> Successfully generated barebone network of size {}.",
            network.get_node_count()
        );

        println!("Applying configurations...");

        // Edge generation.
        println!("Generating network edges...");
        let generated_edges: usize = network.generate_edges();
        println!(
            "-> Successfully generated network with #{} edges.",
            generated_edges
        );

        // Infection introduction.
        println!(
            "Introducing infection into random #{} nodes...",
            config.starting_infected_nodes
        );
        let infected_nodes: usize = network.introduce_infection();
        println!("-> Successfully infected random #{} nodes.", infected_nodes);

        Ok(network)
    }

    /// Prints the Legend for the node icons.
    pub fn print_legend() {
        println!("Node Status Icons:");
        println!("Infected node: {}", Status::Infected.to_char());
        println!("Healthy node: {}", Status::Healthy.to_char());
    }

    /// Prints this Network as the adjacency list.
    pub fn print_adjacency_list(&self) {
        println!("---- NETWORK ----");
        for (v1, v2s) in self.adjacency_list.iter().enumerate() {
            let v1_status: char = self.nodes[v1].get_icon();
            if v2s.is_empty() {
                println!("({},{}): None", v1, v1_status);
            } else {
                // Iterate through each vertex connected to v1.
                let str_v2s: String = v2s
                    .iter()
                    .map(|v2| format!("({},{})", v2, self.nodes[*v2].get_icon()))
                    .collect::<Vec<String>>()
                    .join(" -> ");
                println!("({},{}): {}", v1, v1_status, str_v2s);
            }
        }
    }

    /// Returns the number of infected nodes.
    pub fn get_infected_count(&self) -> usize {
        self.get_node_count() - self.get_healthy_count()
    }

    /// Returns the number of healthy nodes.
    pub fn get_healthy_count(&self) -> usize {
        let mut count: usize = 0;
        for node in &self.nodes {
            if !node.is_infected() {
                count += 1;
            }
        }
        count
    }

    /// Returns the total number of nodes.
    pub fn get_node_count(&self) -> usize {
        self.nodes.len()
    }

    /// Returns true if the given node is infected.
    ///
    /// # Errors
    ///
    /// Function will return an error if:
    /// * `NetworkError:NodeNotFound` -> The provided node index parameter is does not map to the node in the network.
    pub fn is_infected(&self, node_i: usize) -> Result<bool, NetworkError> {
        if let Some(node) = self.nodes.get(node_i) {
            Ok(node.is_infected())
        } else {
            Err(NetworkError::NodeNotFound { node_index: node_i })
        }
    }

    /// Returns the total number of active infected nodes.
    pub fn get_active_infected_count(&self) -> usize {
        self.active_infected.len()
    }

    /// Returns the number of banned (infected) nodes.
    pub fn get_banned_count(&self) -> usize {
        self.banned_nodes.len()
    }

    /// Returns whether all nodes are infected.
    pub fn are_all_infected(&self) -> bool {
        self.get_healthy_count() == 0
    }

    /// Returns whether the infected nodes have no nodes left to infect.
    pub fn is_stalled(&self) -> bool {
        self.get_active_infected_count() == 0
    }

    /// Returns one random infected node that has at least one non-infected neightbor node.
    fn choose_infection(&self) -> Option<usize> {
        self.active_infected.choose(&mut rand::rng()).copied()
    }

    /// Returns the noninfected neighbor of a `source` node.
    fn get_uninfected_neighbor(&self, source_i: usize) -> Option<usize> {
        self.adjacency_list[source_i]
            .iter()
            .copied()
            .filter(|&v2| !self.nodes[v2].is_infected())
            .choose(&mut rand::rng())
    }

    /// Bans the infected node from the network.
    ///
    /// The ban prevents the given infected node from infecting any other node.
    ///
    /// # Errors
    ///
    /// Function will return an error if:
    /// * `NetworkError:NodeNotFound` -> The provided node index is does not map to the node in the network.
    fn ban_node(&mut self, node_i: usize) -> Result<(), NetworkError> {
        if !self.nodes.get(node_i).is_some() {
            return Err(NetworkError::NodeNotFound { node_index: node_i });
        } else if !self.banned_nodes.contains(&node_i) {
            self.banned_nodes.push(node_i);
        }
        Ok(())
    }

    /// Returns the index of a random healthy node next to the infected node to infected.
    ///
    /// The real purpose of this function is to return nodes to attempt the infection on, hence the name of the function.
    #[warn(dead_code)]
    fn choose_to_infect(&self) -> Option<usize> {
        let infected_node: usize = self.choose_infection()?;
        self.get_uninfected_neighbor(infected_node)
    }

    /// Attempts to infect a neighboring node.
    ///
    /// Returns the two vertices corresponding to infected and healthy nodes, respectivelly, with boolean indicating whether infected node infected the healthy node.
    pub fn attempt_infection(&mut self) -> Result<(usize, usize, bool), String> {
        let mut rng = rand::rng();
        // Check for valid infection source.
        let Some(source) = self.choose_infection() else {
            return Err(
                "Err: Could not find an infected node which will attempt infection.".to_string(),
            );
        };
        // Check for valid noninfected target.
        let Some(target) = self.get_uninfected_neighbor(source) else {
            return Err("Err: Could not find a noninfected node to be affected.".to_string());
        };

        // Actual infection
        if rng.random_range(0..100) < self.config.infection_chance {
            self.infect_node(target)?;
            Ok((source, target, true))
        } else {
            Ok((source, target, false))
        }
    }

    /// Performs a successful infection on a noninfected node.
    fn infect_node(&mut self, noninfected: usize) -> Result<(), String> {
        /*
        if !self.nodes.get(infected).is_some() {
            return Err(format!("Err: Infected node {} was not found.", infected));
        };
        */
        if !self.nodes.get(noninfected).is_some() {
            return Err(format!(
                "Err: Noninfected node {} was not found.",
                noninfected
            ));
        };
        let affected_nodes = self.adjacency_list[noninfected].clone();
        let has_infected: bool = self.nodes[noninfected].become_infected();
        if !has_infected {
            return Err("Err: Tried to infect already infected node.".to_string());
        }
        self.update_infected_status(noninfected);
        for neighbor in affected_nodes {
            if self.nodes[neighbor].is_infected() {
                self.update_infected_status(neighbor);
            }
        }

        Ok(())
    }

    /// Updates the active status for a given infected nodes
    fn update_infected_status(&mut self, infected_i: usize) {
        // Is our infected node an active note?
        let is_active: bool = self.adjacency_list[infected_i]
            .iter()
            .any(|&v2| !self.nodes[v2].is_infected());

        match is_active {
            true => {
                if !self.active_infected.contains(&infected_i) {
                    self.active_infected.push(infected_i);
                }
            }
            // Remove all instances just in case there are multiple occurances due to some weird error that shouldn't happen.
            false => self.active_infected.retain(|&node_i| node_i != infected_i),
        }
    }

    /// Returns whether the network size is in valid range.
    fn is_nonvalid_network_size(network_size: usize) -> bool {
        //MIN_NETWORK_SIZE > network_size || network_size > MAX_NETWORK_SIZE
        !(MIN_NETWORK_SIZE..=MAX_NETWORK_SIZE).contains(&network_size)
    }

    /// Generates predictable and random connections/edges between network nodes.
    ///
    /// Every node will always have at least one connection to the other node.
    /// All connections/edges must be undirected.
    /// Returns the number of created
    fn generate_edges(&mut self) -> usize {
        let node_count = self.get_node_count();
        let mut rng = rand::rng();
        let mut edges_generated: usize = 0;

        if node_count < 2 {
            return 0;
        }
        // Connect every node sequentially first to guarantee that every node is connected.
        for node_index in 0..(node_count - 1) {
            self.adjacency_list[node_index].push(node_index + 1);
            self.adjacency_list[node_index + 1].push(node_index);
            //println!("Connect {} to {}", node_index, node_index + 1);
            edges_generated += 1;
        }

        if node_count > 2 {
            // Connect last and first nodes
            self.adjacency_list[node_count - 1].push(0);
            self.adjacency_list[0].push(node_count - 1);
            //println!("Connect {} to {}", 0, node_count - 1);
            edges_generated += 1;
        }

        // Generate random connections.
        for v1 in 0..node_count {
            for v2 in (v1 + 1)..node_count {
                // If not connected already
                if !self.adjacency_list[v1].contains(&v2)
                    && rng.random_range(0..100) < self.config.connection_chance
                {
                    self.adjacency_list[v1].push(v2);
                    self.adjacency_list[v2].push(v1);
                    //println!("Connect {} to {}", v1, v2);
                    edges_generated += 1;
                }
            }
        }
        edges_generated
    }

    /// Introduces the initial infection into the network.
    ///
    /// Returns the number of infected nodes.
    fn introduce_infection(&mut self) -> usize {
        let mut rng = rand::rng();
        // This counter acts more as the confirmation that a set number of nodes that require to be infected actually become infected.
        let mut infected_nodes: usize = 0;

        if self.config.starting_infected_nodes > self.get_node_count()
            || self.config.starting_infected_nodes < 1
        {
            return 0;
        }

        // Unique set sample of will-be infected nodesc
        let infected_indices = sample(
            &mut rng,
            self.get_node_count(),
            self.config.starting_infected_nodes,
        );
        for node_index in infected_indices.iter() {
            if let Err(e) = self.infect_node(node_index) {
                println!("ERROR:Node {} caused \n{}", node_index, e);
            } else {
                infected_nodes += 1;
            }
        }
        infected_nodes
    }
}
