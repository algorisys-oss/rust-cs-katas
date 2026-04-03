/// # Word Frequency Kata
///
/// Practice using Rust's std::collections::HashMap for real-world tasks:
/// counting word frequencies, finding common words, and the classic two-sum
/// problem.
///
/// ## Functions to implement:
/// - `word_frequency(text: &str) -> HashMap<String, usize>`
/// - `most_common(freq: &HashMap<String, usize>, n: usize) -> Vec<(String, usize)>`
/// - `unique_words(text: &str) -> usize`
/// - `two_sum(numbers: &[i32], target: i32) -> Option<(usize, usize)>`
///
/// ## Hints:
/// - word_frequency: split on whitespace, convert to lowercase, count with Entry API
/// - most_common: collect into a Vec, sort by count descending, take n
/// - unique_words: use a HashSet or just call word_frequency and get the len
/// - two_sum: for each number, check if (target - number) is already in a HashMap
///   that maps value -> index
///
/// ## Tests: 10

use kata_harness::run_tests;
use std::collections::HashMap;

/// Count the frequency of each word in the text.
/// Words are split on whitespace and converted to lowercase.
fn word_frequency(_text: &str) -> HashMap<String, usize> {
    // TODO: split on whitespace, lowercase each word, count with Entry API
    todo!()
}

/// Return the top `n` most common words, sorted by frequency (descending).
/// If two words have the same frequency, their relative order doesn't matter.
fn most_common(_freq: &HashMap<String, usize>, _n: usize) -> Vec<(String, usize)> {
    // TODO: collect into Vec, sort by count descending, truncate to n
    todo!()
}

/// Count the number of unique words in the text.
/// Words are split on whitespace and converted to lowercase.
fn unique_words(_text: &str) -> usize {
    // TODO: use word_frequency or a HashSet
    todo!()
}

/// Classic two-sum: find two indices whose values add up to target.
/// Returns the pair (i, j) where i < j, or None if no solution exists.
fn two_sum(_numbers: &[i32], _target: i32) -> Option<(usize, usize)> {
    // TODO: iterate through numbers, use a HashMap to store value -> index
    // For each number, check if (target - number) is already in the map
    todo!()
}

// --- Tests ---

run_tests! {
    "Word Frequency",

    "word_frequency basic" => {
        let freq = word_frequency("the cat sat on the mat");
        assert_eq!(freq.get("the"), Some(&2));
        assert_eq!(freq.get("cat"), Some(&1));
        assert_eq!(freq.get("sat"), Some(&1));
    },

    "word_frequency case insensitive" => {
        let freq = word_frequency("Hello hello HELLO");
        assert_eq!(freq.get("hello"), Some(&3));
        assert_eq!(freq.len(), 1);
    },

    "word_frequency empty string" => {
        let freq = word_frequency("");
        assert!(freq.is_empty());
    },

    "most_common top 2" => {
        let freq = word_frequency("a b a c a b");
        let top = most_common(&freq, 2);
        assert_eq!(top.len(), 2);
        assert_eq!(top[0].0, "a");
        assert_eq!(top[0].1, 3);
        assert_eq!(top[1].0, "b");
        assert_eq!(top[1].1, 2);
    },

    "most_common n larger than map" => {
        let freq = word_frequency("one two");
        let top = most_common(&freq, 10);
        assert_eq!(top.len(), 2);
    },

    "unique_words counts distinct words" => {
        assert_eq!(unique_words("the cat sat on the mat"), 5);
    },

    "unique_words case insensitive" => {
        assert_eq!(unique_words("Rust rust RUST"), 1);
    },

    "two_sum finds pair" => {
        let result = two_sum(&[2, 7, 11, 15], 9);
        assert_eq!(result, Some((0, 1)));
    },

    "two_sum returns None when no pair" => {
        let result = two_sum(&[1, 2, 3], 10);
        assert_eq!(result, None);
    },

    "two_sum with negative numbers" => {
        let result = two_sum(&[3, -1, 4, 7], 3);
        assert_eq!(result, Some((1, 2)));
    },
}
