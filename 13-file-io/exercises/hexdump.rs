/// # Hexdump Kata
///
/// Implement a hex dump formatter that displays binary data in the classic
/// hexdump format: offset | hex bytes | ASCII representation.
///
/// ## Functions to implement:
/// - `to_printable(b: u8) -> char` — return the char if printable ASCII (32..=126), else '.'
/// - `hexdump_line(offset: usize, bytes: &[u8]) -> String` — format one line (up to 16 bytes)
/// - `hexdump(data: &[u8]) -> String` — format entire byte slice as hex dump
///
/// ## Output format:
/// ```text
/// 00000000  48 65 6c 6c 6f 2c 20 77  6f 72 6c 64 21 0a 00 ff  |Hello, world!...|
/// 00000010  41 42                                               |AB|
/// ```
///
/// Each line:
/// - 8-digit hex offset
/// - Two spaces
/// - 16 hex bytes separated by spaces, with an extra space after byte 8
/// - Padded to fixed width if fewer than 16 bytes
/// - Two spaces
/// - ASCII representation between pipes
///
/// ## Hints:
/// - Offset format: "{:08x}"
/// - Byte format: "{:02x}"
/// - Printable ASCII range: 0x20..=0x7E (space through tilde)
/// - Split hex into two groups of 8 for readability
/// - Pad short lines with spaces to keep alignment
///
/// ## Tests: 10

use kata_harness::run_tests;

/// Return the character if it's printable ASCII (0x20..=0x7E), otherwise '.'.
fn to_printable(_b: u8) -> char {
    // TODO: check if byte is in printable ASCII range
    // TODO: return the char if printable, '.' otherwise
    todo!()
}

/// Format a single hexdump line.
/// `offset`: the byte offset for this line.
/// `bytes`: up to 16 bytes to display.
///
/// Format: "OFFSET  HH HH HH HH HH HH HH HH  HH HH HH HH HH HH HH HH  |ASCII...|"
fn hexdump_line(_offset: usize, _bytes: &[u8]) -> String {
    // TODO: format offset as 8-digit hex
    // TODO: format first 8 bytes as hex
    // TODO: add extra space separator
    // TODO: format remaining bytes (up to 8 more) as hex
    // TODO: pad with spaces if fewer than 16 bytes
    // TODO: append ASCII representation between pipes
    todo!()
}

/// Format an entire byte slice as a hex dump.
/// Process 16 bytes per line, producing the full multi-line output.
fn hexdump(_data: &[u8]) -> String {
    // TODO: split data into chunks of 16
    // TODO: format each chunk with hexdump_line
    // TODO: join lines with newlines
    todo!()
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
        let data: Vec<u8> = (0x40..0x50).collect(); // @ABCDEFGHIJKLMNO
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
