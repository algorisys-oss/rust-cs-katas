/// # Expression Evaluation Kata
///
/// Use stacks to evaluate mathematical expressions. This is one of the most
/// classic applications of stacks in computer science.
///
/// ## Functions to implement:
/// - `fn eval_postfix(expr: &str) -> Result<f64, String>` -- evaluate postfix expression
/// - `fn infix_to_postfix(expr: &str) -> String` -- Shunting-yard algorithm
/// - `fn eval_infix(expr: &str) -> Result<f64, String>` -- combine both
///
/// ## Postfix evaluation algorithm:
/// For each token in the expression (split by spaces):
///   - If it's a number, push it onto the stack
///   - If it's an operator (+, -, *, /), pop two operands, apply, push result
/// At the end, the stack should have exactly one value: the result.
///
/// ## Shunting-yard algorithm (infix to postfix):
/// Use an output queue and an operator stack.
/// For each token:
///   - Number: add to output
///   - Operator: pop operators with >= precedence to output, then push this operator
///   - '(': push to operator stack
///   - ')': pop operators to output until '(' is found
/// At the end, pop remaining operators to output.
///
/// ## Hints:
/// - Operator precedence: + and - are 1, * and / are 2
/// - For eval_postfix, be careful: "a b -" means a - b (first popped is b, second is a)
/// - Handle division by zero with an Err
///
/// ## Tests: 10

use kata_harness::run_tests;

/// Evaluate a postfix (Reverse Polish Notation) expression.
/// Tokens are separated by spaces. Supports +, -, *, /.
/// Examples: "3 4 +" -> Ok(7.0), "3 4 + 2 *" -> Ok(14.0)
fn eval_postfix(_expr: &str) -> Result<f64, String> {
    // TODO: split by spaces, for each token:
    //   - if number: parse and push to stack
    //   - if operator: pop two values, compute, push result
    // Return the single remaining value, or Err if invalid
    todo!()
}

/// Convert an infix expression to postfix using the Shunting-yard algorithm.
/// Tokens are separated by spaces. Supports +, -, *, /, (, ).
/// Example: "3 + 4 * 2" -> "3 4 2 * +"
fn infix_to_postfix(_expr: &str) -> String {
    // TODO: implement Shunting-yard algorithm
    // Use a Vec<String> for output and a Vec<String> for operator stack
    // Return output tokens joined by spaces
    todo!()
}

/// Evaluate an infix expression by converting to postfix, then evaluating.
/// Example: "3 + 4 * 2" -> Ok(11.0)
fn eval_infix(_expr: &str) -> Result<f64, String> {
    // TODO: convert to postfix, then evaluate
    todo!()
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
