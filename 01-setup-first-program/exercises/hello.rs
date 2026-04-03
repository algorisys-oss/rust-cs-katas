// ============================================================================
// Kata 01 — Hello, World!
// ============================================================================
//
// Practice using format strings in Rust. Each function should RETURN a
// formatted String (not print it). Use the format!() macro, which works
// exactly like println!() but returns a String instead of printing.
//
// Functions to implement:
//   - greeting(name)       -> "Hello, {name}!"
//   - format_info(name, age) -> "{name} is {age} years old"
//   - format_binary(n)     -> binary representation of n (e.g., "101010")
//   - format_hex(n)        -> lowercase hex of n (e.g., "2a")
//   - format_octal(n)      -> octal representation of n (e.g., "52")
//   - format_padded_binary(n, width) -> zero-padded binary (e.g., "00101010")
//   - multi_format(n)      -> "dec: {n}, bin: {b}, hex: {x}, oct: {o}"
//
// Tests: 8
// Difficulty: Beginner
// ============================================================================

use kata_harness::run_tests;

/// Returns a greeting string: "Hello, {name}!"
fn greeting(name: &str) -> String {
    // TODO: Use format!() to return "Hello, {name}!"
    todo!()
}

/// Returns "{name} is {age} years old"
fn format_info(name: &str, age: u32) -> String {
    todo!("Use format!() with two placeholders")
}

/// Returns the binary representation of n as a string.
/// Example: format_binary(42) -> "101010"
fn format_binary(n: u32) -> String {
    // TODO: Use format! with the :b specifier to get binary representation
    todo!()
}

/// Returns the lowercase hex representation of n as a string.
/// Example: format_hex(255) -> "ff"
fn format_hex(n: u32) -> String {
    // TODO: Use format! with the :x specifier to get hex representation
    todo!()
}

/// Returns the octal representation of n as a string.
/// Example: format_octal(42) -> "52"
fn format_octal(n: u32) -> String {
    // TODO: Use format! with the :o specifier to get octal representation
    todo!()
}

/// Returns a zero-padded binary string of the given width.
/// Example: format_padded_binary(42, 8) -> "00101010"
fn format_padded_binary(n: u32, width: usize) -> String {
    // TODO: Use format! with :0>width$b to get zero-padded binary
    todo!()
}

/// Returns a string with multiple representations of n.
/// Format: "dec: {n}, bin: {b}, hex: {x}, oct: {o}"
/// Example: multi_format(42) -> "dec: 42, bin: 101010, hex: 2a, oct: 52"
fn multi_format(n: u32) -> String {
    todo!("Combine several format specifiers into one string")
}

// ============================================================================
// Test harness (visual output when run with `cargo run --bin ex-hello`)
// ============================================================================

run_tests! {
    "Kata 01: Hello, World!",

    "greeting with a name" => {
        assert_eq!(greeting("World"), "Hello, World!");
    },

    "greeting with another name" => {
        assert_eq!(greeting("Rust"), "Hello, Rust!");
    },

    "format_info produces correct string" => {
        assert_eq!(format_info("Ada", 17), "Ada is 17 years old");
    },

    "format_binary of 42" => {
        assert_eq!(format_binary(42), "101010");
    },

    "format_hex of 255" => {
        assert_eq!(format_hex(255), "ff");
    },

    "format_octal of 42" => {
        assert_eq!(format_octal(42), "52");
    },

    "format_padded_binary with width 8" => {
        assert_eq!(format_padded_binary(42, 8), "00101010");
    },

    "multi_format of 42" => {
        assert_eq!(multi_format(42), "dec: 42, bin: 101010, hex: 2a, oct: 52");
    },
}

// ============================================================================
// Standard tests (run with `cargo test`)
// ============================================================================

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_greeting_world() {
        assert_eq!(greeting("World"), "Hello, World!");
    }

    #[test]
    fn test_greeting_rust() {
        assert_eq!(greeting("Rust"), "Hello, Rust!");
    }

    #[test]
    fn test_format_info() {
        assert_eq!(format_info("Ada", 17), "Ada is 17 years old");
    }

    #[test]
    fn test_format_binary() {
        assert_eq!(format_binary(42), "101010");
        assert_eq!(format_binary(0), "0");
        assert_eq!(format_binary(1), "1");
    }

    #[test]
    fn test_format_hex() {
        assert_eq!(format_hex(255), "ff");
        assert_eq!(format_hex(0), "0");
        assert_eq!(format_hex(16), "10");
    }

    #[test]
    fn test_format_octal() {
        assert_eq!(format_octal(42), "52");
        assert_eq!(format_octal(8), "10");
    }

    #[test]
    fn test_format_padded_binary() {
        assert_eq!(format_padded_binary(42, 8), "00101010");
        assert_eq!(format_padded_binary(1, 4), "0001");
    }

    #[test]
    fn test_multi_format() {
        assert_eq!(multi_format(42), "dec: 42, bin: 101010, hex: 2a, oct: 52");
    }
}
