/// # Binary Search Kata
///
/// Implement binary search and its variations. These are fundamental algorithms
/// that appear everywhere: databases, standard libraries, competitive programming.
///
/// ## Functions to implement:
/// - `binary_search(arr: &[i32], target: i32) -> Option<usize>`
/// - `lower_bound(arr: &[i32], target: i32) -> usize` -- first pos for insertion
/// - `upper_bound(arr: &[i32], target: i32) -> usize` -- past-the-end pos
/// - `count_occurrences(arr: &[i32], target: i32) -> usize` -- using bounds
/// - `closest_value(arr: &[i32], target: i32) -> Option<i32>` -- nearest value
///
/// ## Hints:
/// - binary_search: classic lo/hi with mid = lo + (hi - lo) / 2
/// - lower_bound: binary search that finds the leftmost insertion point
///   (first index where arr[index] >= target)
/// - upper_bound: binary search that finds the rightmost insertion point
///   (first index where arr[index] > target)
/// - count_occurrences: upper_bound(target) - lower_bound(target)
/// - closest_value: binary search to find insertion point, then compare
///   neighbors
///
/// ## Tests: 12

use kata_harness::run_tests;

/// Classic binary search: find the index of `target` in a sorted slice.
/// Returns None if the target is not found.
fn binary_search(_arr: &[i32], _target: i32) -> Option<usize> {
    // TODO: use lo and hi pointers, compute mid, compare and narrow
    todo!()
}

/// Return the first index where `target` could be inserted to keep the
/// array sorted. This is the index of the first element >= target.
/// If all elements are less than target, returns arr.len().
fn lower_bound(_arr: &[i32], _target: i32) -> usize {
    // TODO: binary search variant -- when arr[mid] >= target, move hi left
    todo!()
}

/// Return the first index *past* all elements equal to `target`.
/// This is the index of the first element > target.
/// If all elements are <= target, returns arr.len().
fn upper_bound(_arr: &[i32], _target: i32) -> usize {
    // TODO: binary search variant -- when arr[mid] > target, move hi left
    todo!()
}

/// Count how many times `target` appears in the sorted slice.
/// Uses lower_bound and upper_bound for O(log n) performance.
fn count_occurrences(_arr: &[i32], _target: i32) -> usize {
    // TODO: upper_bound(target) - lower_bound(target)
    todo!()
}

/// Find the value in the sorted slice that is closest to `target`.
/// If the slice is empty, returns None.
/// If two values are equally close, return the smaller one.
fn closest_value(_arr: &[i32], _target: i32) -> Option<i32> {
    // TODO: find the insertion point with lower_bound,
    // then compare the element at that index and the one before it
    todo!()
}

// --- Tests ---

run_tests! {
    "Binary Search",

    "binary_search finds element" => {
        assert_eq!(binary_search(&[1, 3, 5, 7, 9], 5), Some(2));
    },

    "binary_search first element" => {
        assert_eq!(binary_search(&[1, 3, 5, 7, 9], 1), Some(0));
    },

    "binary_search last element" => {
        assert_eq!(binary_search(&[1, 3, 5, 7, 9], 9), Some(4));
    },

    "binary_search not found" => {
        assert_eq!(binary_search(&[1, 3, 5, 7, 9], 4), None);
    },

    "binary_search empty array" => {
        assert_eq!(binary_search(&[], 1), None);
    },

    "lower_bound basic" => {
        assert_eq!(lower_bound(&[1, 3, 3, 3, 5, 7], 3), 1);
    },

    "lower_bound target not present" => {
        assert_eq!(lower_bound(&[1, 3, 5, 7], 4), 2);
    },

    "upper_bound basic" => {
        assert_eq!(upper_bound(&[1, 3, 3, 3, 5, 7], 3), 4);
    },

    "upper_bound target not present" => {
        assert_eq!(upper_bound(&[1, 3, 5, 7], 4), 2);
    },

    "count_occurrences multiple" => {
        assert_eq!(count_occurrences(&[1, 3, 3, 3, 5, 7], 3), 3);
    },

    "count_occurrences zero" => {
        assert_eq!(count_occurrences(&[1, 3, 5, 7], 4), 0);
    },

    "closest_value exact match" => {
        assert_eq!(closest_value(&[1, 3, 5, 7, 9], 5), Some(5));
    },

    "closest_value between values" => {
        // 4 is between 3 and 5; 3 is closer (distance 1 vs 1 -- tie, pick smaller)
        assert_eq!(closest_value(&[1, 3, 5, 7, 9], 4), Some(3));
    },

    "closest_value empty" => {
        assert_eq!(closest_value(&[], 5), None);
    },
}
