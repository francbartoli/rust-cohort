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
                    match next_char {
                        '"' => {
                            break;
                        }
                        _ => {
                            tokenized_string.push(next_char);
                            println!("{:?}", tokenized_string);
                        }
                    }
                    chars.next();
                }
                println!("tokenized_string:{}", tokenized_string);
                tokens.push(Token::TokenizedString(tokenized_string));
                chars.next();
            }
            '0'..='9' | '-' => {
                let mut number_as_string = String::new();
                number_as_string.push(ch);
                chars.next();
                while let Some(&next_char) = chars.peek() {
                    println!("next char:{:?}", next_char);
                    match next_char {
                        '0'..='9' | '.' => {
                            number_as_string.push(next_char);
                            chars.next();
                        }
                        _ => {
                            break;
                        }
                    }
                }
                println!("number to tokenize:{}", number_as_string);
                let tokenized_number: f64 = number_as_string.parse().unwrap();
                tokens.push(Token::TokenizedNumber(tokenized_number));
            }
            'f' | 't' | 'n' => {
                let mut boolean_as_string = String::new();
                boolean_as_string.push(ch);
                chars.next();
                while let Some(&next_char) = chars.peek() {
                    println!("next char:{:?}", next_char);
                    if next_char.is_alphabetic() {
                        boolean_as_string.push(next_char);
                        chars.next();
                    } else {
                        break;
                    }
                }
                match boolean_as_string.as_str() {
                    "true" => tokens.push(Token::Boolean(true)),
                    "false" => tokens.push(Token::Boolean(false)),
                    "null" => tokens.push(Token::Null),
                    _ => println!("Not a valid string {}", boolean_as_string),
                }
            }
            _ => {
                chars.next(); // skip other characters for now
            }
        }
    }
    println!("tokens are: {:?}", tokens);
    tokens
}

#[derive(Debug, Clone, PartialEq)]
pub enum Token {
    LeftBrace,
    RightBrace,
    TokenizedString(String),
    TokenizedNumber(f64),
    Boolean(bool),
    Null,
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

    #[test]
    fn test_empty_string() {
        // Outer boundary: adjacent quotes with no inner content
        let tokens = tokenize(r#""""#);
        assert_eq!(tokens.len(), 1);
        assert_eq!(tokens[0], Token::TokenizedString("".to_string()));
    }

    #[test]
    fn test_string_containing_json_special_chars() {
        // Inner handling: JSON delimiters inside strings don't break tokenization
        let tokens = tokenize(r#""{key: value}""#);
        assert_eq!(tokens.len(), 1);
        assert_eq!(
            tokens[0],
            Token::TokenizedString("{key: value}".to_string())
        );
    }

    #[test]
    fn test_string_with_keyword_like_content() {
        // Inner handling: "true", "false", "null" inside strings stay as string content
        let tokens = tokenize(r#""not true or false""#);
        assert_eq!(tokens.len(), 1);
        assert_eq!(
            tokens[0],
            Token::TokenizedString("not true or false".to_string())
        );
    }

    #[test]
    fn test_string_with_number_like_content() {
        // Inner handling: numeric content inside strings doesn't become Number tokens
        let tokens = tokenize(r#""phone: 555-1234""#);
        assert_eq!(tokens.len(), 1);
        assert_eq!(
            tokens[0],
            Token::TokenizedString("phone: 555-1234".to_string())
        );
    }

    #[test]
    fn test_number() {
        let tokens = tokenize("42");
        assert_eq!(tokens.len(), 1);
        assert_eq!(tokens[0], Token::TokenizedNumber(42.0));
    }

    #[test]
    fn test_negative_number() {
        let tokens = tokenize("-42");
        assert_eq!(tokens.len(), 1);
        assert_eq!(tokens[0], Token::TokenizedNumber(-42.0));
    }

    #[test]
    fn test_decimal_number() {
        let tokens = tokenize("0.5");
        assert_eq!(tokens.len(), 1);
        assert_eq!(tokens[0], Token::TokenizedNumber(0.5));
    }

    #[test]
    fn test_leading_decimal_not_a_number() {
        // .5 is invalid JSON - numbers must have leading digit (0.5 is valid)
        let tokens = tokenize(".5");
        // Should NOT be interpreted as 0.5
        assert!(!tokens.contains(&Token::TokenizedNumber(0.5)));
    }

    #[test]
    fn test_boolean_and_null() {
        let tokens = tokenize("true false null");
        assert_eq!(tokens.len(), 3);
        assert_eq!(tokens[0], Token::Boolean(true));
        assert_eq!(tokens[1], Token::Boolean(false));
        assert_eq!(tokens[2], Token::Null);
    }
}
