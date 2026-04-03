/// # Pattern Matching Kata -- Solution
///
/// Demonstrates advanced pattern matching: destructuring, guards,
/// recursive evaluation, and Option filtering.

use kata_harness::run_tests;

/// A dynamically-typed value.
enum Value {
    Int(i32),
    Float(f64),
    Text(String),
    Bool(bool),
    Nothing,
}

/// Describe a Value as a human-readable string.
fn describe_value(v: &Value) -> String {
    match v {
        Value::Int(n) => format!("int: {}", n),
        Value::Float(f) => format!("float: {}", f),
        Value::Text(s) => format!("text: {}", s),
        Value::Bool(b) => format!("bool: {}", b),
        Value::Nothing => String::from("nothing"),
    }
}

/// Collect only the Some values from a slice of Options.
fn flatten_options(opts: &[Option<i32>]) -> Vec<i32> {
    let mut result = Vec::new();
    for opt in opts {
        if let Some(val) = opt {
            result.push(*val);
        }
    }
    result
}

/// An arithmetic expression tree.
enum Expr {
    Num(f64),
    Add(Box<Expr>, Box<Expr>),
    Mul(Box<Expr>, Box<Expr>),
}

/// Recursively evaluate an expression tree.
fn eval(expr: &Expr) -> f64 {
    match expr {
        Expr::Num(n) => *n,
        Expr::Add(left, right) => eval(left) + eval(right),
        Expr::Mul(left, right) => eval(left) * eval(right),
    }
}

/// Classify a temperature in Celsius using match guards.
fn classify_temperature(celsius: f64) -> &'static str {
    match celsius {
        t if t < 0.0 => "freezing",
        t if t < 15.0 => "cold",
        t if t < 25.0 => "mild",
        t if t < 35.0 => "warm",
        _ => "hot",
    }
}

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
