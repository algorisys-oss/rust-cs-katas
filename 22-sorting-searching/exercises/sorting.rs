/// # Sorting Kata
///
/// Implement four classic sorting algorithms from scratch, plus a helper to
/// verify that an array is sorted.
///
/// ## Functions to implement:
/// - `bubble_sort(arr: &mut [i32])`
/// - `insertion_sort(arr: &mut [i32])`
/// - `merge_sort(arr: &mut [i32])` -- recursive, uses auxiliary space
/// - `quicksort(arr: &mut [i32])` -- recursive, with partition helper
/// - `is_sorted(arr: &[i32]) -> bool`
///
/// ## Hints:
/// - bubble_sort: nested loops, swap adjacent if out of order
/// - insertion_sort: for each element, shift larger elements right
/// - merge_sort: split in half, recurse, merge with temp Vec
/// - quicksort: pick last element as pivot, partition, recurse on halves
/// - is_sorted: check arr[i] <= arr[i+1] for all consecutive pairs
///
/// ## Tests: 12

use kata_harness::run_tests;

/// Bubble sort: repeatedly swap adjacent out-of-order elements.
fn bubble_sort(_arr: &mut [i32]) {
    // TODO: outer loop for passes, inner loop for comparisons
    // Swap arr[j] and arr[j+1] if arr[j] > arr[j+1]
    todo!()
}

/// Insertion sort: build sorted portion by inserting one element at a time.
fn insertion_sort(_arr: &mut [i32]) {
    // TODO: for each element from index 1, shift larger elements right,
    // then place the current element in its correct position
    todo!()
}

/// Merge sort: divide in half, recursively sort, merge the halves.
fn merge_sort(_arr: &mut [i32]) {
    // TODO: base case: length <= 1
    // Split into left and right halves (copy into temp Vecs)
    // Recursively sort each half
    // Merge back into arr using two pointers
    todo!()
}

/// Quicksort: partition around a pivot, recursively sort each side.
fn quicksort(_arr: &mut [i32]) {
    // TODO: base case: length <= 1
    // Call partition to get pivot index
    // Recursively sort elements before and after the pivot
    todo!()
}

/// Check whether a slice is sorted in non-decreasing order.
fn is_sorted(_arr: &[i32]) -> bool {
    // TODO: check that arr[i] <= arr[i+1] for all consecutive pairs
    todo!()
}

// --- Tests ---

run_tests! {
    "Sorting",

    "is_sorted on sorted array" => {
        assert!(is_sorted(&[1, 2, 3, 4, 5]));
    },

    "is_sorted on unsorted array" => {
        assert!(!is_sorted(&[3, 1, 2]));
    },

    "is_sorted on empty and single" => {
        assert!(is_sorted(&[]));
        assert!(is_sorted(&[42]));
    },

    "bubble_sort basic" => {
        let mut arr = [5, 3, 8, 1, 2];
        bubble_sort(&mut arr);
        assert_eq!(arr, [1, 2, 3, 5, 8]);
    },

    "bubble_sort already sorted" => {
        let mut arr = [1, 2, 3];
        bubble_sort(&mut arr);
        assert_eq!(arr, [1, 2, 3]);
    },

    "insertion_sort basic" => {
        let mut arr = [5, 3, 8, 1, 2];
        insertion_sort(&mut arr);
        assert_eq!(arr, [1, 2, 3, 5, 8]);
    },

    "insertion_sort with duplicates" => {
        let mut arr = [4, 2, 4, 1, 2];
        insertion_sort(&mut arr);
        assert_eq!(arr, [1, 2, 2, 4, 4]);
    },

    "merge_sort basic" => {
        let mut arr = [5, 3, 8, 1, 2];
        merge_sort(&mut arr);
        assert_eq!(arr, [1, 2, 3, 5, 8]);
    },

    "merge_sort with negatives" => {
        let mut arr = [3, -1, 0, -5, 2];
        merge_sort(&mut arr);
        assert_eq!(arr, [-5, -1, 0, 2, 3]);
    },

    "quicksort basic" => {
        let mut arr = [5, 3, 8, 1, 2];
        quicksort(&mut arr);
        assert_eq!(arr, [1, 2, 3, 5, 8]);
    },

    "quicksort single and empty" => {
        let mut empty: [i32; 0] = [];
        quicksort(&mut empty);
        assert_eq!(empty, []);
        let mut single = [1];
        quicksort(&mut single);
        assert_eq!(single, [1]);
    },

    "quicksort larger array" => {
        let mut arr = [10, 9, 8, 7, 6, 5, 4, 3, 2, 1];
        quicksort(&mut arr);
        assert!(is_sorted(&arr));
        assert_eq!(arr, [1, 2, 3, 4, 5, 6, 7, 8, 9, 10]);
    },
}
