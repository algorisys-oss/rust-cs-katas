/// # Word Count (wc) Kata
///
/// Implement a word-count utility that works on in-memory string data.
/// This mirrors the Unix `wc` command: count lines, words, and bytes.
///
/// ## Functions to implement:
/// - `count_stats(content: &str) -> (usize, usize, usize)` — (lines, words, bytes)
/// - `format_wc(stats: (usize, usize, usize), filename: &str) -> String` — formatted output
/// - `count_multiple(contents: &[(&str, &str)]) -> String` — multiple "files" with totals
///
/// ## Hints:
/// - Lines: count newline characters (`\n`). An empty string has 0 lines.
/// - Words: split on whitespace. `split_whitespace()` handles multiple spaces.
/// - Bytes: use `.len()` on the string (UTF-8 byte length).
/// - format_wc output: "  {lines}  {words}  {bytes} {filename}"
///   Use right-aligned widths of 4 for each number.
/// - count_multiple: one line per file, then a "total" line summing all stats.
///
/// ## Tests: 10

use kata_harness::run_tests;

/// Count lines, words, and bytes in a string.
/// Lines = number of '\n' characters.
/// Words = number of whitespace-separated tokens.
/// Bytes = byte length of the string.
fn count_stats(_content: &str) -> (usize, usize, usize) {
    // TODO: count lines (number of '\n' chars)
    // TODO: count words (split_whitespace().count())
    // TODO: count bytes (.len())
    todo!()
}

/// Format stats like wc output: "   3   10   52 filename"
/// Each number field is 4 characters wide, right-aligned.
fn format_wc(_stats: (usize, usize, usize), _filename: &str) -> String {
    // TODO: format as "{lines:>4}{words:>4}{bytes:>4} {filename}"
    todo!()
}

/// Process multiple "files" (name, content pairs).
/// Return one formatted line per file, plus a "total" line at the end.
fn count_multiple(_contents: &[(&str, &str)]) -> String {
    // TODO: for each (filename, content), compute stats and format
    // TODO: accumulate totals for lines, words, bytes
    // TODO: append a "total" line with summed stats
    // TODO: join all lines with '\n'
    todo!()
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
        assert_eq!(lines.len(), 3); // 2 files + total
        assert!(lines[2].contains("total"));
    },

    "count_multiple totals are correct" => {
        let files = vec![
            ("a.txt", "one two\n"),
            ("b.txt", "three\nfour five\n"),
        ];
        let result = count_multiple(&files);
        let lines: Vec<&str> = result.lines().collect();
        // a.txt: 1 line, 2 words, 8 bytes
        // b.txt: 2 lines, 3 words, 16 bytes
        // total: 3 lines, 5 words, 24 bytes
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
