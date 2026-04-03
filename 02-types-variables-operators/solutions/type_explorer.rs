/// # Type Explorer — Solution
///
/// Discover Rust's primitive types by querying their sizes and limits.

use kata_harness::run_tests;
use std::mem;

/// Return a Vec of (type_name, byte_size) for these types (in order):
/// i8, i32, i64, f32, f64, bool, char, usize
fn size_of_types() -> Vec<(String, usize)> {
    vec![
        ("i8".to_string(), mem::size_of::<i8>()),
        ("i32".to_string(), mem::size_of::<i32>()),
        ("i64".to_string(), mem::size_of::<i64>()),
        ("f32".to_string(), mem::size_of::<f32>()),
        ("f64".to_string(), mem::size_of::<f64>()),
        ("bool".to_string(), mem::size_of::<bool>()),
        ("char".to_string(), mem::size_of::<char>()),
        ("usize".to_string(), mem::size_of::<usize>()),
    ]
}

/// Return the maximum value an i8 can hold.
fn max_value_i8() -> i8 {
    i8::MAX
}

/// Return the maximum value a u8 can hold.
fn max_value_u8() -> u8 {
    u8::MAX
}

/// Return the maximum value an i32 can hold.
fn max_value_i32() -> i32 {
    i32::MAX
}

/// Add two u8 values with wrapping (overflow wraps around to 0).
fn wrapping_add_u8(a: u8, b: u8) -> u8 {
    a.wrapping_add(b)
}

/// Add two u8 values with saturation (clamps at u8::MAX on overflow).
fn saturating_add_u8(a: u8, b: u8) -> u8 {
    a.saturating_add(b)
}

/// Add two u8 values, returning None if the result would overflow.
fn checked_add_u8(a: u8, b: u8) -> Option<u8> {
    a.checked_add(b)
}

run_tests! {
    "Type Explorer",

    "size_of_types returns 8 entries" => {
        let sizes = size_of_types();
        assert_eq!(sizes.len(), 8);
    },

    "i8 is 1 byte" => {
        let sizes = size_of_types();
        let i8_entry = sizes.iter().find(|(name, _)| name == "i8").unwrap();
        assert_eq!(i8_entry.1, 1);
    },

    "i32 is 4 bytes" => {
        let sizes = size_of_types();
        let entry = sizes.iter().find(|(name, _)| name == "i32").unwrap();
        assert_eq!(entry.1, 4);
    },

    "f64 is 8 bytes" => {
        let sizes = size_of_types();
        let entry = sizes.iter().find(|(name, _)| name == "f64").unwrap();
        assert_eq!(entry.1, 8);
    },

    "char is 4 bytes (Unicode)" => {
        let sizes = size_of_types();
        let entry = sizes.iter().find(|(name, _)| name == "char").unwrap();
        assert_eq!(entry.1, 4);
    },

    "bool is 1 byte" => {
        let sizes = size_of_types();
        let entry = sizes.iter().find(|(name, _)| name == "bool").unwrap();
        assert_eq!(entry.1, 1);
    },

    "max i8 is 127" => {
        assert_eq!(max_value_i8(), 127);
    },

    "max u8 is 255" => {
        assert_eq!(max_value_u8(), 255);
    },

    "max i32 is 2147483647" => {
        assert_eq!(max_value_i32(), 2_147_483_647);
    },

    "wrapping_add_u8: 250 + 10 wraps to 4" => {
        assert_eq!(wrapping_add_u8(250, 10), 4);
    },

    "saturating_add_u8: 250 + 10 saturates to 255" => {
        assert_eq!(saturating_add_u8(250, 10), 255);
    },

    "checked_add_u8: 250 + 10 returns None, 200 + 50 returns Some(250)" => {
        assert_eq!(checked_add_u8(250, 10), None);
        assert_eq!(checked_add_u8(200, 50), Some(250));
    },
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_size_of_types_count() {
        assert_eq!(size_of_types().len(), 8);
    }

    #[test]
    fn test_i8_size() {
        let sizes = size_of_types();
        let entry = sizes.iter().find(|(name, _)| name == "i8").unwrap();
        assert_eq!(entry.1, 1);
    }

    #[test]
    fn test_i32_size() {
        let sizes = size_of_types();
        let entry = sizes.iter().find(|(name, _)| name == "i32").unwrap();
        assert_eq!(entry.1, 4);
    }

    #[test]
    fn test_f64_size() {
        let sizes = size_of_types();
        let entry = sizes.iter().find(|(name, _)| name == "f64").unwrap();
        assert_eq!(entry.1, 8);
    }

    #[test]
    fn test_char_size() {
        let sizes = size_of_types();
        let entry = sizes.iter().find(|(name, _)| name == "char").unwrap();
        assert_eq!(entry.1, 4);
    }

    #[test]
    fn test_bool_size() {
        let sizes = size_of_types();
        let entry = sizes.iter().find(|(name, _)| name == "bool").unwrap();
        assert_eq!(entry.1, 1);
    }

    #[test]
    fn test_max_values() {
        assert_eq!(max_value_i8(), 127);
        assert_eq!(max_value_u8(), 255);
        assert_eq!(max_value_i32(), 2_147_483_647);
    }

    #[test]
    fn test_wrapping_add() {
        assert_eq!(wrapping_add_u8(250, 10), 4);
    }

    #[test]
    fn test_saturating_add() {
        assert_eq!(saturating_add_u8(250, 10), 255);
    }

    #[test]
    fn test_checked_add() {
        assert_eq!(checked_add_u8(250, 10), None);
        assert_eq!(checked_add_u8(200, 50), Some(250));
    }
}
