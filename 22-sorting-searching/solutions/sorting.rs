/// # Sorting Kata -- Solution
///
/// Four classic sorting algorithms implemented from scratch.

use kata_harness::run_tests;

fn bubble_sort(arr: &mut [i32]) {
    let n = arr.len();
    for i in 0..n {
        for j in 0..n.saturating_sub(1 + i) {
            if arr[j] > arr[j + 1] {
                arr.swap(j, j + 1);
            }
        }
    }
}

fn insertion_sort(arr: &mut [i32]) {
    for i in 1..arr.len() {
        let key = arr[i];
        let mut j = i;
        while j > 0 && arr[j - 1] > key {
            arr[j] = arr[j - 1];
            j -= 1;
        }
        arr[j] = key;
    }
}

fn merge_sort(arr: &mut [i32]) {
    let n = arr.len();
    if n <= 1 {
        return;
    }
    let mid = n / 2;
    let mut left = arr[..mid].to_vec();
    let mut right = arr[mid..].to_vec();
    merge_sort(&mut left);
    merge_sort(&mut right);

    // Merge left and right back into arr
    let (mut i, mut j, mut k) = (0, 0, 0);
    while i < left.len() && j < right.len() {
        if left[i] <= right[j] {
            arr[k] = left[i];
            i += 1;
        } else {
            arr[k] = right[j];
            j += 1;
        }
        k += 1;
    }
    while i < left.len() {
        arr[k] = left[i];
        i += 1;
        k += 1;
    }
    while j < right.len() {
        arr[k] = right[j];
        j += 1;
        k += 1;
    }
}

fn quicksort(arr: &mut [i32]) {
    let n = arr.len();
    if n <= 1 {
        return;
    }
    let pivot_idx = partition(arr);
    quicksort(&mut arr[..pivot_idx]);
    quicksort(&mut arr[pivot_idx + 1..]);
}

fn partition(arr: &mut [i32]) -> usize {
    let n = arr.len();
    let pivot = arr[n - 1];
    let mut i = 0;
    for j in 0..n - 1 {
        if arr[j] <= pivot {
            arr.swap(i, j);
            i += 1;
        }
    }
    arr.swap(i, n - 1);
    i
}

fn is_sorted(arr: &[i32]) -> bool {
    arr.windows(2).all(|w| w[0] <= w[1])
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
