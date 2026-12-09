
# Project Description

## Your name and the project name.

The project `infectionode` was created by Artur Agalarian.

## A description of what the project does and how it works (a paragraph or two).

This Rust-based project “infectionode” simulates the spread of malware (infection) in the simple isolated network. This project follows the project theme: Emerging Behavior, as the simulated network is composed of simple interconnected nodes; malware infection and defense mechanisms are in-between nodes but affect the entire network in unpredictable ways. The project has a single defense mechanism, as upon failing to infect the healthy node, the infected node making an attempt has a chance to be banned from the newtwork. The parameters of the network, infection, and defense are configured by the user in order to analyze the malware behavior across different scenarios. Such parameters include the size of the network, number of starting infected nodes, infection effectiviness, detection chance, etc.

The `network.rs` contains the core Network and Node behavior, where `Network` instance is a self-sufficient Network not meant to be directly interating with the end user. And `main.rs` file handles the interaction between the user and Network through the actual simulation represented as a struct `NetworkEngine`, capturing all input, creating, and configuring the network, and stepping through the simulation.


External crates used in this project include:
- `rand` (via `cargo add rand`)

A more specific information is provided in the program itself via the 4th option ` 4: Print Network Legend`, the following is the exact guide provided in said option for convenience:

```txt
	-> --> Printing Legend...
========================================

+--------------------------------------------------+
|              NETWORK LEGEND                     |
+--------------------------------------------------+

NODE STATUS
----------------------------------------------------
  🟢  Healthy   - Not infected; vulnerable to infection.
  🟡  Dangerous - Infected; can spread the infection.
  ⛔  Banned    - Infected; prevented from spreading.

INFECTION RULES
----------------------------------------------------
  1. Dangerous nodes can attempt to infect healthy neighbors.
  2. Successful infection turns a healthy node into Dangerous.
  3. Failed infection attempts may result in detection.
  4. Detected nodes are banned and cannot spread infection.
  5. Banned nodes remain infected.
  6. A node without healthy neighbors cannot spread infection.

NETWORK REPRESENTATION
----------------------------------------------------
  Each row represents one node.
  Numbers represent node indices.
  Arrows represent connections between nodes.
  Connections are undirected.
  Active infected nodes have at least one healthy neighbor.
+--------------------------------------------------+
```

# Detailed instructions for building and running the project.

Note that all of the following commands must be ran inside the project directory. All configuration is done inside the running process via standard input capturing the positive number characters (usize).

To build and immediately run the project, all you have to do is to run the following command:
```bash
cargo run
```
To build the project without running it, run the following command:
```bash
cargo build
```
To run the unit test on the core network functionality contained in `network.rs` file, run the following command.
```bash
cargo test
```

## How you tested the project.

The project was tested via two different behaviors: manual and unit testing. The manual testing was done by just running the project with different configurations. The unit testing was done inside `network.rs` via 21 unit tests to specifically test the Node and Network structs functionality located inside that same file. The `NetworkEngine` was not tested for two reasons: manual testing covers the essential functionality and since `NetworkEngine` supplies values and calls properly tested `Network` implies that `NetworkEngine` works properly.

## An example illustrating the operation of your code.

The two core examples of the running and configured simulations are provided in two example log files provided in the root directory of the project. Below are short explanations for each, all configurations are captured inside the log files themselves. For a quick reference, the network sizes were the same in both examples (50 nodes), but the failing example had a high detection chance and a low infection chance, while the successful example had an exactly oppositve detection and infection chances.

* `example\_infection\_succeded.log`: this is the example of a simulation run where the infection was able to successfully spread and infect every single node.
* `example\_infection\_failed.log`: this is the example of a simulation run where the infection has failed to spread and infect every single node, as the infected nodes were failing too many times and eventually were banned.

## What worked, what didn’t, and what lessons you learned.

In general, I am very pleased with the current implementation of the project, such as all the core features of this project alongside with one completed Nice to Have feature. The current implementation oo the network seems sufficient for the basic functionality of the simulation, essentially being the `cycle` graph and additionally randomly connected nodes according to configuration. The network statistic implemented as an output to the console are particularly good looking, and I am pretty satisfied with the feedback the user receives. Options to skip all steps of the simulation to get to the final result, and the ability to configure the number of steps taken during the simulation process are also great accessible ways for the user to interact with the program. 

Although, I understand that the current implementation of the simulation does not suit exactly well to retrieve the viable statistics by running it many times across different configurations. This is because the final output of the program is not formatted well enough to be fed into the appropriate database or graph function, such as being in the `json` format. Right now, it is only viable for the end user to run manually and see the results in the formatted table.

Note that the following working instance of the project implements all the Core Features referenced in the project `proposal.pdf`, alongside with the 1 out of the 3 Nice to Have features, that beingthe defense mechanism of banning the infection nodes. The two Nice to Have features I did not implement include the browser display of all the nodes via a third-party javascript library and an option to select a more complex networking structure referenced in the proposal. 

Simply put, I did not have enough time to complete the last optinal Nice to Have features. The more specific reason on why I did not include the browser javascript feature is because it does not use Rust programming language, and therefore retrospectively does not exactly fit to be a priority of any sort. The idea behind even including this feature was the in-class presentation of the possible direction for the final project displayed through the browser window, it gave me an idea of using something other than a regular text-based terminal visual output, but alas it would've taken too much time. The second functionality with a complex networking with local networks interconnected via `gateway` nodes together to form a more realistic simulation is therefore the most complex Nice to Have feature to be implemented through rust; and thus could not have been implemented due to time constraints. 

## How satisfied you are with the result and what you would like to improve in the future.

I am very satified with the end result, as all Core Requierements have been fulfilled, alongside with one of the Nice to Have (optional) features planned for the project. Although, I understand that the current implementation of the simulation does not suit exactly well to retrieve the viable statistics by running it many times across different configurations. This is because the final output of the program is not formatted well enough to be fed into the appropriate database or graph function, such as being in the `json` format. Right now, it is only viable for the end user to run manually and see the results in the formatted table. This is something that definitely should be implemented in the future to allow creation of graph to show the spread of infection across multiple runs, and how different configuration of the network impact the malware spread.

## Your own contribution and acknowledgements of sources, tutorials, and AI assistance, as applicable.

The project was made by the author of the project, Artur Agalarian. The only viable additional contributions were made by the AI agent to create a few functional pieces as referenced below. All interactions made with an AI which led to the creation of the code were instructed by the author of the project, Artur Agalarian.

* AI was used to create clear formatting for the `NetworkEngine::print_status` function in order to clearly demonstrate to the user the network information
* AI was used to create `Network::print_adjacency_list` and `Network::print_legend` functions for the same exact reasons. Note that the code for these two functions was directly based on the original code created solely by the author of the program, Artur Agalarian. AI was used to improve and enhance the visuals, to include embedded statistics, and provide a simple tutorial to the end user
* All unit tests provided in the `network.rs` were using AI, as I have received confirmation from the proffessor that this usage of AI is explicitely allowed

## License information, if any, including pointers to the license files.

The licence used for the following publicly available project is `MIT License`. The specific information is provided in the root directory of the project called `LICENSE`.
