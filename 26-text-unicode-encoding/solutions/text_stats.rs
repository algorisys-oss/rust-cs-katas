/// # Text Statistics Kata -- Solution
///
/// Word counting, sentence counting, and text analysis.

use kata_harness::run_tests;

fn word_count(s: &str) -> usize {
    s.split_whitespace().count()
}

fn sentence_count(s: &str) -> usize {
    s.chars().filter(|&c| c == '.' || c == '!' || c == '?').count()
}

fn average_word_length(s: &str) -> f64 {
    let words: Vec<&str> = s.split_whitespace().collect();
    if words.is_empty() {
        return 0.0;
    }
    let total_chars: usize = words.iter().map(|w| w.len()).sum();
    total_chars as f64 / words.len() as f64
}

fn longest_word(s: &str) -> &str {
    let mut longest = "";
    for word in s.split_whitespace() {
        if word.len() > longest.len() {
            longest = word;
        }
    }
    longest
}

run_tests! {
    "Text Statistics",

    "word count basic" => {
        assert_eq!(word_count("hello world"), 2);
        assert_eq!(word_count("one"), 1);
        assert_eq!(word_count(""), 0);
    },

    "word count with extra whitespace" => {
        assert_eq!(word_count("  hello   world  "), 2);
        assert_eq!(word_count("a b c d e"), 5);
    },

    "sentence count" => {
        assert_eq!(sentence_count("Hello. World!"), 2);
        assert_eq!(sentence_count("No sentences here"), 0);
        assert_eq!(sentence_count("One. Two. Three."), 3);
    },

    "sentence count with mixed punctuation" => {
        assert_eq!(sentence_count("Really? Yes! Okay."), 3);
        assert_eq!(sentence_count("Wait... what?"), 4);
    },

    "average word length" => {
        let avg = average_word_length("hi there world");
        assert!((avg - 4.0).abs() < f64::EPSILON);
    },

    "average word length empty" => {
        assert!((average_word_length("") - 0.0).abs() < f64::EPSILON);
    },

    "longest word" => {
        assert_eq!(longest_word("the quick brown fox"), "quick");
        assert_eq!(longest_word("a bb ccc dd e"), "ccc");
    },

    "longest word edge cases" => {
        assert_eq!(longest_word(""), "");
        assert_eq!(longest_word("hello"), "hello");
    },
}
