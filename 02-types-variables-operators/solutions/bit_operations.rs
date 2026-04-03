/// # Bit Operations — Solution
///
/// Implement classic bitwise operations from scratch.

use kata_harness::run_tests;

/// Set the bit at position `pos` in `n` (make it 1).
fn set_bit(n: u32, pos: u32) -> u32 {
    n | (1 << pos)
}

/// Clear the bit at position `pos` in `n` (make it 0).
fn clear_bit(n: u32, pos: u32) -> u32 {
    n & !(1 << pos)
}

/// Toggle (flip) the bit at position `pos` in `n`.
fn toggle_bit(n: u32, pos: u32) -> u32 {
    n ^ (1 << pos)
}

/// Return true if the bit at position `pos` in `n` is set (is 1).
fn check_bit(n: u32, pos: u32) -> bool {
    (n & (1 << pos)) != 0
}

/// Count the number of 1-bits in `n` without using the built-in `count_ones()`.
fn count_ones(n: u32) -> u32 {
    let mut count = 0;
    let mut val = n;
    while val != 0 {
        count += val & 1;
        val >>= 1;
    }
    count
}

/// Return true if `n` is a power of two (1, 2, 4, 8, 16, ...).
fn is_power_of_two(n: u32) -> bool {
    n != 0 && (n & (n - 1)) == 0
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
