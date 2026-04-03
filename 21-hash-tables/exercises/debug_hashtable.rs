/// # Debug Hash Table Kata
///
/// Each function below has a bug. Your job is to find and fix it.
/// Use the failing tests and the bug hints to guide you.
///
/// Debugging strategies:
/// - Read the test expectations carefully
/// - Add println!() to trace values (run with `-- --nocapture`)
/// - Think about edge cases and off-by-one errors
///
/// Functions to fix:
/// - count_chars: count character frequencies (wrong: doesn't lowercase)
/// - group_anagrams: group words that are anagrams (wrong: sorting logic)
/// - first_unique_char: find first non-repeating char (wrong: iteration order)
/// - has_duplicates: check for duplicate values (wrong: comparison logic)
///
/// Run:  cargo run --bin ex-debug-hashtable -p kata-21-hash-tables
/// Tests: 8

use kata_harness::run_tests;
use std::collections::HashMap;

// -- Function 1 ---------------------------------------------------------------
/// Count the frequency of each character in a string (case-insensitive).
/// Returns a HashMap from lowercase char to count.
///
/// BUG HINT: The characters are not being lowercased before counting.
// TODO: Fix so that counting is case-insensitive.

fn count_chars(s: &str) -> HashMap<char, usize> {
    let mut counts = HashMap::new();
    for ch in s.chars() {
        // BUG: should lowercase the character first
        *counts.entry(ch).or_insert(0) += 1;
    }
    counts
}

// -- Function 2 ---------------------------------------------------------------
/// Group words that are anagrams of each other.
/// Two words are anagrams if they contain the same characters in any order.
///
/// BUG HINT: The key generation for anagram grouping has a mistake.
// TODO: Fix the anagram key so that anagrams map to the same key.

fn group_anagrams(words: &[&str]) -> Vec<Vec<String>> {
    let mut groups: HashMap<String, Vec<String>> = HashMap::new();
    for &word in words {
        let lower = word.to_lowercase();
        // BUG: using the word directly as key instead of sorting its characters
        let key = lower.clone();
        groups.entry(key).or_insert_with(Vec::new).push(lower);
    }
    let mut result: Vec<Vec<String>> = groups.into_values().collect();
    for group in &mut result {
        group.sort();
    }
    result.sort_by(|a, b| a[0].cmp(&b[0]));
    result
}

// -- Function 3 ---------------------------------------------------------------
/// Find the first character in the string that appears exactly once.
/// Returns None if all characters repeat.
///
/// BUG HINT: The function iterates over the HashMap instead of the original
/// string, so the order is wrong.
// TODO: Fix so we return the *first* unique character by string position.

fn first_unique_char(s: &str) -> Option<char> {
    let mut counts = HashMap::new();
    for ch in s.chars() {
        *counts.entry(ch).or_insert(0) += 1;
    }
    // BUG: iterating over HashMap (unordered) instead of the original string
    for (&ch, &count) in &counts {
        if count == 1 {
            return Some(ch);
        }
    }
    None
}

// -- Function 4 ---------------------------------------------------------------
/// Check if a slice contains any duplicate values.
///
/// BUG HINT: The set insertion check is inverted.
// TODO: Fix the duplicate detection logic.

fn has_duplicates(values: &[i32]) -> bool {
    let mut seen = std::collections::HashSet::new();
    for &val in values {
        // BUG: insert returns true if the value was NEW (not already present)
        // This logic is inverted
        if seen.insert(val) {
            return true; // BUG: this fires on the first insert, not on duplicates
        }
    }
    false
}

// --- Tests ---

run_tests! {
    "Debug Hash Table",

    "count_chars case insensitive" => {
        let counts = count_chars("AaBb");
        assert_eq!(counts.get(&'a'), Some(&2));
        assert_eq!(counts.get(&'b'), Some(&2));
        assert_eq!(counts.len(), 2);
    },

    "count_chars basic" => {
        let counts = count_chars("hello");
        assert_eq!(counts.get(&'l'), Some(&2));
        assert_eq!(counts.get(&'h'), Some(&1));
    },

    "group_anagrams groups correctly" => {
        let groups = group_anagrams(&["eat", "tea", "tan", "ate", "nat", "bat"]);
        // Should produce 3 groups: [ate, eat, tea], [nat, tan], [bat]
        assert_eq!(groups.len(), 3);
        assert_eq!(groups[0], vec!["ate", "eat", "tea"]);
        assert_eq!(groups[1], vec!["bat"]);
        assert_eq!(groups[2], vec!["nat", "tan"]);
    },

    "group_anagrams single words" => {
        let groups = group_anagrams(&["abc", "def"]);
        assert_eq!(groups.len(), 2);
    },

    "first_unique_char finds first" => {
        // In "abacdc", 'b' is the first char that appears exactly once
        assert_eq!(first_unique_char("abacdc"), Some('b'));
    },

    "first_unique_char all repeating" => {
        assert_eq!(first_unique_char("aabb"), None);
    },

    "has_duplicates detects duplicates" => {
        assert!(has_duplicates(&[1, 2, 3, 2]));
    },

    "has_duplicates no duplicates" => {
        assert!(!has_duplicates(&[1, 2, 3, 4]));
    },
}
