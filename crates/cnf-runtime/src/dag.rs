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
    // more fields (dependencies, payload) can be added later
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
        let id = self.nodes.len();
        self.nodes.push(Node { id, layer });
        id
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn create_dag_layers() {
        let mut dag = Dag::new();
        let a = dag.add_node(Layer::L1);
        let b = dag.add_node(Layer::L8);
        assert_eq!(dag.nodes[a].layer, Layer::L1);
        assert_eq!(dag.nodes[b].layer, Layer::L8);
    }
}
