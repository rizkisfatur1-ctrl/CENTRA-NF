// Intermediate Representation for CENTRA-NF. Structure must be deterministic and auditable.

/// For v0.1 we model environment entries, data declarations and operations.
#[derive(Debug, PartialEq)]
pub enum IrInstruction {
    EnvEntry { key: String, value: String },
    DataDecl { name: String, data_type: crate::ast::DataType },
    Compress { input: String, output: String },
    VerifyIntegrity { target: String },
    Load { file: String, buffer: String },
    Save { buffer: String, file: String },
    For { var: String, collection: String, body: Vec<IrInstruction> },
    If { cond: String, then_body: Vec<IrInstruction>, else_body: Vec<IrInstruction> },
}

/// A linear IR program sequence.
#[derive(Debug)]
pub struct IrProgram {
    pub instructions: Vec<IrInstruction>,
}

impl IrProgram {
    pub fn new() -> Self {
        IrProgram { instructions: Vec::new() }
    }
}

use crate::ast::Statement;

impl From<crate::ast::Program> for IrProgram {
    fn from(program: crate::ast::Program) -> IrProgram {
        let mut ir = IrProgram::new();

        if let Some(env) = program.environment {
            for entry in env.entries {
                ir.instructions.push(IrInstruction::EnvEntry { key: entry.key, value: entry.value });
            }
        }
        if let Some(data) = program.data {
            for entry in data.entries {
                ir.instructions.push(IrInstruction::DataDecl { name: entry.name, data_type: entry.data_type });
            }
        }
        if let Some(proc) = program.procedure {
            for stmt in proc.statements {
                match stmt {
                    Statement::Compress { input, output } => {
                        ir.instructions.push(IrInstruction::Compress {
                            input: input.clone(),
                            output: output.clone(),
                        });
                    }
                    Statement::VerifyIntegrity { target } => {
                        ir.instructions.push(IrInstruction::VerifyIntegrity {
                            target: target.clone(),
                        });
                    }
                    Statement::Load { file, buffer } => {
                        ir.instructions.push(IrInstruction::Load {
                            file: file.clone(),
                            buffer: buffer.clone(),
                        });
                    }
                    Statement::Save { buffer, file } => {
                        ir.instructions.push(IrInstruction::Save {
                            buffer: buffer.clone(),
                            file: file.clone(),
                        });
                    }
                    Statement::For { var, collection, body } => {
                        let body_ir: Vec<IrInstruction> = body.iter().map(|s| statement_to_ir(s)).collect();
                        ir.instructions.push(IrInstruction::For {
                            var: var.clone(),
                            collection: collection.clone(),
                            body: body_ir,
                        });
                    }
                    Statement::If { cond, then_body, else_body } => {
                        let then_ir: Vec<IrInstruction> = then_body.iter().map(|s| statement_to_ir(s)).collect();
                        let else_ir: Vec<IrInstruction> = else_body.iter().map(|s| statement_to_ir(s)).collect();
                        ir.instructions.push(IrInstruction::If {
                            cond: cond.clone(),
                            then_body: then_ir,
                            else_body: else_ir,
                        });
                    }
                }
            fn statement_to_ir(stmt: &crate::ast::Statement) -> IrInstruction {
                match stmt {
                    crate::ast::Statement::Compress { input, output } => IrInstruction::Compress { input: input.clone(), output: output.clone() },
                    crate::ast::Statement::VerifyIntegrity { target } => IrInstruction::VerifyIntegrity { target: target.clone() },
                    crate::ast::Statement::Load { file, buffer } => IrInstruction::Load { file: file.clone(), buffer: buffer.clone() },
                    crate::ast::Statement::Save { buffer, file } => IrInstruction::Save { buffer: buffer.clone(), file: file.clone() },
                    crate::ast::Statement::For { var, collection, body } => IrInstruction::For {
                        var: var.clone(),
                        collection: collection.clone(),
                        body: body.iter().map(|s| statement_to_ir(s)).collect(),
                    },
                    crate::ast::Statement::If { cond, then_body, else_body } => IrInstruction::If {
                        cond: cond.clone(),
                        then_body: then_body.iter().map(|s| statement_to_ir(s)).collect(),
                        else_body: else_body.iter().map(|s| statement_to_ir(s)).collect(),
                    },
                }
            }
            }
        }
        ir
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ast::{Program, Procedure, Environment, Data};

    #[test]
    fn convert_empty() {
        let prog = Program { identification: None, environment: None, data: None, procedure: None };
        let ir: IrProgram = prog.into();
        assert!(ir.instructions.is_empty());
    }

    #[test]
    fn convert_compress_and_verify() {
        let proc = Procedure { statements: vec!["COMPRESS A TO B".to_string(), "VERIFY-INTEGRITY B".to_string()] };
        let prog = Program { identification: None, environment: None, data: None, procedure: Some(proc) };
        let ir: IrProgram = prog.into();
        assert_eq!(ir.instructions.len(), 2);
        assert!(matches!(ir.instructions[0], IrInstruction::Compress { .. }));
        assert!(matches!(ir.instructions[1], IrInstruction::VerifyIntegrity { .. }));
    }

    #[test]
    fn ir_from_mixed_program() {
        let proc = Procedure { statements: vec!["COMPRESS SRC TO DST".to_string(), "VERIFY-INTEGRITY DST".to_string()] };
        let prog = Program { identification: None, environment: None, data: None, procedure: Some(proc) };
        let ir: IrProgram = prog.into();
        assert_eq!(ir.instructions[0], IrInstruction::Compress { input: "SRC".to_string(), output: "DST".to_string() });
    }

    #[test]
    fn ir_env_and_data() {
        use crate::ast::{EnvironmentEntry, DataEntry, DataType};
        let prog = Program {
            identification: None,
            environment: Some(Environment { entries: vec![EnvironmentEntry { key: "OS".to_string(), value: "Linux".to_string() }] }),
            data: Some(Data { entries: vec![DataEntry { name: "SRC".to_string(), data_type: DataType::VideoMp4 }] }),
            procedure: None,
        };
        let ir: IrProgram = prog.into();
        assert_eq!(ir.instructions.len(), 2);
        assert_eq!(ir.instructions[0], IrInstruction::EnvEntry { key: "OS".to_string(), value: "Linux".to_string() });
        assert_eq!(ir.instructions[1], IrInstruction::DataDecl { name: "SRC".to_string(), data_type: DataType::VideoMp4 });
    }
}
