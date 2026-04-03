//! # Prime Checker
//!
//! Practice loops, break, and algorithmic thinking with prime numbers.
//!
//! ## Functions to implement
//!
//! - `is_prime(n: u32) -> bool` — returns true if n is prime.
//!   0 and 1 are not prime. 2 is prime.
//!
//! - `primes_up_to(n: u32) -> Vec<u32>` — returns all primes <= n.
//!
//! - `prime_factors(n: u32) -> Vec<u32>` — returns the prime factorization
//!   of n in ascending order. Example: 12 -> [2, 2, 3].
//!   For n <= 1, return an empty vec.
//!
//! - `nth_prime(n: usize) -> u32` — returns the nth prime (1-indexed).
//!   nth_prime(1) = 2, nth_prime(2) = 3, nth_prime(3) = 5, etc.
//!
//! ## Hints
//! - For is_prime: only need to check divisors up to sqrt(n)
//! - For primes_up_to: either use is_prime in a loop or implement a sieve
//! - For prime_factors: repeatedly divide by the smallest factor
//! - For nth_prime: count primes until you reach the nth one
//!
//! ## Tests: 12

use kata_harness::run_tests;

/// Returns true if n is a prime number.
fn is_prime(n: u32) -> bool {
    // TODO: Handle 0, 1, 2 as special cases.
    //       For n >= 3, check if any number from 2 to sqrt(n) divides n.
    todo!()
}

/// Returns all prime numbers less than or equal to n.
fn primes_up_to(n: u32) -> Vec<u32> {
    // TODO: Collect all primes from 2 to n.
    //       You can use is_prime() or implement a sieve.
    todo!()
}

/// Returns the prime factorization of n in ascending order.
///
/// Example: prime_factors(12) -> [2, 2, 3]
/// For n <= 1, returns an empty vec.
fn prime_factors(n: u32) -> Vec<u32> {
    // TODO: Start with the smallest possible factor (2).
    //       While n is divisible by that factor, push it and divide.
    //       Then move to the next factor.
    todo!()
}

/// Returns the nth prime number (1-indexed).
///
/// nth_prime(1) = 2, nth_prime(2) = 3, etc.
fn nth_prime(n: usize) -> u32 {
    // TODO: Count primes starting from 2 until you've found n of them.
    todo!()
}

run_tests! {
    "Prime Checker",

    "is_prime: 0 and 1 are not prime" => {
        assert!(!is_prime(0));
        assert!(!is_prime(1));
    },
    "is_prime: 2 is prime" => {
        assert!(is_prime(2));
    },
    "is_prime: 3 is prime" => {
        assert!(is_prime(3));
    },
    "is_prime: 4 is not prime" => {
        assert!(!is_prime(4));
    },
    "is_prime: 17 is prime, 18 is not" => {
        assert!(is_prime(17));
        assert!(!is_prime(18));
    },
    "primes_up_to: 10" => {
        assert_eq!(primes_up_to(10), vec![2, 3, 5, 7]);
    },
    "primes_up_to: 20" => {
        assert_eq!(primes_up_to(20), vec![2, 3, 5, 7, 11, 13, 17, 19]);
    },
    "prime_factors: 12 = 2 * 2 * 3" => {
        assert_eq!(prime_factors(12), vec![2, 2, 3]);
    },
    "prime_factors: 1 = empty" => {
        assert_eq!(prime_factors(1), Vec::<u32>::new());
    },
    "prime_factors: 30 = 2 * 3 * 5" => {
        assert_eq!(prime_factors(30), vec![2, 3, 5]);
    },
    "nth_prime: 1st prime is 2" => {
        assert_eq!(nth_prime(1), 2);
    },
    "nth_prime: 6th prime is 13" => {
        assert_eq!(nth_prime(6), 13);
    },
}
