// Simple CLI driver for CENTRA-NF. Reads a .cnf file, parses, and executes via runtime.

use std::env;
use std::fs;
use std::path::Path;
use cnf_compiler::parser::parse_program;
use cnf_compiler::ir::IrProgram;
use cnf_runtime::{Executor, Instruction};

fn main() {
    let args: Vec<String> = env::args().collect();
    if args.len() < 2 {
        eprintln!("Usage: {} <source.cnf> [--dump-dag <file.dot>]", args[0]);
        std::process::exit(1);
    }
    let src = fs::read_to_string(&args[1]).expect("failed to read source file");
    let mut dump_dag_path = None;
    if args.len() > 3 && args[2] == "--dump-dag" {
        dump_dag_path = Some(args[3].clone());
    }
    match parse_program(&src) {
        Ok(ast) => {
            println!("Parse successful. Building IR...");
            let ir: IrProgram = ast.into();
            println!("Executing IR with {} instructions...", ir.instructions.len());
            
            // Convert compiler IR to runtime instructions
            let exec_instrs: Vec<Instruction> = ir.instructions.iter().map(|instr| {
                match instr {
                    cnf_compiler::ir::IrInstruction::EnvEntry { key, value } => {
                        Instruction::EnvEntry { key: key.clone(), value: value.clone() }
                    }
                    cnf_compiler::ir::IrInstruction::DataDecl { name, data_type } => {
                        let dtype_str = format!("{:?}", data_type);
                        Instruction::DataDecl { name: name.clone(), data_type: dtype_str }
                    }
                    cnf_compiler::ir::IrInstruction::Compress { input, output } => {
                        Instruction::Compress { input: input.clone(), output: output.clone() }
                    }
                    cnf_compiler::ir::IrInstruction::VerifyIntegrity { target } => {
                        Instruction::VerifyIntegrity { target: target.clone() }
                    }
                }
            }).collect();
            
            let mut executor = Executor::new();
            let status = executor.execute_program(&exec_instrs);
            println!("Execution result: {:?}", status);
            executor.dag.debug_print();
            if let Some(path) = dump_dag_path {
                let dot = executor.dag.to_dot();
                if let Err(e) = fs::write(Path::new(&path), dot) {
                    eprintln!("Failed to write DAG DOT file: {}", e);
                } else {
                    println!("DAG DOT file written to {}", path);
                }
            }
            match status {
                cnf_runtime::ExecutionStatus::Success => {
                    println!("✓ Program completed successfully");
                    std::process::exit(0);
                }
                _ => {
                    println!("✗ Program failed");
                    std::process::exit(3);
                }
            }
        }
        Err(e) => {
            eprintln!("Parse error: {:?}", e);
            std::process::exit(2);
        }
    }
}
