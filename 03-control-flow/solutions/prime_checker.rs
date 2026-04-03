//! # Prime Checker — Solution
//!
//! Demonstrates loops, break, sqrt optimization, and algorithmic thinking.

use kata_harness::run_tests;

/// Returns true if n is a prime number.
fn is_prime(n: u32) -> bool {
    if n < 2 {
        return false;
    }
    if n == 2 {
        return true;
    }
    if n % 2 == 0 {
        return false;
    }
    let mut i = 3;
    while i * i <= n {
        if n % i == 0 {
            return false;
        }
        i += 2;
    }
    true
}

/// Returns all prime numbers less than or equal to n.
fn primes_up_to(n: u32) -> Vec<u32> {
    (2..=n).filter(|&x| is_prime(x)).collect()
}

/// Returns the prime factorization of n in ascending order.
fn prime_factors(n: u32) -> Vec<u32> {
    if n <= 1 {
        return Vec::new();
    }
    let mut factors = Vec::new();
    let mut remaining = n;
    let mut divisor = 2;
    while remaining > 1 {
        while remaining % divisor == 0 {
            factors.push(divisor);
            remaining /= divisor;
        }
        divisor += 1;
    }
    factors
}

/// Returns the nth prime number (1-indexed).
fn nth_prime(n: usize) -> u32 {
    let mut count = 0;
    let mut candidate = 1;
    loop {
        candidate += 1;
        if is_prime(candidate) {
            count += 1;
            if count == n {
                return candidate;
            }
        }
    }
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
