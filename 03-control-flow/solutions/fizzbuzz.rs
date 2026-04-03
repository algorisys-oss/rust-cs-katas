//! # FizzBuzz — Solution
//!
//! Demonstrates if/else chains, modulo arithmetic, iterators, and string building.

use kata_harness::run_tests;

/// Returns the FizzBuzz result for a single number.
fn fizzbuzz(n: u32) -> String {
    match (n % 3, n % 5) {
        (0, 0) => "FizzBuzz".to_string(),
        (0, _) => "Fizz".to_string(),
        (_, 0) => "Buzz".to_string(),
        _ => n.to_string(),
    }
}

/// Returns FizzBuzz results for every number in [start, end] inclusive.
fn fizzbuzz_range(start: u32, end: u32) -> Vec<String> {
    (start..=end).map(fizzbuzz).collect()
}

/// FizzBuzz with custom divisor-word pairs.
fn fizzbuzz_custom(n: u32, rules: &[(u32, &str)]) -> String {
    let mut result = String::new();
    for &(divisor, word) in rules {
        if n % divisor == 0 {
            result.push_str(word);
        }
    }
    if result.is_empty() {
        n.to_string()
    } else {
        result
    }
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
