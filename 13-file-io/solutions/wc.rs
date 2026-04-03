/// # Word Count (wc) Kata -- Solution
///
/// Implements a word-count utility that works on in-memory string data.

use kata_harness::run_tests;

/// Count lines, words, and bytes in a string.
fn count_stats(content: &str) -> (usize, usize, usize) {
    let lines = content.chars().filter(|&c| c == '\n').count();
    let words = content.split_whitespace().count();
    let bytes = content.len();
    (lines, words, bytes)
}

/// Format stats like wc output: "   3   6  28 filename"
fn format_wc(stats: (usize, usize, usize), filename: &str) -> String {
    format!("{:>4}{:>4}{:>4} {}", stats.0, stats.1, stats.2, filename)
}

/// Process multiple "files" and produce formatted output with totals.
fn count_multiple(contents: &[(&str, &str)]) -> String {
    let mut total_lines = 0;
    let mut total_words = 0;
    let mut total_bytes = 0;
    let mut output = Vec::new();

    for (filename, content) in contents {
        let stats = count_stats(content);
        total_lines += stats.0;
        total_words += stats.1;
        total_bytes += stats.2;
        output.push(format_wc(stats, filename));
    }

    output.push(format_wc((total_lines, total_words, total_bytes), "total"));
    output.join("\n")
}

run_tests! {
    "File I/O — Word Count (wc)",

    "empty string has zero stats" => {
        assert_eq!(count_stats(""), (0, 0, 0));
    },

    "single line no trailing newline" => {
        assert_eq!(count_stats("hello world"), (0, 2, 11));
    },

    "single line with trailing newline" => {
        assert_eq!(count_stats("hello world\n"), (1, 2, 12));
    },

    "multiple lines" => {
        let text = "line one\nline two\nline three\n";
        assert_eq!(count_stats(text), (3, 6, 29));
    },

    "extra whitespace between words" => {
        assert_eq!(count_stats("  hello   world  "), (0, 2, 17));
    },

    "only newlines" => {
        assert_eq!(count_stats("\n\n\n"), (3, 0, 3));
    },

    "format_wc basic" => {
        let result = format_wc((3, 6, 29), "poem.txt");
        assert_eq!(result, "   3   6  29 poem.txt");
    },

    "format_wc large numbers" => {
        let result = format_wc((100, 2000, 15000), "big.txt");
        assert_eq!(result, " 100200015000 big.txt");
    },

    "count_multiple with two files" => {
        let files = vec![
            ("a.txt", "hello\n"),
            ("b.txt", "world\n"),
        ];
        let result = count_multiple(&files);
        let lines: Vec<&str> = result.lines().collect();
        assert_eq!(lines.len(), 3);
        assert!(lines[2].contains("total"));
    },

    "count_multiple totals are correct" => {
        let files = vec![
            ("a.txt", "one two\n"),
            ("b.txt", "three\nfour five\n"),
        ];
        let result = count_multiple(&files);
        let lines: Vec<&str> = result.lines().collect();
        assert_eq!(lines[0], "   1   2   8 a.txt");
        assert_eq!(lines[1], "   2   3  16 b.txt");
        assert_eq!(lines[2], "   3   5  24 total");
    },
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_empty() {
        assert_eq!(count_stats(""), (0, 0, 0));
    }

    #[test]
    fn test_single_line() {
        assert_eq!(count_stats("hello world\n"), (1, 2, 12));
    }

    #[test]
    fn test_format() {
        assert_eq!(format_wc((3, 6, 28), "f.txt"), "   3   6  28 f.txt");
    }

    #[test]
    fn test_multiple() {
        let files = vec![("a.txt", "hi\n"), ("b.txt", "bye\n")];
        let result = count_multiple(&files);
        assert!(result.contains("total"));
    }
}
