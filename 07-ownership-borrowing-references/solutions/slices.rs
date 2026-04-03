/// # Slices Kata -- Solution
///
/// Demonstrates working with slices: borrowed views into contiguous sequences.

use kata_harness::run_tests;

/// Sum all elements in the slice.
fn sum_slice(numbers: &[i32]) -> i32 {
    numbers.iter().sum()
}

/// Return the first `n` elements of the slice.
/// If n > slice.len(), return the entire slice.
fn first_n(slice: &[i32], n: usize) -> &[i32] {
    let end = n.min(slice.len());
    &slice[..end]
}

/// Find the maximum element in the slice, returning a reference to it.
fn find_max(slice: &[i32]) -> Option<&i32> {
    slice.iter().max()
}

/// Return true if the slice contains the needle value.
fn contains_target(haystack: &[i32], needle: i32) -> bool {
    haystack.contains(&needle)
}

/// Split the slice into two parts at the first occurrence of `value`.
fn split_at_value<'a>(slice: &'a [i32], value: i32) -> (&'a [i32], &'a [i32]) {
    match slice.iter().position(|&x| x == value) {
        Some(idx) => (&slice[..idx], &slice[idx + 1..]),
        None => (slice, &[]),
    }
}

run_tests! {
    "Slices",

    "sum_slice: sums all elements" => {
        assert_eq!(sum_slice(&[1, 2, 3, 4, 5]), 15);
    },

    "sum_slice: empty slice is 0" => {
        assert_eq!(sum_slice(&[]), 0);
    },

    "first_n: returns first n elements" => {
        let data = [10, 20, 30, 40, 50];
        assert_eq!(first_n(&data, 3), &[10, 20, 30]);
    },

    "first_n: n larger than slice returns all" => {
        let data = [1, 2];
        assert_eq!(first_n(&data, 10), &[1, 2]);
    },

    "find_max: finds maximum element" => {
        assert_eq!(find_max(&[3, 1, 4, 1, 5, 9, 2, 6]), Some(&9));
    },

    "find_max: empty slice returns None" => {
        let empty: &[i32] = &[];
        assert_eq!(find_max(empty), None);
    },

    "contains_target: finds present value" => {
        assert!(contains_target(&[10, 20, 30, 40], 30));
    },

    "contains_target: returns false for absent value" => {
        assert!(!contains_target(&[10, 20, 30], 99));
    },

    "split_at_value: splits around target" => {
        let (before, after) = split_at_value(&[1, 2, 3, 4, 5], 3);
        assert_eq!(before, &[1, 2]);
        assert_eq!(after, &[4, 5]);
    },

    "split_at_value: value not found returns (all, empty)" => {
        let (before, after) = split_at_value(&[1, 2, 3], 99);
        assert_eq!(before, &[1, 2, 3]);
        assert_eq!(after, &[] as &[i32]);
    },
}
