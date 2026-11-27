//! By Artur Agalarian
//! Defines and implements the individual parts of the network.

/// Maximum possible number of nodes in the network.
const MAX_NETWORK_SIZE: usize = 1000;
/// Minimum possible number of nodes in the network.
const MIN_NETWORK_SIZE: usize = 1;

/// The smallest object on the network, the network essentially is defined by the nodes. Analagous to an `endpoint` in the network.
///
/// The core idea is that each individual Node does not have any meaningful functionallity on its own. A node does not know about the existance of other nodes. Even though in the real network, a node (endpoint) has at least the knowledge of the gateway and is able to send messages to it, these two aspects are absent in our simulation. 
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
    pub fn new(max_nodes: usize) -> Self {
        Self {
            nodes: Vec::with_capacity(max_nodes),
        }
    }

    pub fn attempt_infection(source: &Node, target: &Node) -> Result<(), String> {
        todo!()
    }
}
