/// # Binary Search Kata -- Solution
///
/// Binary search and its variations.

use kata_harness::run_tests;

fn binary_search(arr: &[i32], target: i32) -> Option<usize> {
    if arr.is_empty() {
        return None;
    }
    let mut lo: usize = 0;
    let mut hi: usize = arr.len() - 1;
    while lo <= hi {
        let mid = lo + (hi - lo) / 2;
        if arr[mid] == target {
            return Some(mid);
        } else if arr[mid] < target {
            lo = mid + 1;
        } else {
            if mid == 0 {
                break;
            }
            hi = mid - 1;
        }
    }
    None
}

fn lower_bound(arr: &[i32], target: i32) -> usize {
    let mut lo: usize = 0;
    let mut hi: usize = arr.len();
    while lo < hi {
        let mid = lo + (hi - lo) / 2;
        if arr[mid] < target {
            lo = mid + 1;
        } else {
            hi = mid;
        }
    }
    lo
}

fn upper_bound(arr: &[i32], target: i32) -> usize {
    let mut lo: usize = 0;
    let mut hi: usize = arr.len();
    while lo < hi {
        let mid = lo + (hi - lo) / 2;
        if arr[mid] <= target {
            lo = mid + 1;
        } else {
            hi = mid;
        }
    }
    lo
}

fn count_occurrences(arr: &[i32], target: i32) -> usize {
    upper_bound(arr, target) - lower_bound(arr, target)
}

fn closest_value(arr: &[i32], target: i32) -> Option<i32> {
    if arr.is_empty() {
        return None;
    }
    let pos = lower_bound(arr, target);
    if pos == 0 {
        return Some(arr[0]);
    }
    if pos == arr.len() {
        return Some(arr[arr.len() - 1]);
    }
    // Compare arr[pos-1] and arr[pos]
    let left = arr[pos - 1];
    let right = arr[pos];
    if (target - left) <= (right - target) {
        Some(left)
    } else {
        Some(right)
    }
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
        assert_eq!(closest_value(&[1, 3, 5, 7, 9], 4), Some(3));
    },

    "closest_value empty" => {
        assert_eq!(closest_value(&[], 5), None);
    },
}
