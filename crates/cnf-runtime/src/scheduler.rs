use rayon::prelude::*;
// Scheduler to manage deterministic execution across DAG layers

use crate::dag::{Dag, Layer};

/// Execution result placeholder
pub enum ExecutionResult {
    Success,
    Failure,
}

/// Scheduler yang dapat diekspansi untuk eksekusi paralel per layer.
pub struct Scheduler {
    pub dag: Dag,
}

impl Scheduler {
    pub fn new(dag: Dag) -> Self {
        Scheduler { dag }
    }

    /// Eksekusi node per layer secara paralel nyata (rayon)
    pub fn run_parallel_layers(&self) -> ExecutionResult {
        use std::collections::HashSet;
        for layer in [Layer::L1, Layer::L2, Layer::L3, Layer::L4, Layer::L5, Layer::L6, Layer::L7, Layer::L8].iter() {
            let nodes: Vec<_> = self.dag.nodes.iter().filter(|n| &n.layer == layer).collect();
            nodes.par_iter().for_each(|node| {
                // Placeholder: eksekusi node secara paralel
                println!("[PARALLEL] Eksekusi node #{} layer {:?}", node.id, node.layer);
            });
            // Pastikan semua node di layer ini selesai sebelum lanjut layer berikutnya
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
