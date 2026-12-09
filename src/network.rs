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
#[derive(Default, Clone, PartialEq, Debug)]
pub enum Status {
    Dangerous,
    #[default]
    Healthy,
    /// Infected and Banned
    Banned,
}
impl Status {
    pub fn to_icon(&self) -> &str {
        match self {
            Status::Dangerous => "\u{1F7E1}",
            Status::Healthy => "\u{1F7E2}",
            Status::Banned => "\u{26D4}",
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
    /// # Errors
    ///
    /// `Network::DuplicateInfection`: if attempted to infect already duplicated node
    fn become_infected(&mut self) -> Result<(), NetworkError> {
        if self.status == Status::Dangerous || self.status == Status::Banned {
            Err(NetworkError::DuplicateInfection {})
        } else {
            self.status = Status::Dangerous;
            Ok(())
        }
    }

    /// Turns `this` infected instance of the node into banned node.
    ///
    /// # Errors
    ///
    /// `NetworkError::DuplicateBan`: if attempted to ban already banned node.
    /// `NetworkError::InvalidBan`: if attempted to ban a node that cannot be banned.
    fn ban_node(&mut self) -> Result<(), NetworkError> {
        if self.status == Status::Banned {
            Err(NetworkError::DuplicateBan {})
        } else if self.status == Status::Dangerous {
            self.status = Status::Banned;
            Ok(())
        } else {
            Err(NetworkError::InvalidBan {})
        }
    }

    /// Returns true if `this` node can be infected, such as being healthy.
    fn is_vulnerable(&self) -> bool {
        self.status == Status::Healthy
    }

    /// Checks if `this` node is infected.
    fn is_infected(&self) -> bool {
        self.status == Status::Dangerous || self.status == Status::Banned
    }

    /// Checks if `this` node is banned.
    fn is_banned(&self) -> bool {
        self.status == Status::Banned
    }

    /// Returns the text character representation of the status of this node.
    pub fn get_icon(&self) -> &str {
        self.status.to_icon()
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
    /// The non-banned indices of the infected nodes in the `nodes` list which have at least one uninfected neighbor node.
    active_infected: Vec<usize>,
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
    /// Chance for the node infected node to be detected and banned from the network during infection attempt.
    pub detection_chance: usize,
}

/// Provides the list of erros for the Network and Nodes
#[derive(Debug, Clone)]
pub enum NetworkError {
    /// No more infections can occur, but attempt was made.
    InfectionDeadend {},
    /// The provided node by the index was not found in the list of existing nodes.
    NodeNotFound {
        /// The index of the not found node
        node_index: usize,
    },
    /// The arbitrarily accessed node does not exist.
    NodeInvalid {},
    /// The provided input for the configuration of the network was invalid.
    InputBound {
        /// Provided invalid input.
        input: usize,
        /// Minimum allowed input (inclusive).
        min: usize,
        /// Maximum allowed input (inclusive).
        max: usize,
    },
    /// Attempted to infect the referenced node that has already been infected.
    DuplicateInfection {},
    /// Attempted to ban the node that has already been banned.
    DuplicateBan {},
    /// Attempted to ban a non-infected node.
    InvalidBan {},
    /// Invalid action was performed
    InvalidAction {},
}

impl std::fmt::Display for NetworkError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::InfectionDeadend {} => {
                write!(
                    f,
                    "Cannot perform anymore actions, no more infections can occur!"
                )
            }
            Self::NodeNotFound { node_index } => {
                write!(f, "The node at index {} does not exist.", node_index)
            }
            Self::NodeInvalid {} => {
                write!(f, "The node does not exist.")
            }
            Self::InputBound { input, min, max } => write!(
                f,
                "Invalid input size x={input}. Must be bound by {min} <= x <= {max}."
            ),
            Self::DuplicateInfection {} => {
                write!(f, "Cannot infect node as it is already infected.")
            }
            Self::DuplicateBan {} => {
                write!(f, "Cannot ban the node that is it is already banned.")
            }
            Self::InvalidBan {} => {
                write!(f, "Cannot ban the node as it is not infected.")
            }
            Self::InvalidAction {} => {
                write!(f, "Unknown Invalid action has been performed")
            }
        }
    }
}

impl std::error::Error for NetworkError {}

impl Network {
    /// Creates the configured Network.
    ///
    /// # Errors
    ///
    /// `NetworkError::InputBound`: the provided configuration value was out of bounds!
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
        } else if config.starting_infected_nodes < 1
            || config.starting_infected_nodes > config.network_size
        {
            return Err(NetworkError::InputBound {
                input: config.starting_infected_nodes,
                min: 1,
                max: config.network_size,
            });
        } else if config.detection_chance > 100 {
            return Err(NetworkError::InputBound {
                input: config.detection_chance,
                min: 0,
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
        let infected_nodes: usize = network.introduce_infection()?;
        println!("-> Successfully infected random #{} nodes.", infected_nodes);

        Ok(network)
    }

    /// Prints the Network Legend.
    ///
    /// Print statements with formatting were generated by AI.
    pub fn print_legend() {
        println!();
        println!("+--------------------------------------------------+");
        println!("|              NETWORK LEGEND                     |");
        println!("+--------------------------------------------------+");

        println!();
        println!("NODE STATUS");
        println!("----------------------------------------------------");
        println!(
            "  {}  Healthy   - Not infected; vulnerable to infection.",
            Status::Healthy.to_icon()
        );
        println!(
            "  {}  Dangerous - Infected; can spread the infection.",
            Status::Dangerous.to_icon()
        );
        println!(
            "  {}  Banned    - Infected; prevented from spreading.",
            Status::Banned.to_icon()
        );

        println!();
        println!("INFECTION RULES");
        println!("----------------------------------------------------");
        println!("  1. Dangerous nodes can attempt to infect healthy neighbors.");
        println!("  2. Successful infection turns a healthy node into Dangerous.");
        println!("  3. Failed infection attempts may result in detection.");
        println!("  4. Detected nodes are banned and cannot spread infection.");
        println!("  5. Banned nodes remain infected.");
        println!("  6. A node without healthy neighbors cannot spread infection.");

        println!();
        println!("NETWORK REPRESENTATION");
        println!("----------------------------------------------------");
        println!("  Each row represents one node.");
        println!("  Numbers represent node indices.");
        println!("  Arrows represent connections between nodes.");
        println!("  Connections are undirected.");
        println!("  Active infected nodes have at least one healthy neighbor.");

        println!("+--------------------------------------------------+");
        println!();
    }

    /// Prints this Network as the adjacency list.
    ///
    /// Print statements with formatting were generated by AI.
    pub fn print_adjacency_list(&self) {
        let node_count = self.get_node_count();
        let infected_count = self.get_infected_count();
        let healthy_count = self.get_healthy_count();
        let banned_count = self.get_banned_count();
        let active_count = self.get_active_infected_count();

        // Each undirected edge is represented twice in the adjacency list.
        let edge_count: usize = self
            .adjacency_list
            .iter()
            .map(|neighbors| neighbors.len())
            .sum::<usize>()
            / 2;

        println!();
        println!("+----------------------------------------------------------+");
        println!("|                    NETWORK TOPOLOGY                      |");
        println!("+----------------------------------------------------------+");

        println!(
            "| Nodes: {:<5} | Edges: {:<5} | Active infected: {:<5} |",
            node_count, edge_count, active_count
        );

        println!("+----------------------------------------------------------+");

        println!(
            "| Healthy: {:<5} | Infected: {:<5} | Banned: {:<5} |",
            healthy_count, infected_count, banned_count
        );

        println!("+----------------------------------------------------------+");

        println!(
            "| {:<6} | {:<8} | {:<6} | {:<30} |",
            "Node", "Status", "Degree", "Neighbors"
        );

        println!("+----------------------------------------------------------+");

        for (node_i, neighbors) in self.adjacency_list.iter().enumerate() {
            let node = &self.nodes[node_i];

            let status = node.get_icon();
            let degree = neighbors.len();

            let neighbor_list = if neighbors.is_empty() {
                "None".to_string()
            } else {
                neighbors
                    .iter()
                    .map(|neighbor| neighbor.to_string())
                    .collect::<Vec<String>>()
                    .join(", ")
            };

            println!(
                "| {:<6} | {:<8} | {:<6} | {:<30} |",
                node_i, status, degree, neighbor_list
            );
        }

        println!("+----------------------------------------------------------+");
        println!();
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

    /// Returns the total number of active infected nodes.
    pub fn get_active_infected_count(&self) -> usize {
        self.active_infected.len()
    }

    /// Returns the number of banned (infected) nodes.
    pub fn get_banned_count(&self) -> usize {
        self.nodes.iter().filter(|&node| node.is_banned()).count()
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
            .filter(|&v2| self.nodes[v2].is_vulnerable())
            .choose(&mut rand::rng())
    }

    /// Bans the infected node from the network.
    ///
    /// The ban prevents the given infected node from infecting any other node.
    ///
    /// # Errors
    ///
    /// Function will return an error if:
    /// `NetworkError:NodeNotFound` -> The provided node index is does not map to the node in the network.
    fn ban_node(&mut self, node_i: usize) -> Result<(), NetworkError> {
        let Some(node) = self.nodes.get_mut(node_i) else {
            return Err(NetworkError::NodeNotFound { node_index: node_i });
        };

        node.ban_node()?;
        self.active_infected.retain(|&banned_i| banned_i != node_i);

        Ok(())
    }

    /// Attempts to infect a neighboring node.
    ///
    /// Returns the two vertices corresponding to infected and healthy nodes, respectivelly, with number indicating the result:
    /// `0`: Infection was sucessful.
    /// `1`: Infection was unsucessful, not ban.
    /// `2`: Infection was unsucessful, infection node was banned.
    ///
    /// # Errors
    ///
    /// `NetworkError::NodeInvalid`: If the valid infection node that will attempt the infection c could not have been picked, or if its neightbor, the valid noninfected node, that will be attempted to be infected could not have been picked.
    /// `NetworkError::NodeNotFound`: If the provided noninfected node was not found.
    /// `NetworkError::DuplicateInfection`: If the provided noninfected node was actually infected.
    pub fn attempt_infection(&mut self) -> Result<(usize, usize, usize), NetworkError> {
        let mut rng = rand::rng();
        // Check for valid infection source.
        let Some(source) = self.choose_infection() else {
            return Err(NetworkError::NodeInvalid {});
        };
        // Check for valid noninfected target.
        let Some(target) = self.get_uninfected_neighbor(source) else {
            return Err(NetworkError::NodeInvalid {});
        };

        let infection_chance: u32 = rng.random_range(0..100);

        let detection_chance = if infection_chance >= self.config.infection_chance as u32 {
            Some(rng.random_range(0..100))
        } else {
            None
        };

        self.compute_infection_attempt(source, target, infection_chance, detection_chance)
    }

    /// Given the random roles and infection information, determine infection attempt result.
    ///
    /// Exists as a helper function to the `attemp_infection` in order to have an abiility to provide determenistic infection and detection values.
    fn compute_infection_attempt(
        &mut self,
        source: usize,
        target: usize,
        infection_chance: u32,
        detection_chance: Option<u32>,
    ) -> Result<(usize, usize, usize), NetworkError> {
        if infection_chance < self.config.infection_chance as u32 {
            self.infect_node(target)?;
            Ok((source, target, 0))
        } else if detection_chance.is_some_and(|roll| roll < self.config.detection_chance as u32) {
            self.ban_node(source)?;
            Ok((source, target, 2))
        } else {
            Ok((source, target, 1))
        }
    }

    /// Performs a successful infection on a noninfected node.
    ///
    /// # Errors
    ///
    /// `NetworkError::NodeNotFound`: If the provided noninfected node was not found.
    /// `NetworkError::DuplicateInfection`: If the provided noninfected node was actually infected.
    fn infect_node(&mut self, noninfected: usize) -> Result<(), NetworkError> {
        if !self.nodes.get(noninfected).is_some() {
            return Err(NetworkError::NodeNotFound {
                node_index: noninfected,
            });
        };
        let affected_nodes = self.adjacency_list[noninfected].clone();
        self.nodes[noninfected].become_infected()?;
        self.update_infected_status(noninfected);
        for neighbor in affected_nodes {
            if self.nodes[neighbor].is_infected() {
                self.update_infected_status(neighbor);
            }
        }

        Ok(())
    }

    /// Updates the active status for a given infected node. This ensures that the provided infected node is indeed active, meaning it is not banned and is connected to at least one healthy node to infect.
    fn update_infected_status(&mut self, infected_i: usize) {
        // Is our infected node an active note?
        let is_active: bool = !self.nodes[infected_i].is_banned()
            && self.adjacency_list[infected_i]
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
    /// Returns the number of created.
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
    ///
    /// # Errors
    ///
    /// `NetworkError::NodeInvalid`: If the configured number of nodes do not match the actual size of the network.
    /// `NetworkError::NodeNotFound`: If the provided noninfected node was not found.
    /// `NetworkError::DuplicateInfection`: If the provided noninfected node was actually infected.
    fn introduce_infection(&mut self) -> Result<usize, NetworkError> {
        let mut rng = rand::rng();
        // This counter acts more as the confirmation that a set number of nodes that require to be infected actually become infected.
        let mut infected_nodes: usize = 0;

        if self.config.starting_infected_nodes > self.get_node_count()
            || self.config.starting_infected_nodes < 1
        {
            return Err(NetworkError::NodeInvalid {});
        }

        // Unique set sample of will-be infected nodesc
        let infected_indices = sample(
            &mut rng,
            self.get_node_count(),
            self.config.starting_infected_nodes,
        );
        for node_index in infected_indices.iter() {
            self.infect_node(node_index)?;
            infected_nodes += 1;
        }
        Ok(infected_nodes)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    // ---------------------------------------------------------
    // Test helpers
    // ---------------------------------------------------------

    fn test_config(
        network_size: usize,
        connection_chance: usize,
        infection_chance: usize,
        starting_infected_nodes: usize,
        detection_chance: usize,
    ) -> NetworkConfig {
        NetworkConfig {
            network_size,
            connection_chance,
            infection_chance,
            starting_infected_nodes,
            detection_chance,
        }
    }

    /// Constructs a network without random edge generation.
    fn bare_network(size: usize, connection_chance: usize) -> Network {
        Network {
            nodes: vec![Node::new(); size],
            adjacency_list: vec![Vec::new(); size],
            config: test_config(size, connection_chance, 100, 1, 0),
            active_infected: Vec::new(),
        }
    }

    /// Constructs a network with explicitly defined topology and statuses.
    ///
    /// Active infected nodes are calculated using the actual
    /// update_infected_status implementation.
    fn controlled_network(
        adjacency_list: Vec<Vec<usize>>,
        statuses: &[Status],
        infection_chance: usize,
        detection_chance: usize,
    ) -> Network {
        assert_eq!(adjacency_list.len(), statuses.len());

        let mut network = Network {
            nodes: statuses
                .iter()
                .map(|status| Node {
                    status: status.clone(),
                })
                .collect(),
            adjacency_list,
            config: test_config(statuses.len(), 0, infection_chance, 1, detection_chance),
            active_infected: Vec::new(),
        };

        for node_i in 0..network.get_node_count() {
            if network.nodes[node_i].is_infected() {
                network.update_infected_status(node_i);
            }
        }

        network
    }

    /// Checks the active infected invariant.
    fn assert_active_infected_invariant(network: &Network) {
        let mut seen = vec![false; network.get_node_count()];

        for &node_i in &network.active_infected {
            assert!(node_i < network.get_node_count());
            assert!(!seen[node_i], "Duplicate active node: {node_i}");

            seen[node_i] = true;

            assert!(
                network.nodes[node_i].is_infected(),
                "Active node {node_i} is not infected"
            );

            assert!(
                !network.nodes[node_i].is_banned(),
                "Active node {node_i} is banned"
            );

            assert!(
                network.adjacency_list[node_i]
                    .iter()
                    .any(|&neighbor| network.nodes[neighbor].is_vulnerable()),
                "Active node {node_i} has no healthy neighbors"
            );
        }

        for node_i in 0..network.get_node_count() {
            let should_be_active = network.nodes[node_i].is_infected()
                && !network.nodes[node_i].is_banned()
                && network.adjacency_list[node_i]
                    .iter()
                    .any(|&neighbor| network.nodes[neighbor].is_vulnerable());

            assert_eq!(
                seen[node_i], should_be_active,
                "Incorrect active status for node {node_i}"
            );
        }
    }

    // ---------------------------------------------------------
    // 1. Configuration and initialization
    // ---------------------------------------------------------

    #[test]
    fn test_valid_configuration_boundaries() {
        let minimum = test_config(2, 0, 1, 1, 0);
        let network = Network::new(minimum).unwrap();

        assert_eq!(network.get_node_count(), 2);
        assert_eq!(network.get_infected_count(), 1);

        let maximum = test_config(1000, 0, 100, 1, 100);
        let network = Network::new(maximum).unwrap();

        assert_eq!(network.get_node_count(), 1000);
        assert_eq!(network.get_infected_count(), 1);
    }

    #[test]
    fn test_invalid_network_size() {
        for size in [0, 1, MAX_NETWORK_SIZE + 1] {
            let config = test_config(size, 0, 100, 1, 0);

            let result = Network::new(config);

            assert!(
                matches!(result, Err(NetworkError::InputBound { .. })),
                "Expected InputBound for network size {size}"
            );
        }
    }

    #[test]
    fn test_invalid_connection_chance() {
        let config = test_config(5, 101, 100, 1, 0);

        assert!(matches!(
            Network::new(config),
            Err(NetworkError::InputBound { .. })
        ));
    }

    #[test]
    fn test_invalid_infection_chance() {
        for chance in [0, 101] {
            let config = test_config(5, 0, chance, 1, 0);

            assert!(matches!(
                Network::new(config),
                Err(NetworkError::InputBound { .. })
            ));
        }
    }

    #[test]
    fn test_invalid_detection_chance() {
        let config = test_config(5, 0, 100, 1, 101);

        assert!(matches!(
            Network::new(config),
            Err(NetworkError::InputBound { .. })
        ));
    }

    #[test]
    fn test_invalid_starting_infected_nodes() {
        for starting_infected in [0, 6] {
            let config = test_config(5, 0, 100, starting_infected, 0);

            assert!(
                matches!(Network::new(config), Err(NetworkError::InputBound { .. })),
                "Expected InputBound for {starting_infected} initial infections"
            );
        }
    }

    // ---------------------------------------------------------
    // 2. Network topology and adjacency integrity
    // ---------------------------------------------------------

    #[test]
    fn test_generate_edges_baseline_topology() {
        // Two-node network.
        let mut two_node_network = bare_network(2, 0);

        let edge_count = two_node_network.generate_edges();

        assert_eq!(edge_count, 1);
        assert_eq!(two_node_network.adjacency_list[0], vec![1]);
        assert_eq!(two_node_network.adjacency_list[1], vec![0]);

        // Larger network.
        let mut network = bare_network(5, 0);

        let edge_count = network.generate_edges();

        assert_eq!(edge_count, 5);

        for node_i in 0..5 {
            assert_eq!(network.adjacency_list[node_i].len(), 2);
        }

        assert_eq!(network.adjacency_list[0], vec![1, 4]);
    }

    #[test]
    fn test_generate_edges_integrity() {
        for connection_chance in [0, 100] {
            let mut network = bare_network(10, connection_chance);

            network.generate_edges();

            let size = network.get_node_count();

            for node_i in 0..size {
                let neighbors = &network.adjacency_list[node_i];

                // Every node must have at least one neighbor.
                assert!(!neighbors.is_empty());

                // No duplicate neighbors.
                let mut unique_neighbors = neighbors.clone();
                unique_neighbors.sort_unstable();
                unique_neighbors.dedup();

                assert_eq!(
                    neighbors.len(),
                    unique_neighbors.len(),
                    "Duplicate neighbors at node {node_i}"
                );

                for &neighbor in neighbors {
                    // Every index must be valid.
                    assert!(neighbor < size);

                    // No self-connections.
                    assert_ne!(node_i, neighbor);

                    // Every edge must be undirected.
                    assert!(network.adjacency_list[neighbor].contains(&node_i));
                }
            }

            if connection_chance == 100 {
                for node_i in 0..size {
                    assert_eq!(network.adjacency_list[node_i].len(), size - 1);
                }
            }

            // Verify graph connectivity.
            let mut visited = vec![false; size];
            let mut stack = vec![0];

            visited[0] = true;

            while let Some(node_i) = stack.pop() {
                for &neighbor in &network.adjacency_list[node_i] {
                    if !visited[neighbor] {
                        visited[neighbor] = true;
                        stack.push(neighbor);
                    }
                }
            }

            assert!(
                visited.iter().all(|&visited| visited),
                "Network is disconnected"
            );
        }
    }

    // ---------------------------------------------------------
    // 3. Initial infection distribution
    // ---------------------------------------------------------

    #[test]
    fn test_initial_infection_count() {
        let config = test_config(10, 0, 100, 3, 0);

        let network = Network::new(config).unwrap();

        assert_eq!(network.get_infected_count(), 3);
        assert_eq!(network.get_healthy_count(), 7);

        assert_eq!(
            network.get_infected_count() + network.get_healthy_count(),
            network.get_node_count()
        );

        assert_active_infected_invariant(&network);
    }

    #[test]
    fn test_initial_infection_all_nodes() {
        let config = test_config(5, 0, 100, 5, 0);

        let network = Network::new(config).unwrap();

        assert_eq!(network.get_infected_count(), 5);
        assert_eq!(network.get_healthy_count(), 0);

        assert!(network.are_all_infected());
        assert!(network.is_stalled());

        assert_eq!(network.get_active_infected_count(), 0);

        assert_active_infected_invariant(&network);
    }

    // ---------------------------------------------------------
    // 4. Node state transitions and banning
    // ---------------------------------------------------------

    #[test]
    fn test_node_state_transitions() {
        let mut node = Node::new();

        assert!(node.is_vulnerable());
        assert!(!node.is_infected());
        assert!(!node.is_banned());

        // Healthy -> Dangerous.
        assert!(node.become_infected().is_ok());

        assert!(!node.is_vulnerable());
        assert!(node.is_infected());
        assert!(!node.is_banned());

        // Duplicate infection.
        assert!(matches!(
            node.become_infected(),
            Err(NetworkError::DuplicateInfection {})
        ));

        // Dangerous -> Banned.
        assert!(node.ban_node().is_ok());

        assert!(!node.is_vulnerable());
        assert!(node.is_infected());
        assert!(node.is_banned());

        // Duplicate ban.
        assert!(matches!(
            node.ban_node(),
            Err(NetworkError::DuplicateBan {})
        ));

        // Duplicate infection on banned node.
        assert!(matches!(
            node.become_infected(),
            Err(NetworkError::DuplicateInfection {})
        ));

        // A healthy node cannot be banned.
        let mut healthy_node = Node::new();

        assert!(matches!(
            healthy_node.ban_node(),
            Err(NetworkError::InvalidBan {})
        ));
    }

    #[test]
    fn test_banned_nodes_remain_infected() {
        let mut network = controlled_network(
            vec![vec![1], vec![0, 2], vec![1]],
            &[Status::Banned, Status::Dangerous, Status::Healthy],
            100,
            0,
        );

        assert_eq!(network.get_infected_count(), 2);
        assert_eq!(network.get_healthy_count(), 1);
        assert_eq!(network.get_banned_count(), 1);

        assert_eq!(network.get_active_infected_count(), 1);

        assert!(network.is_infected(0).unwrap());
        assert!(network.is_infected(1).unwrap());
        assert!(!network.is_infected(2).unwrap());

        assert_active_infected_invariant(&network);
    }

    #[test]
    fn test_banning_removes_node_from_active_infected() {
        let mut network = controlled_network(
            vec![vec![1], vec![0]],
            &[Status::Dangerous, Status::Healthy],
            100,
            0,
        );

        assert_eq!(network.get_active_infected_count(), 1);

        assert!(network.ban_node(0).is_ok());

        assert_eq!(network.get_banned_count(), 1);
        assert_eq!(network.get_infected_count(), 1);
        assert_eq!(network.get_healthy_count(), 1);
        assert_eq!(network.get_active_infected_count(), 0);

        assert_active_infected_invariant(&network);
    }

    // ---------------------------------------------------------
    // 5. Infection propagation and active tracking
    // ---------------------------------------------------------

    #[test]
    fn test_successful_infection() {
        let mut network = controlled_network(
            vec![vec![1], vec![0]],
            &[Status::Dangerous, Status::Healthy],
            100,
            0,
        );

        let result = network.attempt_infection().unwrap();

        assert_eq!(result, (0, 1, 0));

        assert!(network.is_infected(0).unwrap());
        assert!(network.is_infected(1).unwrap());

        assert_eq!(network.get_infected_count(), 2);
        assert_eq!(network.get_healthy_count(), 0);
        assert_eq!(network.get_active_infected_count(), 0);

        assert_active_infected_invariant(&network);
    }

    #[test]
    fn test_infection_updates_active_neighbors() {
        let mut network = controlled_network(
            vec![vec![1], vec![0, 2], vec![1]],
            &[Status::Dangerous, Status::Healthy, Status::Healthy],
            100,
            0,
        );

        assert_eq!(network.active_infected, vec![0]);

        // Infect the middle node.
        network.infect_node(1).unwrap();

        assert!(network.nodes[1].is_infected());

        // Node 0 has no remaining healthy neighbors.
        assert!(!network.active_infected.contains(&0));

        // Node 1 can still infect node 2.
        assert!(network.active_infected.contains(&1));

        assert_eq!(network.get_active_infected_count(), 1);

        assert_active_infected_invariant(&network);
    }

    #[test]
    fn test_infected_node_removed_when_no_healthy_neighbors() {
        let mut network = controlled_network(
            vec![vec![1], vec![0]],
            &[Status::Dangerous, Status::Dangerous],
            100,
            0,
        );

        assert_eq!(network.get_active_infected_count(), 0);

        // Even if a stale entry exists, updating must remove it.
        network.active_infected.push(0);

        network.update_infected_status(0);

        assert!(network.active_infected.is_empty());

        assert_active_infected_invariant(&network);
    }

    #[test]
    fn test_infection_attempt_on_stalled_network() {
        let mut network = controlled_network(
            vec![vec![1], vec![0]],
            &[Status::Dangerous, Status::Dangerous],
            100,
            0,
        );

        assert!(network.is_stalled());

        assert!(matches!(
            network.attempt_infection(),
            Err(NetworkError::NodeInvalid {})
        ));
    }

    // ---------------------------------------------------------
    // 6. Infection outcomes and presentation
    // ---------------------------------------------------------

    #[test]
    fn test_failed_infection_without_detection() {
        let mut network = controlled_network(
            vec![vec![1], vec![0, 2], vec![1]],
            &[Status::Dangerous, Status::Healthy, Status::Healthy],
            50,
            50,
        );

        let result = network
            .compute_infection_attempt(0, 1, 99, Some(99))
            .unwrap();

        assert_eq!(result, (0, 1, 1));

        assert!(network.nodes[0].is_infected());
        assert!(!network.nodes[0].is_banned());

        assert!(network.nodes[1].is_vulnerable());

        assert_eq!(network.get_infected_count(), 1);
        assert_eq!(network.get_healthy_count(), 2);
        assert_eq!(network.get_banned_count(), 0);
        assert_eq!(network.get_active_infected_count(), 1);

        assert_active_infected_invariant(&network);
    }

    #[test]
    fn test_failed_infection_with_detection() {
        let mut network = controlled_network(
            vec![vec![1], vec![0]],
            &[Status::Dangerous, Status::Healthy],
            50,
            50,
        );

        let result = network
            .compute_infection_attempt(0, 1, 99, Some(0))
            .unwrap();

        assert_eq!(result, (0, 1, 2));

        assert!(network.nodes[0].is_banned());
        assert!(network.nodes[0].is_infected());

        assert!(network.nodes[1].is_vulnerable());

        assert_eq!(network.get_infected_count(), 1);
        assert_eq!(network.get_healthy_count(), 1);
        assert_eq!(network.get_banned_count(), 1);
        assert_eq!(network.get_active_infected_count(), 0);

        assert_active_infected_invariant(&network);
    }

    #[test]
    fn test_status_icon_mapping() {
        assert_eq!(Status::Dangerous.to_icon(), "\u{1F7E1}");

        assert_eq!(Status::Healthy.to_icon(), "\u{1F7E2}");

        assert_eq!(Status::Banned.to_icon(), "\u{26D4}");
    }

    #[test]
    fn test_network_error_display() {
        assert_eq!(
            NetworkError::InfectionDeadend {}.to_string(),
            "Cannot perform anymore actions, no more infections can occur!"
        );

        assert_eq!(
            NetworkError::NodeNotFound { node_index: 5 }.to_string(),
            "The node at index 5 does not exist."
        );

        assert_eq!(
            NetworkError::NodeInvalid {}.to_string(),
            "The node does not exist."
        );

        assert_eq!(
            NetworkError::InputBound {
                input: 101,
                min: 0,
                max: 100,
            }
            .to_string(),
            "Invalid input size x=101. Must be bound by 0 <= x <= 100."
        );

        assert_eq!(
            NetworkError::DuplicateInfection {}.to_string(),
            "Cannot infect node as it is already infected."
        );

        assert_eq!(
            NetworkError::DuplicateBan {}.to_string(),
            "Cannot ban the node that is it is already banned."
        );

        assert_eq!(
            NetworkError::InvalidBan {}.to_string(),
            "Cannot ban the node as it is not infected."
        );

        assert_eq!(
            NetworkError::InvalidAction {}.to_string(),
            "Unknown Invalid action has been performed"
        );
    }
}
