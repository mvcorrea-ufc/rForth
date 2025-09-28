//! Parser for Forth source code
//!
//! The parser tokenizes Forth source code and handles:
//! - Word recognition and lookup
//! - Number parsing (integers)
//! - Comment handling
//! - String literals
//! - Compilation vs interpretation modes

use crate::{ForthError, ForthResult};
use heapless::{String, Vec};

/// Maximum token length
pub const MAX_TOKEN_LENGTH: usize = 64;

/// Token type for parsed Forth input
pub type Token = String<MAX_TOKEN_LENGTH>;

/// Parsing state
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum ParseState {
    /// Interpreting mode - execute words immediately
    Interpreting,
    /// Compiling mode - add words to current definition
    Compiling,
}

/// Parsed element from Forth source
#[derive(Debug, Clone)]
pub enum ParsedElement {
    /// A word to be looked up in the dictionary
    Word(Token),
    /// A numeric literal
    Number(i32),
    /// A string literal (for later implementation)
    String(Token),
    /// Comment (ignored during execution)
    Comment(Token),
}

/// Parser for Forth source code
#[derive(Debug)]
pub struct Parser {
    /// Current parsing state
    state: ParseState,
}

impl Parser {
    /// Create a new parser in interpreting mode
    pub fn new() -> Self {
        Self {
            state: ParseState::Interpreting,
        }
    }

    /// Set the parsing state
    pub fn set_state(&mut self, state: ParseState) {
        self.state = state;
    }

    /// Get the current parsing state
    pub fn state(&self) -> ParseState {
        self.state
    }

    /// Parse a line of Forth source code
    pub fn parse_line(&mut self, input: &str) -> ForthResult<Vec<ParsedElement, 32>> {
        let mut elements = Vec::new();
        let mut position = 0;

        while let Some(token) = self.next_token_from_input(input, &mut position)? {
            if token.is_empty() {
                continue;
            }

            // Handle line comments
            if token.starts_with('\\') {
                // Line comment - skip rest of line
                break;
            }
            
            // Handle block comments - proper multi-token parsing
            if token.starts_with('(') {
                let comment_result = self.parse_block_comment(input, &mut position, &token)?;
                if let Some(comment) = comment_result {
                    elements.push(ParsedElement::Comment(comment)).map_err(|_| ForthError::OutOfMemory)?;
                }
                continue;
            }

            // Parse numbers
            if let Ok(number) = self.parse_number(&token) {
                elements.push(ParsedElement::Number(number)).map_err(|_| ForthError::OutOfMemory)?;
                continue;
            }

            // Handle string literals - proper multi-token parsing
            if token.starts_with('"') || token == ".\"" {
                let string_result = self.parse_string_literal(input, &mut position, &token)?;
                if let Some((string_content, is_dot_quote)) = string_result {
                    if is_dot_quote {
                        // For ." strings, we need to add both the word and the string
                        elements.push(ParsedElement::Word(
                            Token::try_from(".\"").map_err(|_| ForthError::ParseError(
                                String::try_from("Failed to create .\" token").unwrap()
                            ))?
                        )).map_err(|_| ForthError::OutOfMemory)?;
                        elements.push(ParsedElement::String(string_content)).map_err(|_| ForthError::OutOfMemory)?;
                    } else {
                        // Regular string literal (S")
                        elements.push(ParsedElement::String(string_content)).map_err(|_| ForthError::OutOfMemory)?;
                    }
                }
                continue;
            }

            // Default: treat as word
            elements.push(ParsedElement::Word(token)).map_err(|_| ForthError::OutOfMemory)?;
        }

        Ok(elements)
    }

    /// Get the next token from the input string
    fn next_token_from_input(&self, input: &str, position: &mut usize) -> ForthResult<Option<Token>> {
        // Skip whitespace
        while *position < input.len() {
            let ch = input.chars().nth(*position).unwrap();
            if !ch.is_whitespace() {
                break;
            }
            *position += 1;
        }

        // Check if we've reached the end
        if *position >= input.len() {
            return Ok(None);
        }

        // Extract token
        let start = *position;
        while *position < input.len() {
            let ch = input.chars().nth(*position).unwrap();
            if ch.is_whitespace() {
                break;
            }
            *position += 1;
        }

        let token_str = &input[start..*position];
        let mut token = Token::new();
        token.push_str(token_str).map_err(|_| ForthError::ParseError(
            String::try_from("Token too long").unwrap()
        ))?;

        Ok(Some(token))
    }

    /// Parse a block comment starting with '(' and ending with ')'
    /// Updates position to point after the closing ')'
    fn parse_block_comment(&self, input: &str, position: &mut usize, first_token: &str) -> ForthResult<Option<Token>> {
        let mut comment = Token::new();
        
        // Add the first token (which starts with '(')
        comment.push_str(first_token).map_err(|_| ForthError::ParseError(
            String::try_from("Comment too long").unwrap()
        ))?;
        
        // If the first token already ends with ')', it's a complete comment
        if first_token.ends_with(')') {
            return Ok(Some(comment));
        }
        
        // Continue parsing until we find the closing ')'
        while let Some(token) = self.next_token_from_input(input, position)? {
            // Add space and token to comment
            comment.push(' ').map_err(|_| ForthError::ParseError(
                String::try_from("Comment too long").unwrap()
            ))?;
            comment.push_str(&token).map_err(|_| ForthError::ParseError(
                String::try_from("Comment too long").unwrap()
            ))?;
            
            // Check if this token ends the comment
            if token.ends_with(')') {
                return Ok(Some(comment));
            }
        }
        
        // If we reach here, we didn't find a closing ')'
        // In Forth, this is usually an error, but for robustness we'll just return the partial comment
        Ok(Some(comment))
    }

    /// Parse a string literal starting with '"' or '."' and ending with '"'
    /// Returns (string_content, is_dot_quote)
    fn parse_string_literal(&self, input: &str, position: &mut usize, first_token: &str) -> ForthResult<Option<(Token, bool)>> {
        let mut string_content = Token::new();
        let is_dot_quote = first_token == ".\"";
        
        // Handle different starting patterns
        if is_dot_quote {
            // For ." we need to get the next token which should start the string
            if let Some(next_token) = self.next_token_from_input(input, position)? {
                if next_token.starts_with('"') {
                    // Remove opening quote and add content
                    let content = &next_token[1..];
                    string_content.push_str(content).map_err(|_| ForthError::ParseError(
                        String::try_from("String too long").unwrap()
                    ))?;
                    
                    // If it also ends with quote, we're done
                    if next_token.ends_with('"') && next_token.len() > 1 {
                        // Remove the closing quote from content
                        let final_content = &string_content[..string_content.len()-1];
                        let mut final_token = Token::new();
                        final_token.push_str(final_content).map_err(|_| ForthError::ParseError(
                            String::try_from("String too long").unwrap()
                        ))?;
                        return Ok(Some((final_token, true)));
                    }
                } else {
                    return Err(ForthError::ParseError(
                        String::try_from("Expected opening quote after .\"").unwrap()
                    ));
                }
            } else {
                return Err(ForthError::ParseError(
                    String::try_from("Incomplete .\" string").unwrap()
                ));
            }
        } else if first_token.starts_with('"') {
            // Regular string literal starting with "
            let content = &first_token[1..];
            string_content.push_str(content).map_err(|_| ForthError::ParseError(
                String::try_from("String too long").unwrap()
            ))?;
            
            // If it already ends with quote, we're done
            if first_token.ends_with('"') && first_token.len() > 1 {
                // Remove the closing quote from content
                let final_content = &string_content[..string_content.len()-1];
                let mut final_token = Token::new();
                final_token.push_str(final_content).map_err(|_| ForthError::ParseError(
                    String::try_from("String too long").unwrap()
                ))?;
                return Ok(Some((final_token, false)));
            }
        }
        
        // Continue parsing until we find the closing '"'
        while let Some(token) = self.next_token_from_input(input, position)? {
            // Add space before token (to preserve spaces in multi-word strings)
            string_content.push(' ').map_err(|_| ForthError::ParseError(
                String::try_from("String too long").unwrap()
            ))?;
            
            // Check if this token ends the string
            if token.ends_with('"') {
                // Add content without the closing quote
                let content = &token[..token.len()-1];
                string_content.push_str(content).map_err(|_| ForthError::ParseError(
                    String::try_from("String too long").unwrap()
                ))?;
                return Ok(Some((string_content, is_dot_quote)));
            } else {
                // Add the whole token
                string_content.push_str(&token).map_err(|_| ForthError::ParseError(
                    String::try_from("String too long").unwrap()
                ))?;
            }
        }
        
        // If we reach here, we didn't find a closing '"'
        // Return the partial string
        Ok(Some((string_content, is_dot_quote)))
    }

    /// Parse a number from a token
    fn parse_number(&self, token: &str) -> Result<i32, ()> {
        // Handle different number formats
        if token.starts_with("0x") || token.starts_with("0X") {
            // Hexadecimal
            i32::from_str_radix(&token[2..], 16).map_err(|_| ())
        } else if token.starts_with("0b") || token.starts_with("0B") {
            // Binary
            i32::from_str_radix(&token[2..], 2).map_err(|_| ())
        } else if token.starts_with('0') && token.len() > 1 && token.chars().all(|c| c.is_ascii_digit()) {
            // Octal
            i32::from_str_radix(token, 8).map_err(|_| ())
        } else {
            // Decimal
            token.parse::<i32>().map_err(|_| ())
        }
    }


    /// Check if a word is a control structure word
    pub fn is_control_word(word: &str) -> bool {
        matches!(word.to_uppercase().as_str(), 
            "IF" | "ELSE" | "THEN" | "DO" | "LOOP" | "+LOOP" | 
            "BEGIN" | "UNTIL" | "WHILE" | "REPEAT" | 
            "CASE" | "OF" | "ENDOF" | "ENDCASE" |
            ":" | ";" | "[" | "]"
        )
    }

    /// Check if a word is immediate (executes even in compile mode)
    pub fn is_immediate_word(word: &str) -> bool {
        matches!(word.to_uppercase().as_str(),
            "IF" | "ELSE" | "THEN" | "DO" | "LOOP" | "+LOOP" |
            "BEGIN" | "UNTIL" | "WHILE" | "REPEAT" |
            ";" | "]" | "IMMEDIATE" | "LITERAL" | "[CHAR]"
        )
    }
}

impl Default for Parser {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_parse_simple_words() {
        let mut parser = Parser::new();
        let elements = parser.parse_line("DUP SWAP +").unwrap();
        
        assert_eq!(elements.len(), 3);
        
        match &elements[0] {
            ParsedElement::Word(word) => assert_eq!(word.as_str(), "DUP"),
            _ => panic!("Expected word"),
        }
        
        match &elements[1] {
            ParsedElement::Word(word) => assert_eq!(word.as_str(), "SWAP"),
            _ => panic!("Expected word"),
        }
        
        match &elements[2] {
            ParsedElement::Word(word) => assert_eq!(word.as_str(), "+"),
            _ => panic!("Expected word"),
        }
    }

    #[test]
    fn test_parse_numbers() {
        let mut parser = Parser::new();
        let elements = parser.parse_line("42 -17 0xFF 0b1010").unwrap();
        
        assert_eq!(elements.len(), 4);
        
        match &elements[0] {
            ParsedElement::Number(n) => assert_eq!(*n, 42),
            _ => panic!("Expected number"),
        }
        
        match &elements[1] {
            ParsedElement::Number(n) => assert_eq!(*n, -17),
            _ => panic!("Expected number"),
        }
        
        match &elements[2] {
            ParsedElement::Number(n) => assert_eq!(*n, 255), // 0xFF
            _ => panic!("Expected number"),
        }
        
        match &elements[3] {
            ParsedElement::Number(n) => assert_eq!(*n, 10), // 0b1010
            _ => panic!("Expected number"),
        }
    }

    #[test]
    fn test_parse_mixed() {
        let mut parser = Parser::new();
        let elements = parser.parse_line("42 DUP + 100 SWAP").unwrap();
        
        assert_eq!(elements.len(), 5);
        
        match &elements[0] {
            ParsedElement::Number(n) => assert_eq!(*n, 42),
            _ => panic!("Expected number"),
        }
        
        match &elements[1] {
            ParsedElement::Word(word) => assert_eq!(word.as_str(), "DUP"),
            _ => panic!("Expected word"),
        }
    }

    #[test]
    fn test_parse_line_comment() {
        let mut parser = Parser::new();
        let elements = parser.parse_line("42 DUP \\ this is a comment").unwrap();
        
        assert_eq!(elements.len(), 2);
        
        match &elements[0] {
            ParsedElement::Number(n) => assert_eq!(*n, 42),
            _ => panic!("Expected number"),
        }
        
        match &elements[1] {
            ParsedElement::Word(word) => assert_eq!(word.as_str(), "DUP"),
            _ => panic!("Expected word"),
        }
    }

    #[test]
    fn test_parse_block_comment() {
        let mut parser = Parser::new();
        // Test proper block comment parsing
        let elements = parser.parse_line("42 ( this is a block comment ) DUP").unwrap();
        
        // New behavior: properly parses block comments
        assert_eq!(elements.len(), 3);
        
        match &elements[0] {
            ParsedElement::Number(n) => assert_eq!(*n, 42),
            _ => panic!("Expected number"),
        }
        
        match &elements[1] {
            ParsedElement::Comment(comment) => {
                assert_eq!(comment.as_str(), "( this is a block comment )");
            },
            _ => panic!("Expected block comment"),
        }
        
        match &elements[2] {
            ParsedElement::Word(word) => assert_eq!(word.as_str(), "DUP"),
            _ => panic!("Expected word"),
        }
    }

    #[test]
    fn test_parse_single_token_block_comment() {
        let mut parser = Parser::new();
        let elements = parser.parse_line("42 (comment) DUP").unwrap();
        
        assert_eq!(elements.len(), 3);
        
        match &elements[0] {
            ParsedElement::Number(n) => assert_eq!(*n, 42),
            _ => panic!("Expected number"),
        }
        
        match &elements[1] {
            ParsedElement::Comment(comment) => {
                assert_eq!(comment.as_str(), "(comment)");
            },
            _ => panic!("Expected block comment"),
        }
        
        match &elements[2] {
            ParsedElement::Word(word) => assert_eq!(word.as_str(), "DUP"),
            _ => panic!("Expected word"),
        }
    }

    #[test]
    fn test_parse_incomplete_block_comment() {
        let mut parser = Parser::new();
        // Test parsing when closing ) is missing
        let elements = parser.parse_line("42 ( this is incomplete DUP").unwrap();
        
        assert_eq!(elements.len(), 2);
        
        match &elements[0] {
            ParsedElement::Number(n) => assert_eq!(*n, 42),
            _ => panic!("Expected number"),
        }
        
        match &elements[1] {
            ParsedElement::Comment(comment) => {
                assert_eq!(comment.as_str(), "( this is incomplete DUP");
            },
            _ => panic!("Expected partial block comment"),
        }
    }

    #[test]
    fn test_parse_simple_string_literal() {
        let mut parser = Parser::new();
        let elements = parser.parse_line(r#""hello" DUP"#).unwrap();
        
        assert_eq!(elements.len(), 2);
        
        match &elements[0] {
            ParsedElement::String(s) => assert_eq!(s.as_str(), "hello"),
            _ => panic!("Expected string"),
        }
        
        match &elements[1] {
            ParsedElement::Word(word) => assert_eq!(word.as_str(), "DUP"),
            _ => panic!("Expected word"),
        }
    }

    #[test]
    fn test_parse_multi_word_string_literal() {
        let mut parser = Parser::new();
        let elements = parser.parse_line(r#"42 " Hello World " DUP"#).unwrap();
        
        assert_eq!(elements.len(), 3);
        
        match &elements[0] {
            ParsedElement::Number(n) => assert_eq!(*n, 42),
            _ => panic!("Expected number"),
        }
        
        match &elements[1] {
            ParsedElement::String(s) => assert_eq!(s.as_str(), " Hello World "),
            _ => panic!("Expected string"),
        }
        
        match &elements[2] {
            ParsedElement::Word(word) => assert_eq!(word.as_str(), "DUP"),
            _ => panic!("Expected word"),
        }
    }

    #[test]
    fn test_parse_dot_quote_string() {
        let mut parser = Parser::new();
        let elements = parser.parse_line(".\" \" Hello World \" DUP").unwrap();
        
        assert_eq!(elements.len(), 3);
        
        match &elements[0] {
            ParsedElement::Word(word) => assert_eq!(word.as_str(), ".\""),
            _ => panic!("Expected .\" word"),
        }
        
        match &elements[1] {
            ParsedElement::String(s) => assert_eq!(s.as_str(), " Hello World "),
            _ => panic!("Expected string"),
        }
        
        match &elements[2] {
            ParsedElement::Word(word) => assert_eq!(word.as_str(), "DUP"),
            _ => panic!("Expected word"),
        }
    }

    #[test]
    fn test_parse_single_token_dot_quote() {
        let mut parser = Parser::new();
        let elements = parser.parse_line(".\" \"hello\" DUP").unwrap();
        
        assert_eq!(elements.len(), 3);
        
        match &elements[0] {
            ParsedElement::Word(word) => assert_eq!(word.as_str(), ".\""),
            _ => panic!("Expected .\" word"),
        }
        
        match &elements[1] {
            ParsedElement::String(s) => assert_eq!(s.as_str(), "hello"),
            _ => panic!("Expected string"),
        }
        
        match &elements[2] {
            ParsedElement::Word(word) => assert_eq!(word.as_str(), "DUP"),
            _ => panic!("Expected word"),
        }
    }

    #[test]
    fn test_control_words() {
        assert!(Parser::is_control_word("IF"));
        assert!(Parser::is_control_word("THEN"));
        assert!(Parser::is_control_word("DO"));
        assert!(Parser::is_control_word(":"));
        assert!(!Parser::is_control_word("DUP"));
    }

    #[test]
    fn test_immediate_words() {
        assert!(Parser::is_immediate_word("IF"));
        assert!(Parser::is_immediate_word(";"));
        assert!(Parser::is_immediate_word("IMMEDIATE"));
        assert!(!Parser::is_immediate_word("DUP"));
    }

    #[test]
    fn test_parsing_state() {
        let mut parser = Parser::new();
        assert_eq!(parser.state(), ParseState::Interpreting);
        
        parser.set_state(ParseState::Compiling);
        assert_eq!(parser.state(), ParseState::Compiling);
    }
}
