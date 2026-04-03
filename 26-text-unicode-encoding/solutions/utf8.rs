/// # UTF-8 Encoding Kata -- Solution
///
/// Manual UTF-8 encoding and decoding.

use kata_harness::run_tests;

fn utf8_byte_length(s: &str) -> usize {
    s.len()
}

fn utf8_char_count(s: &str) -> usize {
    s.chars().count()
}

fn is_ascii(s: &str) -> bool {
    s.is_ascii()
}

fn encode_char(c: char) -> Vec<u8> {
    let cp = c as u32;
    if cp <= 0x7F {
        vec![cp as u8]
    } else if cp <= 0x7FF {
        vec![
            (0xC0 | (cp >> 6)) as u8,
            (0x80 | (cp & 0x3F)) as u8,
        ]
    } else if cp <= 0xFFFF {
        vec![
            (0xE0 | (cp >> 12)) as u8,
            (0x80 | ((cp >> 6) & 0x3F)) as u8,
            (0x80 | (cp & 0x3F)) as u8,
        ]
    } else {
        vec![
            (0xF0 | (cp >> 18)) as u8,
            (0x80 | ((cp >> 12) & 0x3F)) as u8,
            (0x80 | ((cp >> 6) & 0x3F)) as u8,
            (0x80 | (cp & 0x3F)) as u8,
        ]
    }
}

fn decode_first_char(bytes: &[u8]) -> Option<(char, usize)> {
    if bytes.is_empty() {
        return None;
    }

    let first = bytes[0];
    let (cp, len) = if first & 0x80 == 0 {
        // 1 byte: 0xxxxxxx
        (first as u32, 1)
    } else if first & 0xE0 == 0xC0 {
        // 2 bytes: 110xxxxx 10xxxxxx
        if bytes.len() < 2 {
            return None;
        }
        let cp = ((first as u32 & 0x1F) << 6) | (bytes[1] as u32 & 0x3F);
        (cp, 2)
    } else if first & 0xF0 == 0xE0 {
        // 3 bytes: 1110xxxx 10xxxxxx 10xxxxxx
        if bytes.len() < 3 {
            return None;
        }
        let cp = ((first as u32 & 0x0F) << 12)
            | ((bytes[1] as u32 & 0x3F) << 6)
            | (bytes[2] as u32 & 0x3F);
        (cp, 3)
    } else if first & 0xF8 == 0xF0 {
        // 4 bytes: 11110xxx 10xxxxxx 10xxxxxx 10xxxxxx
        if bytes.len() < 4 {
            return None;
        }
        let cp = ((first as u32 & 0x07) << 18)
            | ((bytes[1] as u32 & 0x3F) << 12)
            | ((bytes[2] as u32 & 0x3F) << 6)
            | (bytes[3] as u32 & 0x3F);
        (cp, 4)
    } else {
        return None;
    };

    char::from_u32(cp).map(|c| (c, len))
}

run_tests! {
    "UTF-8 Encoding",

    "byte length of ASCII" => {
        assert_eq!(utf8_byte_length("hello"), 5);
        assert_eq!(utf8_byte_length(""), 0);
    },

    "byte length of multibyte chars" => {
        assert_eq!(utf8_byte_length("\u{00E9}"), 2);
        assert_eq!(utf8_byte_length("\u{4E16}"), 3);
        assert_eq!(utf8_byte_length("\u{1F600}"), 4);
    },

    "char count differs from byte length" => {
        let s = "he\u{00E9}llo";
        assert_eq!(utf8_char_count(s), 6);
        assert_eq!(utf8_byte_length(s), 7);
    },

    "char count of emoji string" => {
        let s = "\u{1F600}\u{1F601}\u{1F602}";
        assert_eq!(utf8_char_count(s), 3);
        assert_eq!(utf8_byte_length(s), 12);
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
        assert_eq!(encode_char('\u{00E9}'), vec![0xC3, 0xA9]);
        assert_eq!(encode_char('\u{4E16}'), vec![0xE4, 0xB8, 0x96]);
        assert_eq!(encode_char('\u{1F600}'), vec![0xF0, 0x9F, 0x98, 0x80]);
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
