/// # SQL Tokenizer Kata
///
/// Build a tokenizer (lexer) that breaks SQL-like input into tokens. The
/// tokenizer scans the input string character by character, recognizing
/// keywords, identifiers, numbers, string literals, and symbols.
///
/// ## Types:
/// ```
/// enum Token {
///     Select, From, Where, Star, Comma, Eq,
///     Number(i64), Ident(String), StringLit(String),
///     Semicolon, Eof,
/// }
/// ```
///
/// ## Functions to implement:
/// - `fn tokenize(input: &str) -> Vec<Token>`
///
/// ## Hints:
/// - Skip whitespace
/// - If char is a letter, scan the full word; check if it's a keyword
/// - If char is a digit, scan the full number
/// - If char is a single quote, scan until the closing quote for StringLit
/// - Special single chars: * , = ;
/// - Keywords are case-insensitive: "SELECT", "select", "Select" all match
///
/// ## Tests: 10

use kata_harness::run_tests;

// --- Token type ---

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

/// Tokenize a SQL-like input string into a sequence of tokens.
/// The last token should always be Token::Eof.
fn tokenize(_input: &str) -> Vec<Token> {
    // TODO:
    // 1. Convert input to a char iterator (or use chars().peekable())
    // 2. Loop: skip whitespace, then match on the current character:
    //    - '*' -> Star
    //    - ',' -> Comma
    //    - '=' -> Eq
    //    - ';' -> Semicolon
    //    - '\'' -> scan string literal until closing '\''
    //    - digit -> scan all digits, parse as i64 -> Number
    //    - letter -> scan word, check if keyword (SELECT/FROM/WHERE)
    //      if not a keyword -> Ident
    // 3. Push Eof at the end
    todo!()
}

// --- Tests ---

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
