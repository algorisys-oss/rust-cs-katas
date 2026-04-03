//! # Base Converter — Solution
//!
//! Reference implementation for the base converter exercise.

const DIGITS: &[u8; 16] = b"0123456789ABCDEF";

/// Convert a decimal number to a string in the given base (2-16).
fn decimal_to_base(n: u32, base: u32) -> String {
    if n == 0 {
        return "0".to_string();
    }

    let mut result = Vec::new();
    let mut value = n;

    while value > 0 {
        let remainder = (value % base) as usize;
        result.push(DIGITS[remainder] as char);
        value /= base;
    }

    result.iter().rev().collect()
}

/// Convert a string in the given base to a decimal u32 value.
fn base_to_decimal(s: &str, base: u32) -> u32 {
    let mut result: u32 = 0;

    for ch in s.chars() {
        let digit = match ch {
            '0'..='9' => ch as u32 - '0' as u32,
            'A'..='F' => ch as u32 - 'A' as u32 + 10,
            'a'..='f' => ch as u32 - 'a' as u32 + 10,
            _ => panic!("Invalid digit: {}", ch),
        };
        result = result * base + digit;
    }

    result
}

/// Convert a hexadecimal string to a binary string.
fn hex_to_binary(hex: &str) -> String {
    let decimal = base_to_decimal(hex, 16);
    decimal_to_base(decimal, 2)
}

use kata_harness::run_tests;

run_tests! {
    "Base Converter",
    "decimal_to_base(0, 2) is \"0\""        => { assert_eq!(decimal_to_base(0, 2), "0"); },
    "decimal_to_base(42, 2) is \"101010\""  => { assert_eq!(decimal_to_base(42, 2), "101010"); },
    "decimal_to_base(255, 16) is \"FF\""    => { assert_eq!(decimal_to_base(255, 16), "FF"); },
    "decimal_to_base(10, 8) is \"12\""      => { assert_eq!(decimal_to_base(10, 8), "12"); },
    "base_to_decimal(\"0\", 10) is 0"       => { assert_eq!(base_to_decimal("0", 10), 0); },
    "base_to_decimal(\"101010\", 2) is 42"  => { assert_eq!(base_to_decimal("101010", 2), 42); },
    "base_to_decimal(\"FF\", 16) is 255"    => { assert_eq!(base_to_decimal("FF", 16), 255); },
    "base_to_decimal(\"ff\", 16) is 255"    => { assert_eq!(base_to_decimal("ff", 16), 255); },
    "base_to_decimal(\"12\", 8) is 10"      => { assert_eq!(base_to_decimal("12", 8), 10); },
    "hex_to_binary(\"0\") is \"0\""         => { assert_eq!(hex_to_binary("0"), "0"); },
    "hex_to_binary(\"FF\") is \"11111111\"" => { assert_eq!(hex_to_binary("FF"), "11111111"); },
    "hex_to_binary(\"2A\") is \"101010\""   => { assert_eq!(hex_to_binary("2A"), "101010"); },
    "hex_to_binary(\"1\") is \"1\""         => { assert_eq!(hex_to_binary("1"), "1"); },
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_decimal_to_base_binary() {
        assert_eq!(decimal_to_base(0, 2), "0");
        assert_eq!(decimal_to_base(1, 2), "1");
        assert_eq!(decimal_to_base(42, 2), "101010");
        assert_eq!(decimal_to_base(255, 2), "11111111");
    }

    #[test]
    fn test_decimal_to_base_hex() {
        assert_eq!(decimal_to_base(0, 16), "0");
        assert_eq!(decimal_to_base(255, 16), "FF");
        assert_eq!(decimal_to_base(16, 16), "10");
        assert_eq!(decimal_to_base(42, 16), "2A");
    }

    #[test]
    fn test_decimal_to_base_octal() {
        assert_eq!(decimal_to_base(0, 8), "0");
        assert_eq!(decimal_to_base(10, 8), "12");
        assert_eq!(decimal_to_base(255, 8), "377");
    }

    #[test]
    fn test_base_to_decimal_binary() {
        assert_eq!(base_to_decimal("0", 2), 0);
        assert_eq!(base_to_decimal("1", 2), 1);
        assert_eq!(base_to_decimal("101010", 2), 42);
        assert_eq!(base_to_decimal("11111111", 2), 255);
    }

    #[test]
    fn test_base_to_decimal_hex() {
        assert_eq!(base_to_decimal("0", 16), 0);
        assert_eq!(base_to_decimal("FF", 16), 255);
        assert_eq!(base_to_decimal("ff", 16), 255);
        assert_eq!(base_to_decimal("2A", 16), 42);
    }

    #[test]
    fn test_hex_to_binary() {
        assert_eq!(hex_to_binary("0"), "0");
        assert_eq!(hex_to_binary("1"), "1");
        assert_eq!(hex_to_binary("FF"), "11111111");
        assert_eq!(hex_to_binary("2A"), "101010");
        assert_eq!(hex_to_binary("10"), "10000");
    }

    #[test]
    fn test_roundtrip() {
        for n in [0, 1, 42, 100, 255, 1000, 65535] {
            let binary = decimal_to_base(n, 2);
            assert_eq!(base_to_decimal(&binary, 2), n);

            let hex = decimal_to_base(n, 16);
            assert_eq!(base_to_decimal(&hex, 16), n);

            let octal = decimal_to_base(n, 8);
            assert_eq!(base_to_decimal(&octal, 8), n);
        }
    }
}
