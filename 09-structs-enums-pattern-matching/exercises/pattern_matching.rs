/// # Pattern Matching Kata
///
/// Practice advanced pattern matching: destructuring enums, match guards,
/// recursive expression evaluation, and filtering with patterns.
///
/// ## Types and functions to implement:
///
/// ### Value enum
/// - `enum Value { Int(i32), Float(f64), Text(String), Bool(bool), Nothing }`
/// - `describe_value(v: &Value) -> String`
///   Returns: "int: 42", "float: 3.14", "text: hello", "bool: true", "nothing"
///
/// ### flatten_options
/// - `flatten_options(opts: &[Option<i32>]) -> Vec<i32>`
///   Collect only the Some values, discarding None.
///
/// ### Expr enum (arithmetic expression tree)
/// - `enum Expr { Num(f64), Add(Box<Expr>, Box<Expr>), Mul(Box<Expr>, Box<Expr>) }`
/// - `eval(expr: &Expr) -> f64` -- recursively evaluate the expression tree
///
/// ### classify_temperature
/// - `classify_temperature(celsius: f64) -> &'static str`
///   Use match with guards:
///   - < 0     => "freezing"
///   - 0..15   => "cold"
///   - 15..25  => "mild"
///   - 25..35  => "warm"
///   - >= 35   => "hot"
///
/// ## Hints:
/// - Use `match` with pattern destructuring for enums
/// - For `flatten_options`, consider using `if let` in a loop or iterator methods
/// - For `eval`, recursively call eval on sub-expressions
/// - Match guards use `if` after the pattern: `n if n > 0 => ...`
///
/// ## Tests: 10

use kata_harness::run_tests;

// --- Types ---

/// A dynamically-typed value.
enum Value {
    Int(i32),
    Float(f64),
    Text(String),
    Bool(bool),
    Nothing,
}

/// Describe a Value as a human-readable string.
/// Returns: "int: 42", "float: 3.14", "text: hello", "bool: true", "nothing"
fn describe_value(_v: &Value) -> String {
    // TODO: match on each variant and return the appropriate string
    todo!()
}

/// Collect only the Some values from a slice of Options.
fn flatten_options(_opts: &[Option<i32>]) -> Vec<i32> {
    // TODO: iterate through opts, collecting only the Some values
    todo!()
}

/// An arithmetic expression tree.
enum Expr {
    Num(f64),
    Add(Box<Expr>, Box<Expr>),
    Mul(Box<Expr>, Box<Expr>),
}

/// Recursively evaluate an expression tree.
fn eval(_expr: &Expr) -> f64 {
    // TODO: match on each variant:
    //   Num(n) => return n
    //   Add(l, r) => eval(l) + eval(r)
    //   Mul(l, r) => eval(l) * eval(r)
    todo!()
}

/// Classify a temperature in Celsius using match guards.
fn classify_temperature(_celsius: f64) -> &'static str {
    // TODO: use match with guards to classify:
    //   < 0     => "freezing"
    //   0..15   => "cold"
    //   15..25  => "mild"
    //   25..35  => "warm"
    //   >= 35   => "hot"
    todo!()
}

// --- Tests ---

run_tests! {
    "Pattern Matching",

    "describe_value Int" => {
        let v = Value::Int(42);
        assert_eq!(describe_value(&v), "int: 42");
    },

    "describe_value Float" => {
        let v = Value::Float(3.14);
        assert_eq!(describe_value(&v), "float: 3.14");
    },

    "describe_value Text" => {
        let v = Value::Text(String::from("hello"));
        assert_eq!(describe_value(&v), "text: hello");
    },

    "describe_value Nothing" => {
        let v = Value::Nothing;
        assert_eq!(describe_value(&v), "nothing");
    },

    "flatten_options filters out None" => {
        let opts = vec![Some(1), None, Some(3), None, Some(5)];
        assert_eq!(flatten_options(&opts), vec![1, 3, 5]);
    },

    "flatten_options all None" => {
        let opts: Vec<Option<i32>> = vec![None, None, None];
        assert_eq!(flatten_options(&opts), Vec::<i32>::new());
    },

    "eval simple number" => {
        let expr = Expr::Num(42.0);
        assert!((eval(&expr) - 42.0).abs() < 1e-9);
    },

    "eval addition: 3 + 4 = 7" => {
        let expr = Expr::Add(
            Box::new(Expr::Num(3.0)),
            Box::new(Expr::Num(4.0)),
        );
        assert!((eval(&expr) - 7.0).abs() < 1e-9);
    },

    "eval nested: (2 + 3) * (4 + 1) = 25" => {
        let expr = Expr::Mul(
            Box::new(Expr::Add(
                Box::new(Expr::Num(2.0)),
                Box::new(Expr::Num(3.0)),
            )),
            Box::new(Expr::Add(
                Box::new(Expr::Num(4.0)),
                Box::new(Expr::Num(1.0)),
            )),
        );
        assert!((eval(&expr) - 25.0).abs() < 1e-9);
    },

    "classify_temperature with guards" => {
        assert_eq!(classify_temperature(-10.0), "freezing");
        assert_eq!(classify_temperature(5.0), "cold");
        assert_eq!(classify_temperature(20.0), "mild");
        assert_eq!(classify_temperature(30.0), "warm");
        assert_eq!(classify_temperature(40.0), "hot");
    },
}
