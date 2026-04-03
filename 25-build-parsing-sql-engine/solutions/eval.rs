/// # Expression Evaluator Kata -- Solution
///
/// Recursive descent parser and evaluator for arithmetic expressions.

use kata_harness::run_tests;

#[derive(Debug)]
enum Expr {
    Num(f64),
    Add(Box<Expr>, Box<Expr>),
    Sub(Box<Expr>, Box<Expr>),
    Mul(Box<Expr>, Box<Expr>),
    Div(Box<Expr>, Box<Expr>),
}

struct Parser {
    chars: Vec<char>,
    pos: usize,
}

impl Parser {
    fn new(input: &str) -> Parser {
        Parser {
            chars: input.chars().collect(),
            pos: 0,
        }
    }

    fn skip_whitespace(&mut self) {
        while self.pos < self.chars.len() && self.chars[self.pos].is_whitespace() {
            self.pos += 1;
        }
    }

    fn peek(&mut self) -> Option<char> {
        self.skip_whitespace();
        self.chars.get(self.pos).copied()
    }

    fn consume(&mut self) -> Option<char> {
        self.skip_whitespace();
        if self.pos < self.chars.len() {
            let ch = self.chars[self.pos];
            self.pos += 1;
            Some(ch)
        } else {
            None
        }
    }

    fn parse_expr(&mut self) -> Result<Expr, String> {
        let mut left = self.parse_term()?;

        loop {
            match self.peek() {
                Some('+') => {
                    self.consume();
                    let right = self.parse_term()?;
                    left = Expr::Add(Box::new(left), Box::new(right));
                }
                Some('-') => {
                    self.consume();
                    let right = self.parse_term()?;
                    left = Expr::Sub(Box::new(left), Box::new(right));
                }
                _ => break,
            }
        }

        Ok(left)
    }

    fn parse_term(&mut self) -> Result<Expr, String> {
        let mut left = self.parse_factor()?;

        loop {
            match self.peek() {
                Some('*') => {
                    self.consume();
                    let right = self.parse_factor()?;
                    left = Expr::Mul(Box::new(left), Box::new(right));
                }
                Some('/') => {
                    self.consume();
                    let right = self.parse_factor()?;
                    left = Expr::Div(Box::new(left), Box::new(right));
                }
                _ => break,
            }
        }

        Ok(left)
    }

    fn parse_factor(&mut self) -> Result<Expr, String> {
        self.skip_whitespace();

        if self.pos >= self.chars.len() {
            return Err("unexpected end of input".to_string());
        }

        let ch = self.chars[self.pos];

        if ch == '(' {
            self.pos += 1; // consume '('
            let expr = self.parse_expr()?;
            self.skip_whitespace();
            if self.pos < self.chars.len() && self.chars[self.pos] == ')' {
                self.pos += 1; // consume ')'
                Ok(expr)
            } else {
                Err("expected closing ')'".to_string())
            }
        } else if ch.is_ascii_digit() || ch == '.' {
            let start = self.pos;
            while self.pos < self.chars.len()
                && (self.chars[self.pos].is_ascii_digit() || self.chars[self.pos] == '.')
            {
                self.pos += 1;
            }
            let num_str: String = self.chars[start..self.pos].iter().collect();
            let n: f64 = num_str
                .parse()
                .map_err(|_| format!("invalid number: {}", num_str))?;
            Ok(Expr::Num(n))
        } else {
            Err(format!("unexpected character: '{}'", ch))
        }
    }
}

fn parse(input: &str) -> Result<Expr, String> {
    let mut parser = Parser::new(input);
    let expr = parser.parse_expr()?;
    parser.skip_whitespace();
    if parser.pos != parser.chars.len() {
        Err(format!(
            "unexpected character at position {}: '{}'",
            parser.pos, parser.chars[parser.pos]
        ))
    } else {
        Ok(expr)
    }
}

fn eval(expr: &Expr) -> f64 {
    match expr {
        Expr::Num(n) => *n,
        Expr::Add(a, b) => eval(a) + eval(b),
        Expr::Sub(a, b) => eval(a) - eval(b),
        Expr::Mul(a, b) => eval(a) * eval(b),
        Expr::Div(a, b) => eval(a) / eval(b),
    }
}

fn eval_str(input: &str) -> Result<f64, String> {
    let expr = parse(input)?;
    Ok(eval(&expr))
}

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
        assert!((result - 14.0).abs() < f64::EPSILON);
    },
}
