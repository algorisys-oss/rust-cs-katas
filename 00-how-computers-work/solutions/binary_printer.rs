//! # Binary Printer — Solution
//!
//! Reference implementation for the binary printer exercise.

/// Convert an integer to its binary string representation.
fn to_binary_string(n: u32) -> String {
    if n == 0 {
        return "0".to_string();
    }

    let mut result = String::new();
    let mut value = n;

    while value > 0 {
        let bit = value & 1;
        result.push(if bit == 1 { '1' } else { '0' });
        value >>= 1;
    }

    // Remainders were collected least-significant-first, so reverse.
    result.chars().rev().collect()
}

/// Convert an integer to a binary string, left-padded with zeros to `width`.
fn to_binary_string_padded(n: u32, width: usize) -> String {
    let s = to_binary_string(n);
    format!("{:0>width$}", s, width = width)
}

/// Count the number of set bits (1s) in the binary representation.
fn count_ones(n: u32) -> u32 {
    let mut count = 0;
    let mut value = n;

    while value > 0 {
        count += value & 1;
        value >>= 1;
    }

    count
}

/// Return true if n is a power of two.
/// 0 is NOT a power of two.
fn is_power_of_two(n: u32) -> bool {
    n != 0 && (n & (n - 1)) == 0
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
