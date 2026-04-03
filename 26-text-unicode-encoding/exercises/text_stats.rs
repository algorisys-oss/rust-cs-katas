/// # Text Statistics Kata
///
/// Compute statistics about text: word count, sentence count, average word
/// length, and longest word. Works with basic English text.
///
/// ## Functions to implement:
/// - `fn word_count(s: &str) -> usize` -- count whitespace-separated words
/// - `fn sentence_count(s: &str) -> usize` -- count sentences (end with . ! ?)
/// - `fn average_word_length(s: &str) -> f64` -- average chars per word
/// - `fn longest_word(s: &str) -> &str` -- return the longest word (first wins ties)
///
/// ## Hints:
/// - word_count: use split_whitespace().count()
/// - sentence_count: count occurrences of '.', '!', '?'
/// - average_word_length: sum of word lengths / number of words
/// - longest_word: iterate words, track the longest
/// - For longest_word, return "" for empty input
///
/// ## Tests: 8

use kata_harness::run_tests;

/// Count the number of whitespace-separated words.
fn word_count(_s: &str) -> usize {
    // TODO: split by whitespace and count
    todo!()
}

/// Count the number of sentences. A sentence ends with '.', '!', or '?'.
fn sentence_count(_s: &str) -> usize {
    // TODO: count occurrences of sentence-ending punctuation
    todo!()
}

/// Return the average word length (number of characters per word).
/// Returns 0.0 for empty strings.
fn average_word_length(_s: &str) -> f64 {
    // TODO: sum all word lengths, divide by word count
    // Return 0.0 if there are no words
    todo!()
}

/// Return the longest word in the string. If there's a tie, return the first.
/// Returns "" for empty input.
fn longest_word(_s: &str) -> &str {
    // TODO: iterate over split_whitespace, track the longest
    // Use a loop (not max_by_key, which picks the last on ties)
    todo!()
}

// --- Tests ---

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
        assert_eq!(sentence_count("Wait... what?"), 4); // 3 dots + 1 question mark
    },

    "average word length" => {
        let avg = average_word_length("hi there world");
        // "hi"=2, "there"=5, "world"=5 -> 12/3 = 4.0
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
