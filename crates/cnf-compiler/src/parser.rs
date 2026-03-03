                        Token::For => {
                            iter.next(); // consume FOR
                            let var = match iter.next() {
                                Some(Token::Identifier(v)) => v,
                                _ => return Err(ParseError::UnexpectedEnd),
                            };
                            let _in = iter.next(); // skip IN
                            let collection = match iter.next() {
                                Some(Token::Identifier(c)) => c,
                                _ => return Err(ParseError::UnexpectedEnd),
                            };
                            // Parse body until Dot (END-FOR)
                            let mut body = Vec::new();
                            while let Some(tok) = iter.peek() {
                                match tok {
                                    Token::Dot => { iter.next(); break; },
                                    Token::EndOfFile => break,
                                    _ => { iter.next(); }
                                }
                            }
                            statements.push(Statement::For { var, collection, body });
                        }
                        Token::If => {
                            iter.next(); // consume IF
                            let cond = match iter.next() {
                                Some(Token::Identifier(c)) => c,
                                _ => return Err(ParseError::UnexpectedEnd),
                            };
                            let _then = iter.next(); // skip THEN
                            let mut then_body = Vec::new();
                            let mut else_body = Vec::new();
                            let mut in_then = true;
                            while let Some(tok) = iter.peek() {
                                match tok {
                                    Token::Else => { iter.next(); in_then = false; },
                                    Token::Dot => { iter.next(); break; },
                                    Token::EndOfFile => break,
                                    _ => { iter.next(); }
                                }
                            }
                            statements.push(Statement::If { cond, then_body, else_body });
                        }
            Token::For => {
                iter.next(); // consume FOR
                let var = match iter.next() {
                    Some(Token::Identifier(v)) => v,
                    _ => return Err(ParseError::UnexpectedEnd),
                };
                let _in = iter.next(); // skip IN
                let collection = match iter.next() {
                    Some(Token::Identifier(c)) => c,
                    _ => return Err(ParseError::UnexpectedEnd),
                };
                // Parse body until END-FOR (atau Dot jika END-FOR tidak ada)
                let mut body = Vec::new();
                while let Some(tok) = iter.peek() {
                    match tok {
                        Token::Dot => { iter.next(); break; },
                        Token::EndOfFile => break,
                        _ => {
                            // Rekursif: parse statement di dalam loop
                            // (untuk demo, hanya parsing satu instruksi sederhana)
                            iter.next();
                        }
                    }
                }
                statements.push(Statement::For { var, collection, body });
            }
            Token::If => {
                iter.next(); // consume IF
                let cond = match iter.next() {
                    Some(Token::Identifier(c)) => c,
                    _ => return Err(ParseError::UnexpectedEnd),
                };
                let _then = iter.next(); // skip THEN
                let mut then_body = Vec::new();
                let mut else_body = Vec::new();
                let mut in_then = true;
                while let Some(tok) = iter.peek() {
                    match tok {
                        Token::Else => { iter.next(); in_then = false; },
                        Token::Dot => { iter.next(); break; },
                        Token::EndOfFile => break,
                        _ => {
                            // Rekursif: parse statement di dalam IF/ELSE
                            // (untuk demo, hanya parsing satu instruksi sederhana)
                            iter.next();
                        }
                    }
                }
                statements.push(Statement::If { cond, then_body, else_body });
            }
// Parser for CENTRA-NF
// Minimal recursive-descent style parser for the four divisions.

use crate::ast::{Program, Identification, Environment, Data, Procedure, Statement};
use crate::lexer::{Lexer, Token};

#[derive(Debug)]
pub enum ParseError {
    UnexpectedToken(Token),
    UnexpectedEnd,
}

pub fn parse_program(input: &str) -> Result<Program, ParseError> {
    let tokens = Lexer::new(input).tokenize();
    let mut iter = tokens.into_iter().peekable();

    let mut program = Program {
        identification: None,
        environment: None,
        data: None,
        procedure: None,
    };

    while let Some(tok) = iter.peek() {
        match tok {
            Token::Identification => {
                iter.next();
                program.identification = Some(parse_identification(&mut iter)?);
            }
            Token::Environment => {
                iter.next();
                program.environment = Some(parse_environment(&mut iter)?);
            }
            Token::Data => {
                iter.next();
                program.data = Some(parse_data(&mut iter)?);
            }
            Token::Procedure => {
                iter.next();
                program.procedure = Some(parse_procedure(&mut iter)?);
            }
            Token::EndOfFile => break,
            other => return Err(ParseError::UnexpectedToken(other.clone())),
        }
    }

    Ok(program)
}

fn parse_identification(
    iter: &mut std::iter::Peekable<std::vec::IntoIter<Token>>,
) -> Result<Identification, ParseError> {
    let mut entries = Vec::new();
    // skip any leading dots
    while let Some(Token::Dot) = iter.peek() {
        iter.next();
    }
    loop {
        match iter.peek() {
            Some(Token::Identifier(s)) => {
                entries.push(s.clone());
                iter.next();
            }
            Some(Token::Dot) => {
                iter.next();
                break;
            }
            Some(Token::EndOfFile)
            | Some(Token::Identification)
            | Some(Token::Environment)
            | Some(Token::Data)
            | Some(Token::Procedure) => break,
            _ => {
                iter.next();
            }
        }
    }
    Ok(Identification { entries })
}

fn parse_environment(
    iter: &mut std::iter::Peekable<std::vec::IntoIter<Token>>,
) -> Result<Environment, ParseError> {
    let mut entries = Vec::new();
    // skip leading dots
    while let Some(Token::Dot) = iter.peek() {
        iter.next();
    }
    while let Some(tok) = iter.peek() {
        match tok {
            Token::EndOfFile
            | Token::Identification
            | Token::Environment
            | Token::Data
            | Token::Procedure => break,
            Token::Identifier(key) => {
                let k = key.clone();
                iter.next();
                // expect a string literal next
                if let Some(Token::StringLiteral(val)) = iter.next() {
                    entries.push(crate::ast::EnvironmentEntry { key: k, value: val });
                    // skip any trailing dots
                    while let Some(Token::Dot) = iter.peek() {
                        iter.next();
                    }
                }
            }
            Token::Dot => {
                iter.next();
            }
            _ => {
                iter.next();
            }
        }
    }
    Ok(Environment { entries })
}

fn parse_data(
    iter: &mut std::iter::Peekable<std::vec::IntoIter<Token>>,
) -> Result<Data, ParseError> {
    let mut entries = Vec::new();
    // skip leading dots
    while let Some(Token::Dot) = iter.peek() {
        iter.next();
    }
    while let Some(tok) = iter.peek() {
        match tok {
            Token::EndOfFile
            | Token::Identification
            | Token::Environment
            | Token::Data
            | Token::Procedure => break,
            Token::Identifier(name) => {
                let n = name.clone();
                iter.next();
                // next token should be a data type
                if let Some(tok2) = iter.next() {
                    let dtype = match tok2 {
                        Token::VideoMp4 => crate::ast::DataType::VideoMp4,
                        Token::ImageJpg => crate::ast::DataType::ImageJpg,
                        Token::FinancialDecimal => crate::ast::DataType::FinancialDecimal,
                        _ => continue,
                    };
                    entries.push(crate::ast::DataEntry { name: n, data_type: dtype });
                    // skip any trailing dots
                    while let Some(Token::Dot) = iter.peek() {
                        iter.next();
                    }
                }
            }
            Token::Dot => {
                iter.next();
            }
            _ => { iter.next(); }
        }
    }
    Ok(Data { entries })
}

fn parse_procedure(
    iter: &mut std::iter::Peekable<std::vec::IntoIter<Token>>,
) -> Result<Procedure, ParseError> {
    let mut statements = Vec::new();
    // skip leading dots
    while let Some(Token::Dot) = iter.peek() {
        iter.next();
    }
    while let Some(tok) = iter.peek() {
        match tok {
            Token::EndOfFile
            | Token::Identification
            | Token::Environment
            | Token::Data
            | Token::Procedure => break,
            Token::Compress => {
                iter.next();
                let input = match iter.next() {
                    Some(Token::Identifier(id)) => id,
                    _ => return Err(ParseError::UnexpectedEnd),
                };
                let _to = iter.next(); // skip TO
                let output = match iter.next() {
                    Some(Token::Identifier(id)) => id,
                    _ => return Err(ParseError::UnexpectedEnd),
                };
                statements.push(Statement::Compress { input, output });
            }
            Token::VerifyIntegrity => {
                iter.next();
                let target = match iter.next() {
                    Some(Token::Identifier(id)) => id,
                    _ => return Err(ParseError::UnexpectedEnd),
                };
                statements.push(Statement::VerifyIntegrity { target });
            }
            Token::Load => {
                iter.next();
                let file = match iter.next() {
                    Some(Token::Identifier(f)) => f,
                    _ => return Err(ParseError::UnexpectedEnd),
                };
                let _to = iter.next(); // skip TO
                let buffer = match iter.next() {
                    Some(Token::Identifier(b)) => b,
                    _ => return Err(ParseError::UnexpectedEnd),
                };
                statements.push(Statement::Load { file, buffer });
            }
            Token::Save => {
                iter.next();
                let buffer = match iter.next() {
                    Some(Token::Identifier(b)) => b,
                    _ => return Err(ParseError::UnexpectedEnd),
                };
                let _to = iter.next(); // skip TO
                let file = match iter.next() {
                    Some(Token::Identifier(f)) => f,
                    _ => return Err(ParseError::UnexpectedEnd),
                };
                statements.push(Statement::Save { buffer, file });
            }
            // FOR dan IF: placeholder, implementasi penuh bisa ditambah berikutnya
            Token::Dot => {
                iter.next();
            }
            _ => { iter.next(); }
        }
    }
    Ok(Procedure { statements })
}

#[cfg(test)]
mod tests {
    use super::*;
    #[allow(unused_imports)]
    use crate::ast::{Program, Identification, Environment, Data, Procedure, EnvironmentEntry, DataEntry, DataType};

    #[test]
    fn parse_minimal_program() {
        let src = "IDENTIFICATION. NAME HERE. PROCEDURE. COMPRESS.";
        let prog = parse_program(src).expect("should parse");
        assert_eq!(prog.identification.unwrap().entries, vec!["NAME".to_string(), "HERE".to_string()]);
        assert_eq!(prog.procedure.unwrap().statements, vec!["COMPRESS".to_string()]);
    }

    #[test]
    fn parse_full_sections() {
        let src = "IDENTIFICATION. A B. ENVIRONMENT. OS \"Linux\". DATA. SRC VIDEO-MP4 DST IMAGE-JPG. PROCEDURE. COMPRESS SRC TO DST.";
        let prog = parse_program(src).expect("parse all sections");
        assert_eq!(prog.environment.unwrap().entries, vec![EnvironmentEntry { key: "OS".to_string(), value: "Linux".to_string() }]);
        let data_entries = prog.data.unwrap().entries;
        assert_eq!(data_entries.len(), 2);
        assert_eq!(data_entries[0].name, "SRC");
        assert_eq!(data_entries[0].data_type, DataType::VideoMp4);
        assert_eq!(prog.procedure.unwrap().statements, vec!["COMPRESS".to_string()]);
    }

    #[test]
    fn parse_verify_only() {
        let src = "PROCEDURE. VERIFY-INTEGRITY FOO.";
        let prog = parse_program(src).expect("should parse verify");
        assert_eq!(prog.procedure.unwrap().statements, vec!["VERIFY-INTEGRITY".to_string()]);
    }
}
