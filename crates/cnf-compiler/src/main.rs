// Simple CLI driver for CENTRA-NF. Reads a .cnf file, parses, and executes via runtime.

use std::env;
use std::fs;
use cnf_compiler::parser::parse_program;
use cnf_compiler::ir::IrProgram;

fn main() {
    let args: Vec<String> = env::args().collect();
    if args.len() != 2 {
        eprintln!("Usage: {} <source.cnf>", args[0]);
        std::process::exit(1);
    }
    let src = fs::read_to_string(&args[1]).expect("failed to read source file");
    match parse_program(&src) {
        Ok(ast) => {
            println!("AST: {:#?}", ast);
            let ir: IrProgram = ast.into();
            println!("IR: {:#?}", ir);
            execute_ir(&ir);
        }
        Err(e) => {
            eprintln!("Parse error: {:?}", e);
            std::process::exit(2);
        }
    }
}

fn execute_ir(ir: &IrProgram) {
    println!("Executing IR...");
    for instr in &ir.instructions {
        match instr {
            cnf_compiler::ir::IrInstruction::EnvEntry { key, value } => {
                println!("ENV {} = {}", key, value);
            }
            cnf_compiler::ir::IrInstruction::DataDecl { name, data_type } => {
                println!("DATA {} : {:?}", name, data_type);
            }
            cnf_compiler::ir::IrInstruction::Compress { input, output } => {
                println!("COMPRESS {} -> {}", input, output);
                // nothing to actually compress; just call runtime.compress with dummy
                let _ = cnf_runtime::compress(b"");
            }
            cnf_compiler::ir::IrInstruction::VerifyIntegrity { target } => {
                println!("VERIFY {}", target);
                let _hash = cnf_runtime::verify_integrity(b"");
            }
        }
    }
}
