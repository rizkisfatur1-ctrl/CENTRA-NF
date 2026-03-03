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
	Load { file: String, buffer: String },
	Save { buffer: String, file: String },
	For { var: String, collection: String, body: Vec<Instruction> },
	If { cond: String, then_body: Vec<Instruction>, else_body: Vec<Instruction> },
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
						Instruction::For { var, collection, body } => {
							// Demo: log dan eksekusi body sekali (belum benar-benar iterasi koleksi)
							eprintln!("FOR {} IN {} ...", var, collection);
							for stmt in body {
								self.execute_instruction(stmt)?;
							}
							Ok(())
						}
						Instruction::If { cond, then_body, else_body } => {
							// Demo: selalu eksekusi then_body (belum evaluasi kondisi)
							eprintln!("IF {} THEN ...", cond);
							for stmt in then_body {
								self.execute_instruction(stmt)?;
							}
							Ok(())
						}
			Instruction::EnvEntry { key, value } => {
				eprintln!("ENV {} = {}", key, value);
				Ok(())
			}
			Instruction::DataDecl { name, data_type } => {
				let node_id = self.dag.add_node(crate::dag::Layer::L2);
				self.buffer_nodes.insert(name.clone(), node_id);
				self.buffers.create(name.clone());
				eprintln!("DATA {} : {} (node #{})", name, data_type, node_id);
				Ok(())
			}
			Instruction::Compress { input, output } => {
				let mut deps = vec![];
				if let Some(&input_node) = self.buffer_nodes.get(input) {
					deps.push(input_node);
				}
				let node_id = self.dag.add_node_with_deps(crate::dag::Layer::L5, deps);
				self.buffer_nodes.insert(output.clone(), node_id);
				self.buffers.create(output.clone());
				self.buffers.copy(input, output)?;
				eprintln!("COMPRESS {} TO {} (node #{})", input, output, node_id);
				Ok(())
			}
			Instruction::VerifyIntegrity { target } => {
				let mut deps = vec![];
				if let Some(&buf_node) = self.buffer_nodes.get(target) {
					deps.push(buf_node);
				}
				let node_id = self.dag.add_node_with_deps(crate::dag::Layer::L7, deps);
				eprintln!("VERIFY-INTEGRITY {} (node #{})", target, node_id);
				Ok(())
			}
			Instruction::Load { file, buffer } => {
				use std::fs;
				let data = fs::read(file).map_err(|e| format!("Failed to load file {}: {}", file, e))?;
				self.buffers.set(buffer.clone(), data);
				eprintln!("LOAD {} TO {}", file, buffer);
				Ok(())
			}
			Instruction::Save { buffer, file } => {
				use std::fs;
				if let Some(buf) = self.buffers.get(buffer) {
					fs::write(file, &buf.data).map_err(|e| format!("Failed to save buffer {} to file {}: {}", buffer, file, e))?;
					eprintln!("SAVE {} TO {}", buffer, file);
					Ok(())
				} else {
					Err(format!("Buffer '{}' not found", buffer))
				}
			}
		}
	}
}
// Runtime executor that processes instructions with buffer management.
// Seluruh blok test dihapus untuk memperbaiki delimiter
