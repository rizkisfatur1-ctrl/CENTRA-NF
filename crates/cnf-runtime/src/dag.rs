impl Dag {
    /// Export DAG structure to Graphviz DOT format as a String
    pub fn to_dot(&self) -> String {
        let mut dot = String::from("digraph DAG {\n");
        for node in &self.nodes {
            dot.push_str(&format!("  {} [label=\"#{}: {:?}\"]\n", node.id, node.id, node.layer));
            for &dep in &node.dependencies {
                dot.push_str(&format!("  {} -> {}\n", dep, node.id));
            }
        }
        dot.push_str("}\n");
        dot
    }
}
impl Dag {
    /// Print DAG nodes and their dependencies for debugging
    pub fn debug_print(&self) {
        println!("DAG Structure:");
        for node in &self.nodes {
            println!("  Node #{} | Layer: {:?} | Depends on: {:?}", node.id, node.layer, node.dependencies);
        }
    }
}
// 8-layer DAG architecture (L1–L8) definitions and utilities

/// Each DAG node belongs to one of eight layers. Layers correspond to
/// logical phases of execution; implementation details are runtime-specific.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Layer {
    L1,
    L2,
    L3,
    L4,
    L5,
    L6,
    L7,
    L8,
}

/// A simple DAG node placeholder holding layer and identifier.
pub struct Node {
    pub id: usize,
    pub layer: Layer,
    pub dependencies: Vec<usize>, // node ids this node depends on
    // more fields (payload) can be added later
}

/// Graph structure managing nodes with dependencies.
pub struct Dag {
    pub nodes: Vec<Node>,
    // adjacency list, etc. would go here
}

impl Dag {
    pub fn new() -> Self {
        Dag { nodes: Vec::new() }
    }

    pub fn add_node(&mut self, layer: Layer) -> usize {
        self.add_node_with_deps(layer, vec![])
    }

    /// Add a node with explicit dependencies (by node id)
    pub fn add_node_with_deps(&mut self, layer: Layer, dependencies: Vec<usize>) -> usize {
        let id = self.nodes.len();
        self.nodes.push(Node { id, layer, dependencies });
        id
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn create_dag_layers_and_deps() {
        let mut dag = Dag::new();
        let a = dag.add_node(Layer::L1);
        let b = dag.add_node_with_deps(Layer::L8, vec![a]);
        let c = dag.add_node_with_deps(Layer::L5, vec![a, b]);
        assert_eq!(dag.nodes[a].layer, Layer::L1);
        assert_eq!(dag.nodes[b].layer, Layer::L8);
        assert_eq!(dag.nodes[b].dependencies, vec![a]);
        assert_eq!(dag.nodes[c].dependencies, vec![a, b]);
    }
}
