/// # SQL Tokenizer Kata -- Solution
///
/// SQL tokenizer using a peekable char iterator.

use kata_harness::run_tests;

#[derive(Debug, Clone, PartialEq)]
enum Token {
    Select,
    From,
    Where,
    Star,
    Comma,
    Eq,
    Number(i64),
    Ident(String),
    StringLit(String),
    Semicolon,
    Eof,
}

fn tokenize(input: &str) -> Vec<Token> {
    let mut tokens = Vec::new();
    let mut chars = input.chars().peekable();

    while let Some(&ch) = chars.peek() {
        if ch.is_whitespace() {
            chars.next();
            continue;
        }

        match ch {
            '*' => {
                tokens.push(Token::Star);
                chars.next();
            }
            ',' => {
                tokens.push(Token::Comma);
                chars.next();
            }
            '=' => {
                tokens.push(Token::Eq);
                chars.next();
            }
            ';' => {
                tokens.push(Token::Semicolon);
                chars.next();
            }
            '\'' => {
                chars.next(); // consume opening quote
                let mut s = String::new();
                while let Some(&c) = chars.peek() {
                    if c == '\'' {
                        chars.next(); // consume closing quote
                        break;
                    }
                    s.push(c);
                    chars.next();
                }
                tokens.push(Token::StringLit(s));
            }
            c if c.is_ascii_digit() => {
                let mut num_str = String::new();
                while let Some(&d) = chars.peek() {
                    if d.is_ascii_digit() {
                        num_str.push(d);
                        chars.next();
                    } else {
                        break;
                    }
                }
                let n: i64 = num_str.parse().unwrap();
                tokens.push(Token::Number(n));
            }
            c if c.is_alphabetic() || c == '_' => {
                let mut word = String::new();
                while let Some(&w) = chars.peek() {
                    if w.is_alphanumeric() || w == '_' {
                        word.push(w);
                        chars.next();
                    } else {
                        break;
                    }
                }
                let upper = word.to_uppercase();
                match upper.as_str() {
                    "SELECT" => tokens.push(Token::Select),
                    "FROM" => tokens.push(Token::From),
                    "WHERE" => tokens.push(Token::Where),
                    _ => tokens.push(Token::Ident(word)),
                }
            }
            _ => {
                // Skip unknown characters
                chars.next();
            }
        }
    }

    tokens.push(Token::Eof);
    tokens
}

run_tests! {
    "SQL Tokenizer",

    "empty input" => {
        let tokens = tokenize("");
        assert_eq!(tokens, vec![Token::Eof]);
    },

    "single keyword SELECT" => {
        let tokens = tokenize("SELECT");
        assert_eq!(tokens, vec![Token::Select, Token::Eof]);
    },

    "keywords are case-insensitive" => {
        let tokens = tokenize("select FROM where");
        assert_eq!(tokens, vec![Token::Select, Token::From, Token::Where, Token::Eof]);
    },

    "identifiers" => {
        let tokens = tokenize("users name age");
        assert_eq!(tokens, vec![
            Token::Ident("users".to_string()),
            Token::Ident("name".to_string()),
            Token::Ident("age".to_string()),
            Token::Eof,
        ]);
    },

    "numbers" => {
        let tokens = tokenize("42 100 0");
        assert_eq!(tokens, vec![
            Token::Number(42),
            Token::Number(100),
            Token::Number(0),
            Token::Eof,
        ]);
    },

    "string literals" => {
        let tokens = tokenize("'hello' 'world'");
        assert_eq!(tokens, vec![
            Token::StringLit("hello".to_string()),
            Token::StringLit("world".to_string()),
            Token::Eof,
        ]);
    },

    "symbols" => {
        let tokens = tokenize("* , = ;");
        assert_eq!(tokens, vec![
            Token::Star, Token::Comma, Token::Eq, Token::Semicolon, Token::Eof,
        ]);
    },

    "full SELECT * query" => {
        let tokens = tokenize("SELECT * FROM users;");
        assert_eq!(tokens, vec![
            Token::Select, Token::Star, Token::From,
            Token::Ident("users".to_string()), Token::Semicolon, Token::Eof,
        ]);
    },

    "SELECT with WHERE clause" => {
        let tokens = tokenize("SELECT * FROM users WHERE id = 1;");
        assert_eq!(tokens, vec![
            Token::Select, Token::Star, Token::From,
            Token::Ident("users".to_string()), Token::Where,
            Token::Ident("id".to_string()), Token::Eq,
            Token::Number(1), Token::Semicolon, Token::Eof,
        ]);
    },

    "SELECT specific columns" => {
        let tokens = tokenize("SELECT name, age FROM users;");
        assert_eq!(tokens, vec![
            Token::Select,
            Token::Ident("name".to_string()), Token::Comma,
            Token::Ident("age".to_string()), Token::From,
            Token::Ident("users".to_string()), Token::Semicolon, Token::Eof,
        ]);
    },
}
