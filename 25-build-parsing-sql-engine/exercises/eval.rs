/// # Expression Evaluator Kata
///
/// Build a recursive descent parser and evaluator for arithmetic expressions.
/// Supports +, -, *, / with correct operator precedence and parentheses.
///
/// ## Types:
/// ```
/// enum Expr {
///     Num(f64),
///     Add(Box<Expr>, Box<Expr>),
///     Sub(Box<Expr>, Box<Expr>),
///     Mul(Box<Expr>, Box<Expr>),
///     Div(Box<Expr>, Box<Expr>),
/// }
/// ```
///
/// ## Functions to implement:
/// - `fn parse(input: &str) -> Result<Expr, String>` -- parse with precedence
/// - `fn eval(expr: &Expr) -> f64` -- evaluate an AST
/// - `fn eval_str(input: &str) -> Result<f64, String>` -- parse + eval
///
/// ## Grammar:
///   expr   = term (('+' | '-') term)*
///   term   = factor (('*' | '/') factor)*
///   factor = NUMBER | '(' expr ')'
///
/// ## Hints:
/// - Use a struct Parser { chars, pos } to track position
/// - parse_expr handles + and - (lowest precedence)
/// - parse_term handles * and / (higher precedence)
/// - parse_factor handles numbers and parenthesized sub-expressions
/// - Skip whitespace between tokens
///
/// ## Tests: 10

use kata_harness::run_tests;

// --- Expr type ---

#[derive(Debug)]
enum Expr {
    Num(f64),
    Add(Box<Expr>, Box<Expr>),
    Sub(Box<Expr>, Box<Expr>),
    Mul(Box<Expr>, Box<Expr>),
    Div(Box<Expr>, Box<Expr>),
}

/// Parse an arithmetic expression string into an AST.
/// Respects operator precedence: * and / bind tighter than + and -.
fn parse(_input: &str) -> Result<Expr, String> {
    // TODO:
    // 1. Create a parser state (Vec<char> of input, position index)
    // 2. Call parse_expr, then check that all input was consumed
    // 3. parse_expr: parse a term, then loop on '+'/'-' parsing more terms
    // 4. parse_term: parse a factor, then loop on '*'/'/' parsing more factors
    // 5. parse_factor: skip whitespace, then:
    //    - if digit or '.', scan the number
    //    - if '(', parse_expr recursively, expect ')'
    //    - else error
    todo!()
}

/// Evaluate an expression AST to a floating-point result.
fn eval(_expr: &Expr) -> f64 {
    // TODO: match on the Expr variant and compute recursively
    todo!()
}

/// Parse and evaluate an expression string in one step.
fn eval_str(_input: &str) -> Result<f64, String> {
    // TODO: call parse, then eval
    todo!()
}

// --- Tests ---

run_tests! {
    "Expression Evaluator",

    "eval single number" => {
        let result = eval_str("42").unwrap();
        assert!((result - 42.0).abs() < f64::EPSILON);
    },

    "eval addition" => {
        let result = eval_str("3 + 4").unwrap();
        assert!((result - 7.0).abs() < f64::EPSILON);
    },

    "eval subtraction" => {
        let result = eval_str("10 - 3").unwrap();
        assert!((result - 7.0).abs() < f64::EPSILON);
    },

    "eval multiplication" => {
        let result = eval_str("6 * 7").unwrap();
        assert!((result - 42.0).abs() < f64::EPSILON);
    },

    "eval division" => {
        let result = eval_str("20 / 4").unwrap();
        assert!((result - 5.0).abs() < f64::EPSILON);
    },

    "precedence: * before +" => {
        let result = eval_str("3 + 4 * 2").unwrap();
        assert!((result - 11.0).abs() < f64::EPSILON);
    },

    "precedence: multiple operators" => {
        let result = eval_str("2 + 3 * 4 - 1").unwrap();
        assert!((result - 13.0).abs() < f64::EPSILON);
    },

    "parentheses override precedence" => {
        let result = eval_str("(3 + 4) * 2").unwrap();
        assert!((result - 14.0).abs() < f64::EPSILON);
    },

    "nested parentheses" => {
        let result = eval_str("((2 + 3) * (4 - 1))").unwrap();
        assert!((result - 15.0).abs() < f64::EPSILON);
    },

    "complex expression" => {
        let result = eval_str("10 + 2 * 3 - 4 / 2").unwrap();
        // 10 + 6 - 2 = 14
        assert!((result - 14.0).abs() < f64::EPSILON);
    },
}
