/// # Shell Tokenizer Kata -- Solution
///
/// A character-by-character tokenizer for shell input.

use kata_harness::run_tests;

#[derive(Debug, PartialEq)]
enum Token {
    Word(String),
    Pipe,
    RedirectIn,
    RedirectOut,
    RedirectAppend,
}

fn tokenize(input: &str) -> Vec<Token> {
    let mut tokens = Vec::new();
    let mut current_word = String::new();
    let chars: Vec<char> = input.chars().collect();
    let mut i = 0;

    while i < chars.len() {
        let c = chars[i];

        match c {
            ' ' | '\t' => {
                if !current_word.is_empty() {
                    tokens.push(Token::Word(current_word.clone()));
                    current_word.clear();
                }
                i += 1;
            }
            '|' => {
                if !current_word.is_empty() {
                    tokens.push(Token::Word(current_word.clone()));
                    current_word.clear();
                }
                tokens.push(Token::Pipe);
                i += 1;
            }
            '<' => {
                if !current_word.is_empty() {
                    tokens.push(Token::Word(current_word.clone()));
                    current_word.clear();
                }
                tokens.push(Token::RedirectIn);
                i += 1;
            }
            '>' => {
                if !current_word.is_empty() {
                    tokens.push(Token::Word(current_word.clone()));
                    current_word.clear();
                }
                if i + 1 < chars.len() && chars[i + 1] == '>' {
                    tokens.push(Token::RedirectAppend);
                    i += 2;
                } else {
                    tokens.push(Token::RedirectOut);
                    i += 1;
                }
            }
            '"' => {
                if !current_word.is_empty() {
                    tokens.push(Token::Word(current_word.clone()));
                    current_word.clear();
                }
                i += 1; // skip opening quote
                while i < chars.len() && chars[i] != '"' {
                    current_word.push(chars[i]);
                    i += 1;
                }
                tokens.push(Token::Word(current_word.clone()));
                current_word.clear();
                if i < chars.len() {
                    i += 1; // skip closing quote
                }
            }
            _ => {
                current_word.push(c);
                i += 1;
            }
        }
    }

    if !current_word.is_empty() {
        tokens.push(Token::Word(current_word));
    }

    tokens
}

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
