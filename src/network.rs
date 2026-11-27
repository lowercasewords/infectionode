//! By Artur Agalarian
//! Defines and implements the individual parts of the network.

/// Maximum possible number of nodes in the network.
const MAX_NETWORK_SIZE: usize = 1000;
/// Minimum possible number of nodes in the network.
const MIN_NETWORK_SIZE: usize = 1;

/// The smallest object on the network, the network essentially is defined by the nodes. Analagous to an `endpoint` in the network.
///
/// The core idea is that each individual Node does not have any meaningful functionallity on its own. A node does not know about the existance of other nodes. Even though in the real network, a node (endpoint) has at least the knowledge of the gateway and is able to send messages to it, these two aspects are absent in our simulation.
#[derive(Default, Clone)]
struct Node {
    infected: bool,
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
    adjacency: Vec<Vec<usize>>,
}

impl Node {
    /// Create a healthy node.
    fn new() -> Self {
        Self { infected: false }
    }
    /// Turns `this` instance of the node into infected node.
    fn become_infected(&mut self) -> Result<(), String> {
        if self.infected {
            Err(String::from("An infected node cannot get infected!"))
        } else {
            self.infected = true;
            Ok(())
        }
    }
    /// Checks if `this` node is infected.
    fn is_infected(&self) -> bool {
        self.infected
    }
}

impl Network {
    pub fn new(max_nodes: usize) -> Result<Self, String> {
        if MIN_NETWORK_SIZE < max_nodes || max_nodes > MAX_NETWORK_SIZE {
            Err(format!(
                "Cannot create a node of size {max_nodes}. Must be at least {MIN_NETWORK_SIZE} and at most {MAX_NETWORK_SIZE}."
            ))
        } else {
            Ok(Self {
                nodes: vec![Node::default(); max_nodes],
                adjacency: vec![vec![0; 2]; max_nodes],
            })
        }
    }

    /// Generates connections between network nodes.
    fn generate_connections(&mut self) {
        todo!()
    }

    /// Introduces the initial infection into the network.
    ///
    /// Returns the number of infected nodes.
    pub fn introduce_infection(&mut self) -> usize {
        todo!()
    }

    /// Attempts to infect a neighboring node.
    ///
    /// Returns true if the infection was successful.
    pub fn attempt_infection(
        &mut self,
        source: usize,
        target: usize,
        infection_succeeds: bool,
    ) -> Result<bool, String> {
        todo!()
    }

    /// Returns the number of infected nodes.
    pub fn infected_count(&self) -> usize {
        self.node_count() - self.healthy_count()
    }

    /// Returns the number of healthy nodes.
    pub fn healthy_count(&self) -> usize {
        let mut count: usize = 0;
        for node in &self.nodes {
            if !node.is_infected() {
                count += 1;
            }
        }
        count
    }

    /// Returns the total number of nodes.
    pub fn node_count(&self) -> usize {
        self.nodes.len()
    }

    /// Returns whether all nodes are infected.
    pub fn all_infected(&self) -> bool {
        self.healthy_count() == 0
    }
}
