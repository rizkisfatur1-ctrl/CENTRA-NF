// Lexer for CENTRA-NF
// Minimal implementation covering v0.1 keyword set.

#[derive(Debug, PartialEq, Eq, Clone)]
pub enum Token {
    // divisions
    Identification,
    Environment,
    Data,
    Procedure,
    // operations
    Compress,
    VerifyIntegrity,
    For,
    In,
    If,
    Then,
    Else,
    Load,
    Save,
    // data types
    VideoMp4,
    ImageJpg,
    FinancialDecimal,
    // identifiers and literals
    Identifier(String),
    StringLiteral(String),
    Dot,
    EndOfFile,
}

/// Simple lexer which splits on whitespace and recognizes keywords.
pub struct Lexer<'a> {
    input: &'a str,
    tokens: Vec<Token>,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn lex_basic_divisions() {
        let src = "IDENTIFICATION. ENVIRONMENT. DATA. PROCEDURE.";
        let toks = Lexer::new(src).tokenize();
        assert_eq!(
            toks,
            vec![
                Token::Identification,
                Token::Dot,
                Token::Environment,
                Token::Dot,
                Token::Data,
                Token::Dot,
                Token::Procedure,
                Token::Dot,
                Token::EndOfFile,
            ]
        );
    }
}
impl<'a> Lexer<'a> {
    pub fn new(input: &'a str) -> Self {
        Lexer { input, tokens: Vec::new() }
    }

    pub fn tokenize(mut self) -> Vec<Token> {
        // Strategy: first extract quoted strings, replace with placeholders, tokenize, then restore.
        let mut quoted_strings: Vec<String> = Vec::new();
        let mut temp_input = self.input.to_string();
        
        // Extract quoted strings
        let mut result = String::new();
        let mut in_quote = false;
        let mut current_str = String::new();
        for ch in temp_input.chars() {
            if ch == '"' {
                if in_quote {
                    // end of quote
                    quoted_strings.push(current_str.clone());
                    result.push_str(&format!("__QUOTE_{}__", quoted_strings.len() - 1));
                    current_str.clear();
                    in_quote = false;
                } else {
                    in_quote = true;
                }
            } else if in_quote {
                current_str.push(ch);
            } else {
                result.push(ch);
            }
        }
        
        // now tokenize with dots separated
        let spaced = result.replace('.', " . ");
        
        for raw in spaced
            .split_whitespace()
            .map(|s| s.trim())
            .filter(|s| !s.is_empty())
        {
            let tok = if raw.starts_with("__QUOTE_") && raw.ends_with("__") {
                // extract quote index
                let idx_str = &raw[8..raw.len()-2];
                if let Ok(idx) = idx_str.parse::<usize>() {
                    if idx < quoted_strings.len() {
                        Token::StringLiteral(quoted_strings[idx].clone())
                    } else {
                        Token::Identifier(raw.to_string())
                    }
                } else {
                    Token::Identifier(raw.to_string())
                }
            } else {
                let upper = raw.to_uppercase();
                match upper.as_str() {
                    "IDENTIFICATION" => Token::Identification,
                    "ENVIRONMENT" => Token::Environment,
                    "DATA" => Token::Data,
                    "PROCEDURE" => Token::Procedure,
                    "COMPRESS" => Token::Compress,
                    "VERIFY-INTEGRITY" => Token::VerifyIntegrity,
                    "FOR" => Token::For,
                    "IN" => Token::In,
                    "IF" => Token::If,
                    "THEN" => Token::Then,
                    "ELSE" => Token::Else,
                    "LOAD" => Token::Load,
                    "SAVE" => Token::Save,
                    "VIDEO-MP4" => Token::VideoMp4,
                    "IMAGE-JPG" => Token::ImageJpg,
                    "FINANCIAL-DECIMAL" => Token::FinancialDecimal,
                    "." => Token::Dot,
                    other => Token::Identifier(other.to_string()),
                }
            };
            self.tokens.push(tok);
        }
        self.tokens.push(Token::EndOfFile);
        self.tokens
    }
}
