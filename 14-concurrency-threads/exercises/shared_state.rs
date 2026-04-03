/// # Shared State Kata
///
/// Practice using Arc<Mutex<T>> for shared mutable state across threads,
/// and scoped threads for parallel searching.
///
/// ## Functions to implement:
/// - `concurrent_counter(num_threads: usize, increments_per_thread: usize) -> usize`
///   Spawn `num_threads` threads, each incrementing a shared counter
///   `increments_per_thread` times. Return the final count.
///   Use Arc<Mutex<usize>>.
///
/// - `concurrent_vec_push(num_threads: usize, items_per_thread: usize) -> Vec<usize>`
///   Each thread pushes its (thread_index * items_per_thread + item_index) values
///   into a shared Vec. Return the sorted Vec.
///   Use Arc<Mutex<Vec<usize>>>.
///
/// - `parallel_find(data: &[i32], target: i32) -> Option<usize>`
///   Search for `target` in `data` using multiple threads. Return Some(index)
///   of any occurrence, or None. Use scoped threads.
///
/// ## Hints:
/// - `Arc::clone(&arc)` to get another handle to the same data
/// - `mutex.lock().unwrap()` to acquire the lock
/// - The MutexGuard unlocks automatically when dropped (RAII)
/// - For concurrent_vec_push, sort the final result (thread order is nondeterministic)
/// - For parallel_find, split data into chunks and search each chunk in a thread
///
/// ## Tests: 10

use kata_harness::run_tests;
use std::sync::{Arc, Mutex};
use std::thread;

/// Spawn `num_threads` threads, each incrementing a shared counter
/// `increments_per_thread` times. Return the final count.
fn concurrent_counter(num_threads: usize, increments_per_thread: usize) -> usize {
    // TODO: Create an Arc<Mutex<usize>> initialized to 0
    // TODO: Spawn num_threads threads
    // TODO: Each thread: loop increments_per_thread times, lock and increment
    // TODO: Join all threads, return final value
    todo!()
}

/// Each thread pushes values into a shared Vec.
/// Thread `t` pushes values: t * items_per_thread + 0, t * items_per_thread + 1, ...
/// Return the sorted Vec.
fn concurrent_vec_push(num_threads: usize, items_per_thread: usize) -> Vec<usize> {
    // TODO: Create an Arc<Mutex<Vec<usize>>>
    // TODO: Spawn num_threads threads
    // TODO: Each thread pushes its range of values
    // TODO: Join all, sort, return
    todo!()
}

/// Search for `target` in `data` using parallel threads.
/// Return Some(index) of any occurrence, or None if not found.
/// Use scoped threads to borrow the slice.
fn parallel_find(data: &[i32], target: i32) -> Option<usize> {
    // TODO: Split data into chunks (e.g., 4 chunks)
    // TODO: Use thread::scope to search each chunk in parallel
    // TODO: Each thread returns Some(global_index) if found, None otherwise
    // TODO: Collect results and return the first Some
    todo!()
}

run_tests! {
    "Shared State",

    // --- concurrent_counter tests ---
    "concurrent_counter: single thread, 100 increments" => {
        assert_eq!(concurrent_counter(1, 100), 100);
    },
    "concurrent_counter: 10 threads, 100 increments each" => {
        assert_eq!(concurrent_counter(10, 100), 1000);
    },
    "concurrent_counter: 4 threads, 1000 increments each" => {
        assert_eq!(concurrent_counter(4, 1000), 4000);
    },
    "concurrent_counter: zero threads" => {
        assert_eq!(concurrent_counter(0, 100), 0);
    },

    // --- concurrent_vec_push tests ---
    "concurrent_vec_push: single thread, 5 items" => {
        let result = concurrent_vec_push(1, 5);
        assert_eq!(result, vec![0, 1, 2, 3, 4]);
    },
    "concurrent_vec_push: 3 threads, 3 items each" => {
        let result = concurrent_vec_push(3, 3);
        assert_eq!(result, vec![0, 1, 2, 3, 4, 5, 6, 7, 8]);
    },
    "concurrent_vec_push: zero threads" => {
        let result = concurrent_vec_push(0, 5);
        assert_eq!(result, vec![]);
    },

    // --- parallel_find tests ---
    "parallel_find: target present" => {
        let data = vec![10, 20, 30, 40, 50, 60, 70, 80];
        let result = parallel_find(&data, 50);
        assert_eq!(result, Some(4));
    },
    "parallel_find: target absent" => {
        let data = vec![10, 20, 30, 40, 50];
        let result = parallel_find(&data, 99);
        assert_eq!(result, None);
    },
    "parallel_find: empty slice" => {
        let result = parallel_find(&[], 42);
        assert_eq!(result, None);
    },
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_concurrent_counter_stress() {
        assert_eq!(concurrent_counter(8, 10_000), 80_000);
    }

    #[test]
    fn test_concurrent_vec_push_all_values_present() {
        let result = concurrent_vec_push(4, 4);
        assert_eq!(result.len(), 16);
        assert_eq!(result, (0..16).collect::<Vec<_>>());
    }

    #[test]
    fn test_parallel_find_first_element() {
        assert_eq!(parallel_find(&[42, 1, 2, 3], 42), Some(0));
    }

    #[test]
    fn test_parallel_find_last_element() {
        assert_eq!(parallel_find(&[1, 2, 3, 42], 42), Some(3));
    }
}
