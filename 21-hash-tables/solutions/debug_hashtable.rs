/// # Debug Hash Table Kata -- Solution
///
/// All bugs have been fixed.

use kata_harness::run_tests;
use std::collections::HashMap;

// -- Function 1 (FIXED: lowercase characters before counting) -----------------

fn count_chars(s: &str) -> HashMap<char, usize> {
    let mut counts = HashMap::new();
    for ch in s.chars() {
        for lower in ch.to_lowercase() {
            *counts.entry(lower).or_insert(0) += 1;
        }
    }
    counts
}

// -- Function 2 (FIXED: sort characters to create anagram key) ----------------

fn group_anagrams(words: &[&str]) -> Vec<Vec<String>> {
    let mut groups: HashMap<String, Vec<String>> = HashMap::new();
    for &word in words {
        let lower = word.to_lowercase();
        let mut chars: Vec<char> = lower.chars().collect();
        chars.sort();
        let key: String = chars.into_iter().collect();
        groups.entry(key).or_insert_with(Vec::new).push(lower);
    }
    let mut result: Vec<Vec<String>> = groups.into_values().collect();
    for group in &mut result {
        group.sort();
    }
    result.sort_by(|a, b| a[0].cmp(&b[0]));
    result
}

// -- Function 3 (FIXED: iterate original string, not HashMap) -----------------

fn first_unique_char(s: &str) -> Option<char> {
    let mut counts = HashMap::new();
    for ch in s.chars() {
        *counts.entry(ch).or_insert(0) += 1;
    }
    // Iterate the original string to preserve order
    for ch in s.chars() {
        if counts.get(&ch) == Some(&1) {
            return Some(ch);
        }
    }
    None
}

// -- Function 4 (FIXED: insert returns false when value already existed) ------

fn has_duplicates(values: &[i32]) -> bool {
    let mut seen = std::collections::HashSet::new();
    for &val in values {
        // insert returns false if the value was already in the set
        if !seen.insert(val) {
            return true;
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
