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
        // quick pre-processing: ensure dots are separated by whitespace
        let spaced = self
            .input
            .replace('.', " . ")
            // hyphen handling is left for keyword matching
            ;

        for raw in spaced
            .split_whitespace()
            .map(|s| s.trim())
            .filter(|s| !s.is_empty())
        {
            let tok = if raw.starts_with('"') && raw.ends_with('"') && raw.len() >= 2 {
                // quoted string literal
                let inner = &raw[1..raw.len() - 1];
                Token::StringLiteral(inner.to_string())
            } else {
                let upper = raw.to_uppercase();
                match upper.as_str() {
                    "IDENTIFICATION" => Token::Identification,
                    "ENVIRONMENT" => Token::Environment,
                    "DATA" => Token::Data,
                    "PROCEDURE" => Token::Procedure,
                    "COMPRESS" => Token::Compress,
                    "VERIFY-INTEGRITY" => Token::VerifyIntegrity,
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
