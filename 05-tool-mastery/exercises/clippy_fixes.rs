//! # Kata: Clippy Fixes
//!
//! Each function below works correctly but is non-idiomatic.
//! Clippy would flag every one of them.
//!
//! Your job: rewrite each function so that `cargo clippy` is happy.
//! The tests already pass — your goal is to make the code *idiomatic*,
//! not to change the behavior.
//!
//! Run:  cargo run --bin ex-clippy-fixes -p kata-05-tool-mastery
//! Lint: cargo clippy -p kata-05-tool-mastery

use kata_harness::run_tests;

// ── Function 1 ──────────────────────────────────────────────────────────────
// Clippy lint: needless_return
// The `return` keyword is unnecessary at the end of a function.
// TODO: Remove the explicit `return` and use an expression instead.

fn needless_return_example(x: i32) -> i32 {
    return x * 2;
}

// ── Function 2 ──────────────────────────────────────────────────────────────
// Clippy lint: manual_map
// This manually reimplements what `.map()` does on Option.
// TODO: Replace the match with `.map()`.

fn manual_map_example(opt: Option<i32>) -> Option<String> {
    match opt {
        Some(x) => Some(x.to_string()),
        None => None,
    }
}

// ── Function 3 ──────────────────────────────────────────────────────────────
// Clippy lint: redundant_clone
// The `.to_string()` already creates a new String — no need to clone it.
// TODO: Remove the unnecessary `.clone()`.

fn redundant_clone_example(s: &str) -> String {
    let result = s.to_string();
    result.clone()
}

// ── Function 4 ──────────────────────────────────────────────────────────────
// Clippy lint: search_is_some (or manual contains check)
// Using `.iter().find()` to check existence is what `.contains()` does.
// TODO: Replace with `.contains()`.

fn inefficient_search(haystack: &[i32], needle: i32) -> bool {
    haystack.iter().find(|&&x| x == needle).is_some()
}

// ── Function 5 ──────────────────────────────────────────────────────────────
// Clippy lint: string concatenation in a loop
// Using `+=` in a loop creates many intermediate Strings.
// TODO: Use `.join()` instead.

fn better_string_building(words: &[&str]) -> String {
    let mut result = String::new();
    for (i, word) in words.iter().enumerate() {
        if i > 0 {
            result += " ";
        }
        result += word;
    }
    result
}

// ── Tests ───────────────────────────────────────────────────────────────────

run_tests! {
    "Kata 05a: Clippy Fixes",

    "needless_return_example(5) == 10" => {
        assert_eq!(needless_return_example(5), 10);
    },
    "needless_return_example(0) == 0" => {
        assert_eq!(needless_return_example(0), 0);
    },
    "manual_map_example(Some(42)) == Some(\"42\")" => {
        assert_eq!(manual_map_example(Some(42)), Some("42".to_string()));
    },
    "manual_map_example(None) == None" => {
        assert_eq!(manual_map_example(None), None::<String>);
    },
    "redundant_clone_example(\"hello\") == \"hello\"" => {
        assert_eq!(redundant_clone_example("hello"), "hello".to_string());
    },
    "redundant_clone_example(\"\") == \"\"" => {
        assert_eq!(redundant_clone_example(""), "".to_string());
    },
    "inefficient_search finds existing element" => {
        assert!(inefficient_search(&[1, 2, 3, 4, 5], 3));
    },
    "inefficient_search returns false for missing element" => {
        assert!(!inefficient_search(&[1, 2, 3], 99));
    },
    "better_string_building joins words" => {
        assert_eq!(better_string_building(&["hello", "world"]), "hello world");
    },
    "better_string_building handles empty slice" => {
        assert_eq!(better_string_building(&[]), "");
    },
}
