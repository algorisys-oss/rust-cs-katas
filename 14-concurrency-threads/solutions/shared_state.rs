/// # Shared State Kata — Solutions
///
/// Reference implementations using Arc<Mutex<T>> and scoped threads.

use kata_harness::run_tests;
use std::sync::{Arc, Mutex};
use std::thread;

/// Spawn `num_threads` threads, each incrementing a shared counter
/// `increments_per_thread` times. Return the final count.
fn concurrent_counter(num_threads: usize, increments_per_thread: usize) -> usize {
    let counter = Arc::new(Mutex::new(0usize));
    let mut handles = Vec::with_capacity(num_threads);

    for _ in 0..num_threads {
        let counter = Arc::clone(&counter);
        let handle = thread::spawn(move || {
            for _ in 0..increments_per_thread {
                let mut num = counter.lock().unwrap();
                *num += 1;
            }
        });
        handles.push(handle);
    }

    for handle in handles {
        handle.join().unwrap();
    }

    let result = *counter.lock().unwrap();
    result
}

/// Each thread pushes values into a shared Vec.
/// Thread `t` pushes values: t * items_per_thread + 0, t * items_per_thread + 1, ...
/// Return the sorted Vec.
fn concurrent_vec_push(num_threads: usize, items_per_thread: usize) -> Vec<usize> {
    let vec = Arc::new(Mutex::new(Vec::new()));
    let mut handles = Vec::with_capacity(num_threads);

    for t in 0..num_threads {
        let vec = Arc::clone(&vec);
        let handle = thread::spawn(move || {
            for i in 0..items_per_thread {
                let mut v = vec.lock().unwrap();
                v.push(t * items_per_thread + i);
            }
        });
        handles.push(handle);
    }

    for handle in handles {
        handle.join().unwrap();
    }

    let mut result = Arc::try_unwrap(vec).unwrap().into_inner().unwrap();
    result.sort();
    result
}

/// Search for `target` in `data` using parallel threads.
/// Return Some(index) of any occurrence, or None if not found.
fn parallel_find(data: &[i32], target: i32) -> Option<usize> {
    if data.is_empty() {
        return None;
    }

    let num_threads = 4.min(data.len());
    let chunk_size = (data.len() + num_threads - 1) / num_threads;

    thread::scope(|s| {
        let handles: Vec<_> = data
            .chunks(chunk_size)
            .enumerate()
            .map(|(chunk_idx, chunk)| {
                let offset = chunk_idx * chunk_size;
                s.spawn(move || {
                    for (i, &val) in chunk.iter().enumerate() {
                        if val == target {
                            return Some(offset + i);
                        }
                    }
                    None
                })
            })
            .collect();

        handles
            .into_iter()
            .filter_map(|h| h.join().unwrap())
            .next()
    })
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
