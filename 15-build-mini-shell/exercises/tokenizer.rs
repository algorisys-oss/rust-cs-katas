/// # Shell Tokenizer Kata
///
/// Build a tokenizer that breaks shell input strings into meaningful tokens.
/// This is the first step in any shell, compiler, or interpreter -- turning
/// raw text into structured pieces the program can work with.
///
/// ## Types to define:
///
/// - `enum Token { Word(String), Pipe, RedirectIn, RedirectOut, RedirectAppend }`
///
/// ## Functions to implement:
///
/// - `tokenize(input: &str) -> Vec<Token>` -- break input into tokens
///
/// ## Rules:
/// - Whitespace separates tokens (but is not a token itself)
/// - `|` becomes Token::Pipe
/// - `<` becomes Token::RedirectIn
/// - `>` becomes Token::RedirectOut
/// - `>>` becomes Token::RedirectAppend
/// - Quoted strings ("...") become a single Word token (without the quotes)
/// - Everything else is a Word token
///
/// ## Hints:
/// - Iterate character by character with `.chars()` and use an index or peekable iterator
/// - When you see `"`, collect everything until the closing `"`
/// - When you see `>`, peek ahead to check for `>>` vs `>`
/// - Build up Word tokens character by character, flushing when you hit whitespace or a special char
///
/// ## Tests: 10

use kata_harness::run_tests;

// --- Token enum ---

#[derive(Debug, PartialEq)]
enum Token {
    Word(String),
    Pipe,
    RedirectIn,
    RedirectOut,
    RedirectAppend,
}

/// Tokenize a shell input string into a vector of tokens.
fn tokenize(_input: &str) -> Vec<Token> {
    // TODO: iterate through the input character by character
    // - skip whitespace (but flush any current word first)
    // - handle `|`, `<`, `>`, `>>` as special tokens
    // - handle quoted strings: collect everything between " and "
    // - accumulate other characters into Word tokens
    todo!()
}

// --- Tests ---

run_tests! {
    "Shell Tokenizer",

    "single word" => {
        assert_eq!(tokenize("ls"), vec![Token::Word("ls".into())]);
    },

    "multiple words" => {
        assert_eq!(
            tokenize("ls -la"),
            vec![Token::Word("ls".into()), Token::Word("-la".into())]
        );
    },

    "command with pipe" => {
        assert_eq!(
            tokenize("ls | grep foo"),
            vec![
                Token::Word("ls".into()),
                Token::Pipe,
                Token::Word("grep".into()),
                Token::Word("foo".into()),
            ]
        );
    },

    "redirect output" => {
        assert_eq!(
            tokenize("echo hello > out.txt"),
            vec![
                Token::Word("echo".into()),
                Token::Word("hello".into()),
                Token::RedirectOut,
                Token::Word("out.txt".into()),
            ]
        );
    },

    "redirect append" => {
        assert_eq!(
            tokenize("echo hello >> out.txt"),
            vec![
                Token::Word("echo".into()),
                Token::Word("hello".into()),
                Token::RedirectAppend,
                Token::Word("out.txt".into()),
            ]
        );
    },

    "redirect input" => {
        assert_eq!(
            tokenize("sort < names.txt"),
            vec![
                Token::Word("sort".into()),
                Token::RedirectIn,
                Token::Word("names.txt".into()),
            ]
        );
    },

    "quoted string becomes single word" => {
        assert_eq!(
            tokenize("echo \"hello world\""),
            vec![Token::Word("echo".into()), Token::Word("hello world".into())]
        );
    },

    "multiple pipes" => {
        assert_eq!(
            tokenize("cat file | grep pattern | wc -l"),
            vec![
                Token::Word("cat".into()),
                Token::Word("file".into()),
                Token::Pipe,
                Token::Word("grep".into()),
                Token::Word("pattern".into()),
                Token::Pipe,
                Token::Word("wc".into()),
                Token::Word("-l".into()),
            ]
        );
    },

    "empty input" => {
        let result: Vec<Token> = tokenize("");
        assert!(result.is_empty());
    },

    "mixed operators" => {
        assert_eq!(
            tokenize("sort < in.txt | head > out.txt"),
            vec![
                Token::Word("sort".into()),
                Token::RedirectIn,
                Token::Word("in.txt".into()),
                Token::Pipe,
                Token::Word("head".into()),
                Token::RedirectOut,
                Token::Word("out.txt".into()),
            ]
        );
    },
}
