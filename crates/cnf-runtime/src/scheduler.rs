// Scheduler to manage deterministic execution across DAG layers

use crate::dag::{Dag, Layer};

/// Execution result placeholder
pub enum ExecutionResult {
    Success,
    Failure,
}

/// Simple scheduler that walks through DAG layers in order.
pub struct Scheduler {
    dag: Dag,
}

impl Scheduler {
    pub fn new(dag: Dag) -> Self {
        Scheduler { dag }
    }

    pub fn run(&self) -> ExecutionResult {
        // deterministic: process nodes by increasing layer
        for layer in [Layer::L1, Layer::L2, Layer::L3, Layer::L4, Layer::L5, Layer::L6, Layer::L7, Layer::L8].iter() {
            for node in &self.dag.nodes {
                if &node.layer == layer {
                    // placeholder for real execution
                }
            }
        }
        ExecutionResult::Success
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::dag::Layer;

    #[test]
    fn scheduler_runs_empty_dag() {
        let dag = Dag::new();
        let sched = Scheduler::new(dag);
        assert!(matches!(sched.run(), ExecutionResult::Success));
    }
}
