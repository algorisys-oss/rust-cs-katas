/// # Expression Evaluation Kata -- Solution
///
/// Postfix evaluator, Shunting-yard infix-to-postfix, and full infix evaluator.

use kata_harness::run_tests;

/// Return the precedence of an operator. Higher = binds tighter.
fn precedence(op: &str) -> u8 {
    match op {
        "+" | "-" => 1,
        "*" | "/" => 2,
        _ => 0,
    }
}

/// Check if a token is an operator.
fn is_operator(token: &str) -> bool {
    matches!(token, "+" | "-" | "*" | "/")
}

/// Evaluate a postfix (Reverse Polish Notation) expression.
fn eval_postfix(expr: &str) -> Result<f64, String> {
    let mut stack: Vec<f64> = Vec::new();

    for token in expr.split_whitespace() {
        if is_operator(token) {
            let b = stack.pop().ok_or("not enough operands")?;
            let a = stack.pop().ok_or("not enough operands")?;
            let result = match token {
                "+" => a + b,
                "-" => a - b,
                "*" => a * b,
                "/" => {
                    if b == 0.0 {
                        return Err("division by zero".to_string());
                    }
                    a / b
                }
                _ => return Err(format!("unknown operator: {}", token)),
            };
            stack.push(result);
        } else {
            let num: f64 = token
                .parse()
                .map_err(|_| format!("invalid token: {}", token))?;
            stack.push(num);
        }
    }

    if stack.len() == 1 {
        Ok(stack[0])
    } else {
        Err("invalid expression".to_string())
    }
}

/// Convert an infix expression to postfix using the Shunting-yard algorithm.
fn infix_to_postfix(expr: &str) -> String {
    let mut output: Vec<String> = Vec::new();
    let mut op_stack: Vec<String> = Vec::new();

    for token in expr.split_whitespace() {
        if is_operator(token) {
            // Pop operators with >= precedence to output
            while let Some(top) = op_stack.last() {
                if top == "(" {
                    break;
                }
                if is_operator(top) && precedence(top) >= precedence(token) {
                    output.push(op_stack.pop().unwrap());
                } else {
                    break;
                }
            }
            op_stack.push(token.to_string());
        } else if token == "(" {
            op_stack.push(token.to_string());
        } else if token == ")" {
            // Pop until we find the matching '('
            while let Some(top) = op_stack.pop() {
                if top == "(" {
                    break;
                }
                output.push(top);
            }
        } else {
            // It's a number -- add to output
            output.push(token.to_string());
        }
    }

    // Pop remaining operators
    while let Some(op) = op_stack.pop() {
        output.push(op);
    }

    output.join(" ")
}

/// Evaluate an infix expression by converting to postfix, then evaluating.
fn eval_infix(expr: &str) -> Result<f64, String> {
    let postfix = infix_to_postfix(expr);
    eval_postfix(&postfix)
}

run_tests! {
    "Expression Evaluation",

    "eval_postfix: simple addition" => {
        assert_eq!(eval_postfix("3 4 +").unwrap(), 7.0);
    },

    "eval_postfix: multiple operations" => {
        assert_eq!(eval_postfix("3 4 + 2 *").unwrap(), 14.0);
        assert_eq!(eval_postfix("5 1 2 + 4 * + 3 -").unwrap(), 14.0);
    },

    "eval_postfix: subtraction and division" => {
        assert_eq!(eval_postfix("10 3 -").unwrap(), 7.0);
        assert_eq!(eval_postfix("20 4 /").unwrap(), 5.0);
    },

    "eval_postfix: division by zero" => {
        assert!(eval_postfix("5 0 /").is_err());
    },

    "eval_postfix: single number" => {
        assert_eq!(eval_postfix("42").unwrap(), 42.0);
    },

    "infix_to_postfix: simple" => {
        assert_eq!(infix_to_postfix("3 + 4"), "3 4 +");
    },

    "infix_to_postfix: respects precedence" => {
        assert_eq!(infix_to_postfix("3 + 4 * 2"), "3 4 2 * +");
        assert_eq!(infix_to_postfix("2 * 3 + 4"), "2 3 * 4 +");
    },

    "infix_to_postfix: parentheses override precedence" => {
        assert_eq!(infix_to_postfix("( 3 + 4 ) * 2"), "3 4 + 2 *");
    },

    "eval_infix: full evaluation" => {
        assert!((eval_infix("3 + 4 * 2").unwrap() - 11.0).abs() < f64::EPSILON);
        assert!((eval_infix("( 3 + 4 ) * 2").unwrap() - 14.0).abs() < f64::EPSILON);
        assert!((eval_infix("10 - 2 * 3").unwrap() - 4.0).abs() < f64::EPSILON);
    },

    "eval_infix: complex expression" => {
        assert!((eval_infix("( 1 + 2 ) * ( 3 + 4 )").unwrap() - 21.0).abs() < f64::EPSILON);
        assert!((eval_infix("2 + 3 * 4 - 1").unwrap() - 13.0).abs() < f64::EPSILON);
    },
}
