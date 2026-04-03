/// # Bit Operations
///
/// Implement classic bitwise operations from scratch.
///
/// ## Functions to implement:
/// - `set_bit(n, pos)` -> u32 — set bit at position pos
/// - `clear_bit(n, pos)` -> u32 — clear bit at position pos
/// - `toggle_bit(n, pos)` -> u32 — toggle bit at position pos
/// - `check_bit(n, pos)` -> bool — check if bit at position is set
/// - `count_ones(n)` -> u32 — count the number of 1 bits (without built-in)
/// - `is_power_of_two(n)` -> bool — check using bit trick
///
/// ## Tests: 12
///
/// Hint: Bit positions are 0-indexed from the least significant bit (rightmost).
///
/// ```text
///   Bit positions for u32:
///   ... [bit 7][bit 6][bit 5][bit 4][bit 3][bit 2][bit 1][bit 0]
///                                                             ^
///                                                           LSB (pos 0)
/// ```

use kata_harness::run_tests;

/// Set the bit at position `pos` in `n` (make it 1).
///
/// Hint: Use OR with a mask that has only bit `pos` set: `1 << pos`
fn set_bit(n: u32, pos: u32) -> u32 {
    // TODO: n | (1 << pos)
    todo!()
}

/// Clear the bit at position `pos` in `n` (make it 0).
///
/// Hint: Use AND with a mask that has every bit set EXCEPT position `pos`.
/// The NOT of `1 << pos` gives you that mask.
fn clear_bit(n: u32, pos: u32) -> u32 {
    // TODO: n & !(1 << pos)
    todo!()
}

/// Toggle (flip) the bit at position `pos` in `n`.
///
/// Hint: Use XOR with a mask: `1 << pos`
fn toggle_bit(n: u32, pos: u32) -> u32 {
    // TODO: n ^ (1 << pos)
    todo!()
}

/// Return true if the bit at position `pos` in `n` is set (is 1).
///
/// Hint: AND with the mask and check if the result is non-zero.
fn check_bit(n: u32, pos: u32) -> bool {
    // TODO: (n & (1 << pos)) != 0
    todo!()
}

/// Count the number of 1-bits in `n` WITHOUT using the built-in `count_ones()`.
///
/// Hint: Loop through the bits. Check the lowest bit with `n & 1`,
/// then right-shift `n` by 1. Repeat until `n` is 0.
fn count_ones(n: u32) -> u32 {
    // TODO: Implement manually with a loop
    todo!()
}

/// Return true if `n` is a power of two (1, 2, 4, 8, 16, ...).
///
/// Hint: A power of two has exactly one bit set.
/// The classic trick: `n != 0 && (n & (n - 1)) == 0`
///
/// Why does this work?
/// ```text
///   n     = 01000000   (64, a power of two)
///   n - 1 = 00111111   (63)
///   n & (n-1) = 0      ← all bits cancel out!
///
///   n     = 01010000   (80, NOT a power of two)
///   n - 1 = 01001111   (79)
///   n & (n-1) = 01000000 ← non-zero, so not a power of two
/// ```
fn is_power_of_two(n: u32) -> bool {
    // TODO: Use the bit trick
    todo!()
}

run_tests! {
    "Bit Operations",

    "set_bit: set bit 0 of 0 gives 1" => {
        assert_eq!(set_bit(0, 0), 1);
    },

    "set_bit: set bit 3 of 0 gives 8" => {
        assert_eq!(set_bit(0, 3), 8);
    },

    "clear_bit: clear bit 0 of 1 gives 0" => {
        assert_eq!(clear_bit(1, 0), 0);
    },

    "clear_bit: clear bit 2 of 0b1111 gives 0b1011" => {
        assert_eq!(clear_bit(0b1111, 2), 0b1011);
    },

    "toggle_bit: toggle bit 0 of 0 gives 1, toggle again gives 0" => {
        assert_eq!(toggle_bit(0, 0), 1);
        assert_eq!(toggle_bit(1, 0), 0);
    },

    "check_bit: bit 2 of 0b100 is set" => {
        assert!(check_bit(0b100, 2));
    },

    "check_bit: bit 1 of 0b100 is not set" => {
        assert!(!check_bit(0b100, 1));
    },

    "count_ones: 0 has 0 ones" => {
        assert_eq!(count_ones(0), 0);
    },

    "count_ones: 0b11010110 has 5 ones" => {
        assert_eq!(count_ones(0b11010110), 5);
    },

    "count_ones: u32::MAX has 32 ones" => {
        assert_eq!(count_ones(u32::MAX), 32);
    },

    "is_power_of_two: powers of two" => {
        assert!(is_power_of_two(1));
        assert!(is_power_of_two(2));
        assert!(is_power_of_two(64));
        assert!(is_power_of_two(1024));
    },

    "is_power_of_two: non-powers and zero" => {
        assert!(!is_power_of_two(0));
        assert!(!is_power_of_two(3));
        assert!(!is_power_of_two(6));
        assert!(!is_power_of_two(100));
    },
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_set_bit() {
        assert_eq!(set_bit(0, 0), 1);
        assert_eq!(set_bit(0, 3), 8);
        assert_eq!(set_bit(0b1010, 0), 0b1011);
    }

    #[test]
    fn test_clear_bit() {
        assert_eq!(clear_bit(1, 0), 0);
        assert_eq!(clear_bit(0b1111, 2), 0b1011);
    }

    #[test]
    fn test_toggle_bit() {
        assert_eq!(toggle_bit(0, 0), 1);
        assert_eq!(toggle_bit(1, 0), 0);
        assert_eq!(toggle_bit(0b1010, 1), 0b1000);
    }

    #[test]
    fn test_check_bit() {
        assert!(check_bit(0b100, 2));
        assert!(!check_bit(0b100, 1));
        assert!(check_bit(0b100, 2));
    }

    #[test]
    fn test_count_ones() {
        assert_eq!(count_ones(0), 0);
        assert_eq!(count_ones(0b11010110), 5);
        assert_eq!(count_ones(u32::MAX), 32);
    }

    #[test]
    fn test_is_power_of_two() {
        assert!(is_power_of_two(1));
        assert!(is_power_of_two(2));
        assert!(is_power_of_two(64));
        assert!(!is_power_of_two(0));
        assert!(!is_power_of_two(3));
        assert!(!is_power_of_two(100));
    }
}
