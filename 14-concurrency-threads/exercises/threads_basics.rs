/// # Threads Basics Kata
///
/// Practice spawning threads, collecting results, and using scoped threads
/// to safely borrow data across thread boundaries.
///
/// ## Functions to implement:
/// - `parallel_sum(numbers: &[i64]) -> i64` — split slice into chunks, sum each
///   chunk in a separate thread, combine the partial sums. Use `std::thread::scope`.
/// - `parallel_map(items: Vec<i32>, f: fn(i32) -> i32) -> Vec<i32>` — apply `f`
///   to each item in parallel using scoped threads. Return results in original order.
/// - `spawn_and_collect(n: usize) -> Vec<usize>` — spawn `n` threads, each returns
///   its index (0..n). Collect and return sorted results.
///
/// ## Hints:
/// - `std::thread::scope(|s| { s.spawn(|| ...); })` lets threads borrow from parent
/// - `chunks()` splits a slice into sub-slices of a given size
/// - For parallel_map, spawn one thread per item (or per chunk) inside a scope
/// - For spawn_and_collect, use `thread::spawn` with `move`, then `join()` each handle
/// - Sort results when thread execution order is nondeterministic
///
/// ## Tests: 10

use kata_harness::run_tests;
use std::thread;

/// Split `numbers` into chunks, sum each chunk in a thread, combine results.
/// Use `std::thread::scope` so threads can borrow the slice.
fn parallel_sum(numbers: &[i64]) -> i64 {
    // TODO: Split numbers into chunks (e.g., 4 chunks or by thread count)
    // TODO: Use thread::scope to spawn a thread per chunk
    // TODO: Each thread computes its chunk's sum
    // TODO: Collect partial sums and add them together
    todo!()
}

/// Apply function `f` to each item in parallel. Return results in original order.
/// Use scoped threads so we can borrow from the parent scope.
fn parallel_map(items: Vec<i32>, f: fn(i32) -> i32) -> Vec<i32> {
    // TODO: Use thread::scope to spawn a thread for each item (or chunk)
    // TODO: Each thread applies f to its item(s)
    // TODO: Collect results maintaining original order
    todo!()
}

/// Spawn `n` threads using thread::spawn (not scoped). Each thread returns its index.
/// Collect all results into a sorted Vec.
fn spawn_and_collect(n: usize) -> Vec<usize> {
    // TODO: Create a Vec to hold JoinHandles
    // TODO: Spawn n threads, each capturing its index with move
    // TODO: Join all handles and collect results
    // TODO: Sort the results (thread order is nondeterministic)
    todo!()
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
