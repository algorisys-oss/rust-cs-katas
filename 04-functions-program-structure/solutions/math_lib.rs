/// # Math Library Kata -- Solution
///
/// Demonstrates algorithmic functions with recursion, iteration, and number theory.

use kata_harness::run_tests;

/// Compute n! (factorial). 0! = 1 by definition.
fn factorial(n: u64) -> u64 {
    let mut result = 1u64;
    for i in 2..=n {
        result *= i;
    }
    result
}

/// Compute the greatest common divisor using the Euclidean algorithm.
fn gcd(mut a: u64, mut b: u64) -> u64 {
    while b != 0 {
        let temp = b;
        b = a % b;
        a = temp;
    }
    a
}

/// Compute the least common multiple using gcd.
/// Divide first to avoid overflow: lcm = a / gcd * b
fn lcm(a: u64, b: u64) -> u64 {
    if a == 0 || b == 0 {
        return 0;
    }
    a / gcd(a, b) * b
}

/// Return true if n is a perfect number (sum of proper divisors equals n).
fn is_perfect_number(n: u64) -> bool {
    if n < 2 {
        return false;
    }
    let mut sum = 1u64;
    let mut i = 2;
    while i * i <= n {
        if n % i == 0 {
            sum += i;
            if i != n / i {
                sum += n / i;
            }
        }
        i += 1;
    }
    sum == n
}

/// Return the nth Fibonacci number (0-indexed).
fn fibonacci(n: u32) -> u64 {
    if n == 0 {
        return 0;
    }
    let mut prev = 0u64;
    let mut curr = 1u64;
    for _ in 2..=n {
        let next = prev + curr;
        prev = curr;
        curr = next;
    }
    curr
}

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
