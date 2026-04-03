//! # Base Converter
//!
//! In this exercise you will implement functions that convert numbers between
//! different bases (decimal, binary, hexadecimal, and arbitrary bases 2-16).
//!
//! ## Functions to implement
//!
//! - `decimal_to_base(n: u32, base: u32) -> String` — convert a decimal number
//!   to a string in the given base (2-16). Use digits 0-9 and A-F for bases
//!   above 10. Return "0" for input 0.
//!
//! - `base_to_decimal(s: &str, base: u32) -> u32` — convert a string in the
//!   given base back to a decimal (u32) value. Assumes valid input.
//!
//! - `hex_to_binary(hex: &str) -> String` — convert a hexadecimal string to a
//!   binary string (no leading zeros, except "0" for input "0").
//!
//! ## Hints
//!
//! - For decimal_to_base: repeatedly divide by base, collect remainders.
//! - For base_to_decimal: multiply each digit by its positional power and sum.
//! - For hex_to_binary: convert hex -> decimal -> binary, or map each hex
//!   digit to 4 binary digits directly.
//! - The digit characters for bases > 10 are: 0123456789ABCDEF
//!
//! ## Tests: 13

const DIGITS: &[u8; 16] = b"0123456789ABCDEF";

/// Convert a decimal number to a string in the given base (2-16).
///
/// Examples:
///   decimal_to_base(42, 2)  -> "101010"
///   decimal_to_base(255, 16) -> "FF"
///   decimal_to_base(0, 8)   -> "0"
fn decimal_to_base(n: u32, base: u32) -> String {
    // TODO: Implement using the repeated-division algorithm.
    // 1. Handle the special case where n == 0.
    // 2. Repeatedly divide n by base.
    // 3. Map each remainder to a character using DIGITS.
    // 4. Reverse the collected characters to get the final string.
    let _ = (n, base, DIGITS);
    todo!()
}

/// Convert a string in the given base to a decimal u32 value.
///
/// Examples:
///   base_to_decimal("101010", 2)  -> 42
///   base_to_decimal("FF", 16)     -> 255
///   base_to_decimal("0", 10)      -> 0
fn base_to_decimal(s: &str, base: u32) -> u32 {
    // TODO: Implement the positional multiplication algorithm.
    // 1. Iterate over each character in the string.
    // 2. Convert the character to its numeric value (0-15).
    //    - '0'-'9' -> 0-9
    //    - 'A'-'F' or 'a'-'f' -> 10-15
    // 3. Accumulate: result = result * base + digit_value
    let _ = (s, base);
    todo!()
}

/// Convert a hexadecimal string to a binary string.
/// No leading zeros in the output (except "0" for input "0").
///
/// Examples:
///   hex_to_binary("0")  -> "0"
///   hex_to_binary("FF") -> "11111111"
///   hex_to_binary("2A") -> "101010"
fn hex_to_binary(hex: &str) -> String {
    // TODO: Convert hex to decimal first, then decimal to binary.
    // Or map each hex digit to 4 binary digits and strip leading zeros.
    let _ = hex;
    todo!()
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
        // Convert to base, then back — should get original value.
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
