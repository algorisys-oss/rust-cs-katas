//! # Binary Printer
//!
//! In this exercise you will implement functions that work with the binary
//! representation of unsigned 32-bit integers.
//!
//! ## Functions to implement
//!
//! - `to_binary_string(n: u32) -> String` — convert an integer to its binary
//!   representation as a string (no leading zeros, except "0" for zero).
//!
//! - `to_binary_string_padded(n: u32, width: usize) -> String` — same as above
//!   but left-padded with zeros to the given width.
//!
//! - `count_ones(n: u32) -> u32` — count the number of set bits (1s) in the
//!   binary representation.
//!
//! - `is_power_of_two(n: u32) -> bool` — return true if n is a power of two.
//!   Note: 0 is NOT a power of two.
//!
//! ## Hints
//!
//! - Use the repeated-division algorithm: divide by 2, collect remainders.
//! - `n & 1` gives the least significant bit.
//! - `n >> 1` shifts right by one (divides by 2).
//! - A power of two has exactly one set bit: `n & (n - 1) == 0`.
//!
//! ## Tests: 10

/// Convert an integer to its binary string representation.
///
/// Examples: 0 -> "0", 1 -> "1", 5 -> "101", 255 -> "11111111"
fn to_binary_string(n: u32) -> String {
    // TODO: Implement using the repeated-division algorithm.
    // Divide n by 2 repeatedly, collecting remainders.
    // The remainders in reverse order form the binary string.
    // Special case: 0 should return "0".
    todo!()
}

/// Convert an integer to a binary string, left-padded with zeros to `width`.
///
/// Examples: (5, 8) -> "00000101", (255, 8) -> "11111111"
fn to_binary_string_padded(n: u32, width: usize) -> String {
    // TODO: Use to_binary_string, then pad with leading zeros if needed.
    // Hint: format!("{:0>width$}", s, width = width) can pad a string.
    todo!()
}

/// Count the number of set bits (1s) in the binary representation.
///
/// Examples: 0 -> 0, 1 -> 1, 7 -> 3, 255 -> 8
fn count_ones(n: u32) -> u32 {
    // TODO: Check each bit using a loop.
    // Use (n >> i) & 1 to isolate bit i, and sum the results.
    todo!()
}

/// Return true if n is a power of two (1, 2, 4, 8, 16, ...).
/// 0 is NOT a power of two.
fn is_power_of_two(n: u32) -> bool {
    // TODO: Use the bit trick: n != 0 && (n & (n - 1)) == 0
    todo!()
}

use kata_harness::run_tests;

run_tests! {
    "Binary Printer",
    "to_binary_string(0) is \"0\""          => { assert_eq!(to_binary_string(0), "0"); },
    "to_binary_string(1) is \"1\""          => { assert_eq!(to_binary_string(1), "1"); },
    "to_binary_string(5) is \"101\""        => { assert_eq!(to_binary_string(5), "101"); },
    "to_binary_string(255) is \"11111111\"" => { assert_eq!(to_binary_string(255), "11111111"); },
    "to_binary_string_padded(5, 8) is \"00000101\"" => {
        assert_eq!(to_binary_string_padded(5, 8), "00000101");
    },
    "to_binary_string_padded(255, 8) is \"11111111\"" => {
        assert_eq!(to_binary_string_padded(255, 8), "11111111");
    },
    "count_ones(0) is 0"        => { assert_eq!(count_ones(0), 0); },
    "count_ones(7) is 3"        => { assert_eq!(count_ones(7), 3); },
    "count_ones(255) is 8"      => { assert_eq!(count_ones(255), 8); },
    "is_power_of_two(0) is false" => { assert!(!is_power_of_two(0)); },
    "is_power_of_two(1) is true"  => { assert!(is_power_of_two(1)); },
    "is_power_of_two(8) is true"  => { assert!(is_power_of_two(8)); },
    "is_power_of_two(6) is false" => { assert!(!is_power_of_two(6)); },
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_to_binary_string_zero() {
        assert_eq!(to_binary_string(0), "0");
    }

    #[test]
    fn test_to_binary_string_basic() {
        assert_eq!(to_binary_string(1), "1");
        assert_eq!(to_binary_string(5), "101");
        assert_eq!(to_binary_string(10), "1010");
        assert_eq!(to_binary_string(255), "11111111");
    }

    #[test]
    fn test_to_binary_string_padded() {
        assert_eq!(to_binary_string_padded(5, 8), "00000101");
        assert_eq!(to_binary_string_padded(255, 8), "11111111");
        assert_eq!(to_binary_string_padded(0, 4), "0000");
        assert_eq!(to_binary_string_padded(1, 1), "1");
    }

    #[test]
    fn test_count_ones() {
        assert_eq!(count_ones(0), 0);
        assert_eq!(count_ones(1), 1);
        assert_eq!(count_ones(7), 3);
        assert_eq!(count_ones(255), 8);
        assert_eq!(count_ones(0xFFFF_FFFF), 32);
    }

    #[test]
    fn test_is_power_of_two() {
        assert!(!is_power_of_two(0));
        assert!(is_power_of_two(1));
        assert!(is_power_of_two(2));
        assert!(is_power_of_two(4));
        assert!(is_power_of_two(1024));
        assert!(!is_power_of_two(3));
        assert!(!is_power_of_two(6));
        assert!(!is_power_of_two(100));
    }
}
