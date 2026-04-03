/// # Character Counting Kata -- Solution
///
/// Character classification and frequency analysis.

use kata_harness::run_tests;
use std::collections::HashMap;

fn count_chars_by_type(s: &str) -> (usize, usize, usize, usize) {
    let mut letters = 0;
    let mut digits = 0;
    let mut whitespace = 0;
    let mut other = 0;

    for c in s.chars() {
        if c.is_alphabetic() {
            letters += 1;
        } else if c.is_ascii_digit() {
            digits += 1;
        } else if c.is_whitespace() {
            whitespace += 1;
        } else {
            other += 1;
        }
    }

    (letters, digits, whitespace, other)
}

fn most_frequent_char(s: &str) -> Option<char> {
    if s.is_empty() {
        return None;
    }

    let mut counts: HashMap<char, usize> = HashMap::new();
    let mut first_seen: HashMap<char, usize> = HashMap::new();

    for (i, c) in s.chars().enumerate() {
        *counts.entry(c).or_insert(0) += 1;
        first_seen.entry(c).or_insert(i);
    }

    counts
        .into_iter()
        .max_by(|(a_char, a_count), (b_char, b_count)| {
            a_count
                .cmp(b_count)
                .then_with(|| first_seen[b_char].cmp(&first_seen[a_char]))
        })
        .map(|(c, _)| c)
}

run_tests! {
    "Character Counting",

    "count empty string" => {
        assert_eq!(count_chars_by_type(""), (0, 0, 0, 0));
    },

    "count pure letters" => {
        assert_eq!(count_chars_by_type("hello"), (5, 0, 0, 0));
    },

    "count mixed ASCII" => {
        let (letters, digits, whitespace, other) = count_chars_by_type("Hello, World! 123");
        assert_eq!(letters, 10);
        assert_eq!(digits, 3);
        assert_eq!(whitespace, 2);
        assert_eq!(other, 2);
    },

    "count with unicode letters" => {
        let (letters, digits, whitespace, other) = count_chars_by_type("\u{00E9}\u{00E8}\u{00EA}");
        assert_eq!(letters, 3);
        assert_eq!(digits, 0);
        assert_eq!(whitespace, 0);
        assert_eq!(other, 0);
    },

    "count digits and symbols" => {
        let (letters, digits, whitespace, other) = count_chars_by_type("3.14 + 2.71");
        assert_eq!(letters, 0);
        assert_eq!(digits, 6);
        assert_eq!(whitespace, 2);
        assert_eq!(other, 3);
    },

    "most frequent char simple" => {
        assert_eq!(most_frequent_char("aabbbcc"), Some('b'));
    },

    "most frequent char empty" => {
        assert_eq!(most_frequent_char(""), None);
    },

    "most frequent char tie goes to first" => {
        assert_eq!(most_frequent_char("abab"), Some('a'));
    },
}
