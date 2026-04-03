//! # FizzBuzz
//!
//! The classic programming exercise, with a twist.
//!
//! ## Functions to implement
//!
//! - `fizzbuzz(n: u32) -> String` — returns "Fizz" if divisible by 3,
//!   "Buzz" if divisible by 5, "FizzBuzz" if both, or the number as a string.
//!
//! - `fizzbuzz_range(start: u32, end: u32) -> Vec<String>` — returns fizzbuzz
//!   results for every number in [start, end] inclusive.
//!
//! - `fizzbuzz_custom(n: u32, rules: &[(u32, &str)]) -> String` — like fizzbuzz
//!   but with custom divisor-word pairs. Check divisors in order, concatenate
//!   matching words. If no rule matches, return the number as a string.
//!
//! ## Hints
//! - Use `%` (modulo) to check divisibility
//! - Check the "both" case first in standard fizzbuzz, or build the string
//! - `n.to_string()` converts a number to a String
//! - For custom rules, iterate the slice and build up a result string
//!
//! ## Tests: 10

use kata_harness::run_tests;

/// Returns the FizzBuzz result for a single number.
fn fizzbuzz(n: u32) -> String {
    // TODO: Return "FizzBuzz" if divisible by both 3 and 5,
    //       "Fizz" if divisible by 3,
    //       "Buzz" if divisible by 5,
    //       otherwise the number as a string.
    todo!()
}

/// Returns FizzBuzz results for every number in [start, end] inclusive.
fn fizzbuzz_range(start: u32, end: u32) -> Vec<String> {
    // TODO: Use a for loop or iterator over start..=end
    //       collecting fizzbuzz results.
    todo!()
}

/// FizzBuzz with custom divisor-word pairs.
///
/// For each divisor-word pair in `rules` (checked in order), if `n` is
/// divisible by the divisor, append the word to the result. If no rules
/// matched, return the number as a string.
fn fizzbuzz_custom(n: u32, rules: &[(u32, &str)]) -> String {
    // TODO: Iterate over rules, build a result string.
    //       If the result is empty after checking all rules, return n.to_string().
    todo!()
}

run_tests! {
    "FizzBuzz",

    "fizzbuzz: 1 -> '1'" => {
        assert_eq!(fizzbuzz(1), "1");
    },
    "fizzbuzz: 3 -> 'Fizz'" => {
        assert_eq!(fizzbuzz(3), "Fizz");
    },
    "fizzbuzz: 5 -> 'Buzz'" => {
        assert_eq!(fizzbuzz(5), "Buzz");
    },
    "fizzbuzz: 15 -> 'FizzBuzz'" => {
        assert_eq!(fizzbuzz(15), "FizzBuzz");
    },
    "fizzbuzz: 7 -> '7'" => {
        assert_eq!(fizzbuzz(7), "7");
    },
    "fizzbuzz_range: 1 to 5" => {
        let result = fizzbuzz_range(1, 5);
        assert_eq!(result, vec!["1", "2", "Fizz", "4", "Buzz"]);
    },
    "fizzbuzz_range: 14 to 16" => {
        let result = fizzbuzz_range(14, 16);
        assert_eq!(result, vec!["14", "FizzBuzz", "16"]);
    },
    "fizzbuzz_custom: divisible by 2 -> 'Foo'" => {
        let rules: Vec<(u32, &str)> = vec![(2, "Foo"), (7, "Bar")];
        assert_eq!(fizzbuzz_custom(4, &rules), "Foo");
    },
    "fizzbuzz_custom: divisible by both 2 and 7 -> 'FooBar'" => {
        let rules: Vec<(u32, &str)> = vec![(2, "Foo"), (7, "Bar")];
        assert_eq!(fizzbuzz_custom(14, &rules), "FooBar");
    },
    "fizzbuzz_custom: no match -> number string" => {
        let rules: Vec<(u32, &str)> = vec![(2, "Foo"), (7, "Bar")];
        assert_eq!(fizzbuzz_custom(9, &rules), "9");
    },
}
