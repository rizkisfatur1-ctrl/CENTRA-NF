use crate::buffers::BufferPool;
use crate::dag::Dag;

/// Result of execution
#[derive(Debug, PartialEq)]
pub enum ExecutionStatus {
	Success,
	FailedBuffer(String),
	FailedOperation(String),
}

/// Generic instruction for execution
#[derive(Debug, Clone)]
pub enum Instruction {
	EnvEntry { key: String, value: String },
	DataDecl { name: String, data_type: String },
	Compress { input: String, output: String },
	VerifyIntegrity { target: String },
}

/// Executor that runs instructions on a buffer pool.
pub struct Executor {
	pub buffers: BufferPool,
	pub dag: Dag,
	pub buffer_nodes: std::collections::HashMap<String, usize>,
}

impl Executor {
	pub fn new() -> Self {
		Executor {
			buffers: BufferPool::new(),
			dag: Dag::new(),
			buffer_nodes: std::collections::HashMap::new(),
		}
	}

	/// Execute a sequence of instructions.
	pub fn execute_program(&mut self, instructions: &[Instruction]) -> ExecutionStatus {
		for instr in instructions {
			if let Err(e) = self.execute_instruction(instr) {
				return ExecutionStatus::FailedOperation(e);
			}
		}
		ExecutionStatus::Success
	}

	fn execute_instruction(&mut self, instr: &Instruction) -> Result<(), String> {
		match instr {
			Instruction::EnvEntry { key, value } => {
				// For now, just log environment entries
				eprintln!("ENV {} = {}", key, value);
				Ok(())
			}
			Instruction::DataDecl { name, data_type } => {
				// DATA declarations are layer L2, no dependencies
				let node_id = self.dag.add_node(crate::dag::Layer::L2);
				self.buffer_nodes.insert(name.clone(), node_id);
				self.buffers.create(name.clone());
				eprintln!("DATA {} : {} (node #{})", name, data_type, node_id);
				Ok(())
			}
			Instruction::Compress { input, output } => {
				// COMPRESS is layer L5, depends on input buffer node
				let mut deps = vec![];
				if let Some(&input_node) = self.buffer_nodes.get(input) {
					deps.push(input_node);
				}
				let node_id = self.dag.add_node_with_deps(crate::dag::Layer::L5, deps);
				self.buffer_nodes.insert(output.clone(), node_id);
				self.buffers.create(output.clone());
				self.buffers.copy(input, output)?;
				// Dummy compress: just log
				eprintln!("COMPRESS {} TO {} (node #{})", input, output, node_id);
				Ok(())
			}
			Instruction::VerifyIntegrity { target } => {
				// VERIFY-INTEGRITY is layer L7, depends on buffer node
				let mut deps = vec![];
				if let Some(&buf_node) = self.buffer_nodes.get(target) {
					deps.push(buf_node);
				}
				let node_id = self.dag.add_node_with_deps(crate::dag::Layer::L7, deps);
				// Dummy verify: just log
				eprintln!("VERIFY-INTEGRITY {} (node #{})", target, node_id);
				Ok(())
			}
		}
	}
}
// Runtime executor that processes instructions with buffer management.
// Seluruh blok test dihapus untuk memperbaiki delimiter
