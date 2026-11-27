//! By Artur Agalarian
//! Defines and implements the individual parts of the network.

/// Maximum possible number of nodes in the network
const MAX_NETWORK_SIZE: usize = 1000;
/// Minimum possible number of nodes in the network
const MIN_NETWORK_SIZE: usize = 1;

/// The smallest object on the network, the network essentially is defined by the nodes.
struct Node {
    infected: bool,
}

/// The simulated network which has two primary purposes.
///
/// 1) Acts as a collection of the varied number of nodes
/// 2) Provides the node communication mechanisms to the Network Engine
pub struct Network {
    nodes: Vec<Node>,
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
    pub fn new(max_nodes: usize) -> Self {
        Self {
            nodes: Vec::with_capacity(max_nodes),
        }
    }

    pub fn attempt_infection(source: &Node, target: &Node) -> Result<(), String> {
        todo!()
    }
}
