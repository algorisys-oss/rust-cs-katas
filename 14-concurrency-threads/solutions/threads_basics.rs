/// # Threads Basics Kata — Solutions
///
/// Reference implementations using std::thread::scope for safe borrowing
/// and std::thread::spawn for owned data.

use kata_harness::run_tests;
use std::thread;

/// Split `numbers` into chunks, sum each chunk in a thread, combine results.
fn parallel_sum(numbers: &[i64]) -> i64 {
    if numbers.is_empty() {
        return 0;
    }

    let num_threads = 4.min(numbers.len());
    let chunk_size = (numbers.len() + num_threads - 1) / num_threads;

    thread::scope(|s| {
        let handles: Vec<_> = numbers
            .chunks(chunk_size)
            .map(|chunk| s.spawn(|| chunk.iter().sum::<i64>()))
            .collect();

        handles.into_iter().map(|h| h.join().unwrap()).sum()
    })
}

/// Apply function `f` to each item in parallel. Return results in original order.
fn parallel_map(items: Vec<i32>, f: fn(i32) -> i32) -> Vec<i32> {
    thread::scope(|s| {
        let handles: Vec<_> = items
            .iter()
            .map(|&item| s.spawn(move || f(item)))
            .collect();

        handles.into_iter().map(|h| h.join().unwrap()).collect()
    })
}

/// Spawn `n` threads using thread::spawn. Each thread returns its index.
/// Collect all results into a sorted Vec.
fn spawn_and_collect(n: usize) -> Vec<usize> {
    let handles: Vec<_> = (0..n)
        .map(|i| thread::spawn(move || i))
        .collect();

    let mut results: Vec<usize> = handles
        .into_iter()
        .map(|h| h.join().unwrap())
        .collect();

    results.sort();
    results
}

run_tests! {
    "Threads Basics",

    // --- parallel_sum tests ---
    "parallel_sum: empty slice" => {
        assert_eq!(parallel_sum(&[]), 0);
    },
    "parallel_sum: single element" => {
        assert_eq!(parallel_sum(&[42]), 42);
    },
    "parallel_sum: small array" => {
        assert_eq!(parallel_sum(&[1, 2, 3, 4, 5]), 15);
    },
    "parallel_sum: larger array" => {
        let nums: Vec<i64> = (1..=100).collect();
        assert_eq!(parallel_sum(&nums), 5050);
    },

    // --- parallel_map tests ---
    "parallel_map: empty vec" => {
        let result = parallel_map(vec![], |x| x * 2);
        assert_eq!(result, vec![]);
    },
    "parallel_map: double each element" => {
        let result = parallel_map(vec![1, 2, 3, 4], |x| x * 2);
        assert_eq!(result, vec![2, 4, 6, 8]);
    },
    "parallel_map: square each element" => {
        let result = parallel_map(vec![1, 2, 3, 4, 5], |x| x * x);
        assert_eq!(result, vec![1, 4, 9, 16, 25]);
    },

    // --- spawn_and_collect tests ---
    "spawn_and_collect: zero threads" => {
        assert_eq!(spawn_and_collect(0), vec![]);
    },
    "spawn_and_collect: 5 threads" => {
        let result = spawn_and_collect(5);
        assert_eq!(result, vec![0, 1, 2, 3, 4]);
    },
    "spawn_and_collect: 20 threads" => {
        let result = spawn_and_collect(20);
        let expected: Vec<usize> = (0..20).collect();
        assert_eq!(result, expected);
    },
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_parallel_sum_basic() {
        assert_eq!(parallel_sum(&[1, 2, 3, 4, 5]), 15);
    }

    #[test]
    fn test_parallel_sum_large() {
        let nums: Vec<i64> = (1..=1000).collect();
        assert_eq!(parallel_sum(&nums), 500_500);
    }

    #[test]
    fn test_parallel_map_double() {
        assert_eq!(parallel_map(vec![10, 20, 30], |x| x * 2), vec![20, 40, 60]);
    }

    #[test]
    fn test_parallel_map_preserves_order() {
        let input: Vec<i32> = (0..50).collect();
        let expected: Vec<i32> = (0..50).map(|x| x + 1).collect();
        assert_eq!(parallel_map(input, |x| x + 1), expected);
    }

    #[test]
    fn test_spawn_and_collect() {
        assert_eq!(spawn_and_collect(10), (0..10).collect::<Vec<_>>());
    }
}
