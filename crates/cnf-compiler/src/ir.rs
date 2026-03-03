// Intermediate Representation for CENTRA-NF. Structure must be deterministic and auditable.

/// For v0.1 we model environment entries, data declarations and operations.
#[derive(Debug, PartialEq)]
pub enum IrInstruction {
    EnvEntry { key: String, value: String },
    DataDecl { name: String, data_type: crate::ast::DataType },
    Compress { input: String, output: String },
    VerifyIntegrity { target: String },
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
                let parts: Vec<&str> = stmt.split_whitespace().collect();
                match parts.as_slice() {
                    ["COMPRESS", input, "TO", output] => {
                        ir.instructions.push(IrInstruction::Compress {
                            input: input.to_string(),
                            output: output.to_string(),
                        });
                    }
                    ["VERIFY-INTEGRITY", target] => {
                        ir.instructions.push(IrInstruction::VerifyIntegrity {
                            target: target.to_string(),
                        });
                    }
                    _ => {}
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
