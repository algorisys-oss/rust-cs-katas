/// # UTF-8 Encoding Kata
///
/// Work with UTF-8 encoding at the byte level. Implement functions to measure
/// byte lengths, count characters, check ASCII-ness, and manually encode/decode
/// UTF-8 characters.
///
/// ## Functions to implement:
/// - `fn utf8_byte_length(s: &str) -> usize` -- number of bytes in the string
/// - `fn utf8_char_count(s: &str) -> usize` -- number of Unicode scalar values
/// - `fn is_ascii(s: &str) -> bool` -- true if all bytes are < 128
/// - `fn encode_char(c: char) -> Vec<u8>` -- manually encode a char to UTF-8
/// - `fn decode_first_char(bytes: &[u8]) -> Option<(char, usize)>` -- decode first char
///
/// ## Hints:
/// - utf8_byte_length: use s.len() (which counts bytes, not chars!)
/// - utf8_char_count: use s.chars().count()
/// - is_ascii: use s.is_ascii() or check each byte
/// - encode_char: convert char to u32, then apply UTF-8 bit patterns:
///   0xxxxxxx for U+0000..U+007F
///   110xxxxx 10xxxxxx for U+0080..U+07FF
///   1110xxxx 10xxxxxx 10xxxxxx for U+0800..U+FFFF
///   11110xxx 10xxxxxx 10xxxxxx 10xxxxxx for U+10000..U+10FFFF
/// - decode_first_char: read the first byte to determine length, extract bits
///
/// ## Tests: 10

use kata_harness::run_tests;

/// Return the number of bytes in the UTF-8 encoded string.
fn utf8_byte_length(_s: &str) -> usize {
    // TODO: return the byte length of the string
    todo!()
}

/// Return the number of Unicode scalar values (characters) in the string.
fn utf8_char_count(_s: &str) -> usize {
    // TODO: count the chars in the string
    todo!()
}

/// Return true if all characters in the string are ASCII (code points < 128).
fn is_ascii(_s: &str) -> bool {
    // TODO: check if the string is pure ASCII
    todo!()
}

/// Manually encode a single char into its UTF-8 byte sequence.
/// Do NOT use the standard library's encoding -- implement the bit manipulation.
fn encode_char(_c: char) -> Vec<u8> {
    // TODO: convert c to u32, then:
    // if cp <= 0x7F: one byte [cp as u8]
    // if cp <= 0x7FF: two bytes [0xC0 | (cp >> 6), 0x80 | (cp & 0x3F)]
    // if cp <= 0xFFFF: three bytes
    // else: four bytes
    todo!()
}

/// Decode the first UTF-8 character from a byte slice.
/// Returns Some((char, bytes_consumed)) or None if the slice is empty or invalid.
fn decode_first_char(_bytes: &[u8]) -> Option<(char, usize)> {
    // TODO: read the first byte to determine the character length:
    // 0xxxxxxx -> 1 byte
    // 110xxxxx -> 2 bytes
    // 1110xxxx -> 3 bytes
    // 11110xxx -> 4 bytes
    // Extract the code point bits, convert to char
    todo!()
}

// --- Tests ---

run_tests! {
    "UTF-8 Encoding",

    "byte length of ASCII" => {
        assert_eq!(utf8_byte_length("hello"), 5);
        assert_eq!(utf8_byte_length(""), 0);
    },

    "byte length of multibyte chars" => {
        assert_eq!(utf8_byte_length("\u{00E9}"), 2); // e with accent
        assert_eq!(utf8_byte_length("\u{4E16}"), 3); // Chinese character
        assert_eq!(utf8_byte_length("\u{1F600}"), 4); // emoji
    },

    "char count differs from byte length" => {
        let s = "he\u{00E9}llo"; // "hello" with accented e, 6 chars, 7 bytes
        assert_eq!(utf8_char_count(s), 6);
        assert_eq!(utf8_byte_length(s), 7);
    },

    "char count of emoji string" => {
        let s = "\u{1F600}\u{1F601}\u{1F602}"; // 3 emoji
        assert_eq!(utf8_char_count(s), 3);
        assert_eq!(utf8_byte_length(s), 12); // 4 bytes each
    },

    "is_ascii for pure ASCII" => {
        assert!(is_ascii("hello"));
        assert!(is_ascii(""));
        assert!(is_ascii("123 ABC !@#"));
    },

    "is_ascii for non-ASCII" => {
        assert!(!is_ascii("\u{00E9}"));
        assert!(!is_ascii("hello \u{4E16}"));
        assert!(!is_ascii("\u{1F600}"));
    },

    "encode ASCII char" => {
        assert_eq!(encode_char('A'), vec![0x41]);
        assert_eq!(encode_char(' '), vec![0x20]);
        assert_eq!(encode_char('~'), vec![0x7E]);
    },

    "encode multibyte chars" => {
        assert_eq!(encode_char('\u{00E9}'), vec![0xC3, 0xA9]); // 2-byte
        assert_eq!(encode_char('\u{4E16}'), vec![0xE4, 0xB8, 0x96]); // 3-byte
        assert_eq!(encode_char('\u{1F600}'), vec![0xF0, 0x9F, 0x98, 0x80]); // 4-byte
    },

    "decode first char ASCII" => {
        assert_eq!(decode_first_char(b"ABC"), Some(('A', 1)));
        assert_eq!(decode_first_char(b""), None);
    },

    "decode first char multibyte" => {
        assert_eq!(decode_first_char(&[0xC3, 0xA9, 0x41]), Some(('\u{00E9}', 2)));
        assert_eq!(decode_first_char(&[0xE4, 0xB8, 0x96]), Some(('\u{4E16}', 3)));
        assert_eq!(decode_first_char(&[0xF0, 0x9F, 0x98, 0x80]), Some(('\u{1F600}', 4)));
    },
}
