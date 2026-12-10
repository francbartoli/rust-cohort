// Example stub:
pub fn tokenize(input: &str) -> Vec<Token> {
    let mut tokens = Vec::new(); // Empty mutable vector for now
    let mut chars = input.chars().peekable();
    while let Some(&ch) = chars.peek() {
        match ch {
            '{' => {
                chars.next();
                tokens.push(Token::LeftBrace);
            }
            '}' => {
                chars.next();
                tokens.push(Token::RightBrace);
            }
            '"' => {
                chars.next(); // consume the opening quote
                // owned and growable string type
                let mut tokenized_string = String::new();
                while let Some(&next_char) = chars.peek() {
                    println!("{:?}", next_char);
                    if next_char == '"' {
                        break;
                    } else {
                        tokenized_string.push(next_char);
                        println!("{:?}", tokenized_string);
                    }
                    chars.next();
                }
                println!("tokenized_string:{}", tokenized_string);
                tokens.push(Token::TokenizedString(tokenized_string));
                chars.next();
            }
            _ => {
                chars.next(); // skip other characters for now
            }
        }
    }
    println!("{:?}", tokens);
    tokens
}

#[derive(Debug, Clone, PartialEq)]
pub enum Token {
    LeftBrace,
    RightBrace,
    TokenizedString(String),
    Number(f64),
    // ...
}

#[cfg(test)]
mod tests {
    use super::*;

    // Tests will be added here, starting in Step 3.

    #[test]
    fn test_empty_braces() {
        let tokens = tokenize("{}");
        assert_eq!(tokens.len(), 2);
        assert_eq!(tokens[0], Token::LeftBrace);
        assert_eq!(tokens[1], Token::RightBrace);
    }
    #[test]
    fn test_simple_string() {
        let tokens = tokenize(r#""hello""#);
        assert_eq!(tokens.len(), 1);
        assert_eq!(tokens[0], Token::TokenizedString("hello".to_string()));
    }
    #[test]
    fn test_tokenize_string() {
        let tokens = tokenize(r#""hello world""#);

        assert_eq!(tokens.len(), 1);
        assert_eq!(tokens[0], Token::TokenizedString("hello world".to_string()));
    }
    #[test]
    fn test_tokenize_double_string() {
        let tokens = tokenize(r#""hello" "world""#);

        assert_eq!(tokens.len(), 2);
        assert_eq!(tokens[0], Token::TokenizedString("hello".to_string()));
        assert_eq!(tokens[1], Token::TokenizedString("world".to_string()));
    }
    #[test]
    fn test_tokenize_json_string() {
        let tokens = tokenize(r#"{"hello": "world"}"#);

        assert_eq!(tokens.len(), 4);
        assert_eq!(tokens[0], Token::LeftBrace);
        assert_eq!(tokens[1], Token::TokenizedString("hello".to_string()));
        assert_eq!(tokens[2], Token::TokenizedString("world".to_string()));
        assert_eq!(tokens[3], Token::RightBrace);
    }
}
