//! # Kata: Clippy Fixes — Solutions
//!
//! Each function is the idiomatic version that clippy approves of.
//!
//! Run:  cargo run --bin sol-clippy-fixes -p kata-05-tool-mastery
//! Lint: cargo clippy -p kata-05-tool-mastery

use kata_harness::run_tests;

// ── Function 1 ──────────────────────────────────────────────────────────────
// Fixed: removed needless `return` — the last expression is the return value.

fn needless_return_example(x: i32) -> i32 {
    x * 2
}

// ── Function 2 ──────────────────────────────────────────────────────────────
// Fixed: replaced manual match with `.map()`.

fn manual_map_example(opt: Option<i32>) -> Option<String> {
    opt.map(|x| x.to_string())
}

// ── Function 3 ──────────────────────────────────────────────────────────────
// Fixed: removed redundant `.clone()` — `to_string()` already returns owned.

fn redundant_clone_example(s: &str) -> String {
    s.to_string()
}

// ── Function 4 ──────────────────────────────────────────────────────────────
// Fixed: replaced `.iter().find().is_some()` with `.contains()`.

fn inefficient_search(haystack: &[i32], needle: i32) -> bool {
    haystack.contains(&needle)
}

// ── Function 5 ──────────────────────────────────────────────────────────────
// Fixed: replaced manual loop concatenation with `.join()`.

fn better_string_building(words: &[&str]) -> String {
    words.join(" ")
}

// ── Tests ───────────────────────────────────────────────────────────────────

run_tests! {
    "Kata 05a: Clippy Fixes (Solutions)",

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
