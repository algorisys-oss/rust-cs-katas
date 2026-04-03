/// # Math Library Kata
///
/// Practice writing algorithmic functions: recursion, iteration, and number theory.
///
/// ## Functions to implement:
/// - `factorial(n: u64) -> u64` -- n! (0! = 1)
/// - `gcd(a: u64, b: u64) -> u64` -- greatest common divisor (Euclidean algorithm)
/// - `lcm(a: u64, b: u64) -> u64` -- least common multiple (use gcd)
/// - `is_perfect_number(n: u64) -> bool` -- sum of proper divisors == n
/// - `fibonacci(n: u32) -> u64` -- nth Fibonacci number (iterative, 0-indexed: fib(0)=0, fib(1)=1)
///
/// ## Hints:
/// - Euclidean algorithm: gcd(a, b) = gcd(b, a % b), gcd(a, 0) = a
/// - lcm(a, b) = a / gcd(a, b) * b (divide first to avoid overflow)
/// - Perfect numbers: 6 (1+2+3), 28 (1+2+4+7+14), 496
/// - Fibonacci iterative: use two variables and a loop
///
/// ## Tests: 12

use kata_harness::run_tests;

// --- Implement these functions ---

/// Compute n! (factorial). 0! = 1 by definition.
fn factorial(_n: u64) -> u64 {
    // TODO: implement factorial (iterative or recursive)
    todo!()
}

/// Compute the greatest common divisor using the Euclidean algorithm.
fn gcd(_a: u64, _b: u64) -> u64 {
    // TODO: gcd(a, 0) = a; gcd(a, b) = gcd(b, a % b)
    todo!()
}

/// Compute the least common multiple using gcd.
fn lcm(_a: u64, _b: u64) -> u64 {
    // TODO: lcm(a, b) = a / gcd(a, b) * b
    todo!()
}

/// Return true if n is a perfect number (sum of proper divisors equals n).
/// By convention, 0 and 1 are not perfect numbers.
fn is_perfect_number(_n: u64) -> bool {
    // TODO: find all divisors of n from 1 to n/2, sum them, check equality
    todo!()
}

/// Return the nth Fibonacci number (0-indexed).
/// fib(0) = 0, fib(1) = 1, fib(2) = 1, fib(3) = 2, ...
fn fibonacci(_n: u32) -> u64 {
    // TODO: implement iteratively with a loop
    todo!()
}

// --- Tests ---

run_tests! {
    "Math Library",

    "factorial(0) = 1" => {
        assert_eq!(factorial(0), 1);
    },

    "factorial(1) = 1" => {
        assert_eq!(factorial(1), 1);
    },

    "factorial(5) = 120" => {
        assert_eq!(factorial(5), 120);
    },

    "factorial(10) = 3628800" => {
        assert_eq!(factorial(10), 3_628_800);
    },

    "gcd(12, 8) = 4" => {
        assert_eq!(gcd(12, 8), 4);
    },

    "gcd(17, 5) = 1 (coprime)" => {
        assert_eq!(gcd(17, 5), 1);
    },

    "lcm(4, 6) = 12" => {
        assert_eq!(lcm(4, 6), 12);
    },

    "lcm(7, 3) = 21" => {
        assert_eq!(lcm(7, 3), 21);
    },

    "6 is a perfect number" => {
        assert!(is_perfect_number(6));
    },

    "28 is a perfect number" => {
        assert!(is_perfect_number(28));
    },

    "12 is not a perfect number" => {
        assert!(!is_perfect_number(12));
    },

    "fibonacci: fib(0)=0, fib(1)=1, fib(10)=55" => {
        assert_eq!(fibonacci(0), 0);
        assert_eq!(fibonacci(1), 1);
        assert_eq!(fibonacci(10), 55);
    },
}
