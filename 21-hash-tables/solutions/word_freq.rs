/// # Word Frequency Kata -- Solution
///
/// Using std::collections::HashMap for word counting, top-N, and two-sum.

use kata_harness::run_tests;
use std::collections::HashMap;

fn word_frequency(text: &str) -> HashMap<String, usize> {
    let mut freq = HashMap::new();
    for word in text.split_whitespace() {
        let lower = word.to_lowercase();
        *freq.entry(lower).or_insert(0) += 1;
    }
    freq
}

fn most_common(freq: &HashMap<String, usize>, n: usize) -> Vec<(String, usize)> {
    let mut pairs: Vec<(String, usize)> = freq
        .iter()
        .map(|(k, &v)| (k.clone(), v))
        .collect();
    pairs.sort_by(|a, b| b.1.cmp(&a.1));
    pairs.truncate(n);
    pairs
}

fn unique_words(text: &str) -> usize {
    word_frequency(text).len()
}

fn two_sum(numbers: &[i32], target: i32) -> Option<(usize, usize)> {
    let mut seen: HashMap<i32, usize> = HashMap::new();
    for (i, &num) in numbers.iter().enumerate() {
        let complement = target - num;
        if let Some(&j) = seen.get(&complement) {
            return Some((j, i));
        }
        seen.insert(num, i);
    }
    None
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
