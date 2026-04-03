/// # Slices Kata
///
/// Practice working with slices: borrowed views into contiguous sequences.
/// A slice `&[T]` is a fat pointer (ptr + len) that borrows from its source.
///
/// ## Functions to implement:
/// - `sum_slice(numbers: &[i32]) -> i32` -- sum all elements
/// - `first_n(slice: &[i32], n: usize) -> &[i32]` -- return first n elements
/// - `find_max(slice: &[i32]) -> Option<&i32>` -- find the maximum element
/// - `contains_target(haystack: &[i32], needle: i32) -> bool` -- search for value
/// - `split_at_value(slice: &[i32], value: i32) -> (&[i32], &[i32])` -- split at first occurrence
///
/// ## Key concepts:
/// - &[T] is a borrowed view -- it does not own the data
/// - Slices track both pointer and length (fat pointer)
/// - Returning a sub-slice borrows from the input slice
/// - The borrow checker ensures the source outlives the slice
///
/// ## Tests: 10

use kata_harness::run_tests;

// --- Implement these functions ---

/// Sum all elements in the slice.
fn sum_slice(_numbers: &[i32]) -> i32 {
    // TODO: iterate over the slice and sum all elements
    // Hint: .iter().sum() or a for loop
    todo!()
}

/// Return the first `n` elements of the slice.
/// If n > slice.len(), return the entire slice.
fn first_n(_slice: &[i32], _n: usize) -> &[i32] {
    // TODO: return &slice[..n] but handle the case where n > slice.len()
    todo!()
}

/// Find the maximum element in the slice, returning a reference to it.
/// Returns None if the slice is empty.
fn find_max(_slice: &[i32]) -> Option<&i32> {
    // TODO: iterate and track the max element
    // Hint: .iter().max() does exactly this
    todo!()
}

/// Return true if the slice contains the needle value.
fn contains_target(_haystack: &[i32], _needle: i32) -> bool {
    // TODO: search for needle in haystack
    // Hint: .contains(&needle) or iterate manually
    todo!()
}

/// Split the slice into two parts at the first occurrence of `value`.
/// Returns (everything before value, everything after value).
/// If value is not found, returns (entire slice, empty slice).
///
/// Example: split_at_value(&[1, 2, 3, 4, 5], 3) => (&[1, 2], &[4, 5])
fn split_at_value<'a>(_slice: &'a [i32], _value: i32) -> (&'a [i32], &'a [i32]) {
    // TODO: find the index of value, then split around it
    // Hint: use .iter().position(|&x| x == value) to find the index
    // Then return (&slice[..index], &slice[index+1..])
    todo!()
}

// --- Tests ---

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
