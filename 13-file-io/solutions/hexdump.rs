/// # Hexdump Kata -- Solution
///
/// Formats binary data as a classic hex dump.

use kata_harness::run_tests;

/// Return the character if it's printable ASCII (0x20..=0x7E), otherwise '.'.
fn to_printable(b: u8) -> char {
    if (0x20..=0x7E).contains(&b) {
        b as char
    } else {
        '.'
    }
}

/// Format a single hexdump line.
fn hexdump_line(offset: usize, bytes: &[u8]) -> String {
    let mut hex_part = String::new();

    for (i, &b) in bytes.iter().enumerate() {
        if i == 8 {
            hex_part.push(' ');
        }
        if i > 0 {
            hex_part.push(' ');
        }
        hex_part.push_str(&format!("{:02x}", b));
    }

    // Pad hex part to fixed width.
    // Full line: 16 bytes = 16*3 - 1 (spaces between) + 1 (extra mid-space) = 48 + 1 = 49 chars
    // Actually: "xx xx xx xx xx xx xx xx  xx xx xx xx xx xx xx xx"
    // 8 bytes: 8*2 + 7 spaces = 23 chars for first half
    // separator: 1 extra space
    // 8 bytes: 8*2 + 7 spaces = 23 chars for second half
    // Total: 23 + 1 + 23 = 47... let's just compute target width.
    // Each byte is "xx" (2 chars), with " " between = 3 chars per byte except first in group.
    // Group1 (8 bytes): 2 + 7*3 = 23 chars, or 8 bytes: "xx xx xx xx xx xx xx xx" = 23
    // Mid space: 1 char
    // Group2 (8 bytes): 23 chars
    // Total hex field: 23 + 1 + 23 = 47 chars... but let me just count:
    // "48 65 6c 6c 6f 2c 20 77  6f 72 6c 64 21 0a 00 ff" -- that's 49 chars
    // Because mid separator is two spaces (one from normal spacing + one extra).
    // Let me recount: between byte 7 and byte 8, we have "77  6f" -- that's " " + extra " " = 2 spaces total.
    // So the format is: bytes separated by single space, with double space between byte 7 and 8.
    // Total for 16 bytes: 16*2 + 14 single spaces + 2 spaces for mid gap = 32 + 14 + 2 = 48? No...
    // "48 65 6c 6c 6f 2c 20 77  6f 72 6c 64 21 0a 00 ff"
    //  123456789012345678901234567890123456789012345678
    // That's 48 chars... let me count more carefully:
    // "48" = 2, " 65" = 3, " 6c" = 3, " 6c" = 3, " 6f" = 3, " 2c" = 3, " 20" = 3, " 77" = 3 => 23
    // "  6f" = 4, " 72" = 3, " 6c" = 3, " 64" = 3, " 21" = 3, " 0a" = 3, " 00" = 3, " ff" = 3 => 25
    // Total = 23 + 25 = 48
    let target_width: usize = 48;
    let pad_count = target_width.saturating_sub(hex_part.len());
    for _ in 0..pad_count {
        hex_part.push(' ');
    }

    let ascii: String = bytes.iter().map(|&b| to_printable(b)).collect();

    format!("{:08x}  {}  |{}|", offset, hex_part, ascii)
}

/// Format an entire byte slice as a hex dump.
fn hexdump(data: &[u8]) -> String {
    if data.is_empty() {
        return String::new();
    }

    let lines: Vec<String> = data
        .chunks(16)
        .enumerate()
        .map(|(i, chunk)| hexdump_line(i * 16, chunk))
        .collect();

    lines.join("\n")
}

run_tests! {
    "File I/O — Hexdump",

    "to_printable: letter" => {
        assert_eq!(to_printable(b'A'), 'A');
    },

    "to_printable: space is printable" => {
        assert_eq!(to_printable(b' '), ' ');
    },

    "to_printable: tilde is printable" => {
        assert_eq!(to_printable(b'~'), '~');
    },

    "to_printable: null byte" => {
        assert_eq!(to_printable(0x00), '.');
    },

    "to_printable: newline" => {
        assert_eq!(to_printable(b'\n'), '.');
    },

    "to_printable: 0xFF" => {
        assert_eq!(to_printable(0xFF), '.');
    },

    "hexdump_line: full 16 bytes" => {
        let data: Vec<u8> = (0x40..0x50).collect();
        let line = hexdump_line(0, &data);
        assert!(line.starts_with("00000000"));
        assert!(line.contains("40 41 42 43 44 45 46 47"));
        assert!(line.contains("|@ABCDEFGHIJKLMNO|"));
    },

    "hexdump_line: partial line" => {
        let data = b"Hi";
        let line = hexdump_line(0x10, data);
        assert!(line.starts_with("00000010"));
        assert!(line.contains("48 69"));
        assert!(line.contains("|Hi|"));
    },

    "hexdump: single line" => {
        let data = b"Hello, world!\n";
        let result = hexdump(data);
        assert_eq!(result.lines().count(), 1);
        assert!(result.contains("00000000"));
        assert!(result.contains("|Hello, world!.|"));
    },

    "hexdump: multiple lines" => {
        let data: Vec<u8> = (0..32).collect();
        let result = hexdump(&data);
        let lines: Vec<&str> = result.lines().collect();
        assert_eq!(lines.len(), 2);
        assert!(lines[0].starts_with("00000000"));
        assert!(lines[1].starts_with("00000010"));
    },
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_printable() {
        assert_eq!(to_printable(b'A'), 'A');
        assert_eq!(to_printable(0x00), '.');
        assert_eq!(to_printable(0x7F), '.');
    }

    #[test]
    fn test_hexdump_empty() {
        assert_eq!(hexdump(&[]), "");
    }

    #[test]
    fn test_hexdump_one_byte() {
        let result = hexdump(&[0x41]);
        assert!(result.contains("41"));
        assert!(result.contains("|A|"));
    }
}
