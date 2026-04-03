/// # Channels Kata
///
/// Practice message passing with `std::sync::mpsc` channels.
/// Channels transfer ownership of values between threads — an alternative
/// to shared state that avoids locks entirely.
///
/// ## Functions to implement:
/// - `producer_consumer(items: Vec<i32>) -> Vec<i32>` — send each item through
///   a channel, the receiver doubles each value and collects them.
///
/// - `multi_producer(num_producers: usize, items_per: usize) -> Vec<i32>` —
///   multiple producer threads each send their range of values through cloned
///   senders. One receiver collects all values. Return sorted results.
///
/// - `pipeline(input: Vec<i32>) -> Vec<String>` — two-stage pipeline:
///   Stage 1 reads from input channel and doubles each value, sending to stage 2.
///   Stage 2 converts each i32 to a String. Return the final Vec<String>.
///
/// ## Hints:
/// - `mpsc::channel()` returns (Sender<T>, Receiver<T>)
/// - `tx.send(value).unwrap()` sends a value (moves ownership)
/// - `rx.recv().unwrap()` blocks until a value arrives
/// - `rx.iter()` iterates until all senders are dropped
/// - Clone the sender with `tx.clone()` for multiple producers
/// - Drop the original sender after cloning so the receiver knows when to stop
/// - Sort results when collection order is nondeterministic
///
/// ## Tests: 10

use kata_harness::run_tests;
use std::sync::mpsc;
use std::thread;

/// Send each item through a channel. The receiver doubles each value.
/// Return the doubled values in order.
fn producer_consumer(items: Vec<i32>) -> Vec<i32> {
    // TODO: Create a channel with mpsc::channel()
    // TODO: Spawn a producer thread that sends each item
    // TODO: Receive all values, double them, collect into Vec
    // TODO: (Or: double in the producer, collect in receiver — either works)
    todo!()
}

/// Multiple producer threads send values through cloned senders.
/// Producer `p` sends values: p * items_per + 0, p * items_per + 1, ...
/// Return all received values, sorted.
fn multi_producer(num_producers: usize, items_per: usize) -> Vec<i32> {
    // TODO: Create a channel
    // TODO: Spawn num_producers threads, each with a cloned sender
    // TODO: Drop the original sender so receiver knows when all are done
    // TODO: Collect from receiver, sort, return
    todo!()
}

/// Two-stage processing pipeline:
/// Stage 1: receives i32 values, doubles them, sends to stage 2
/// Stage 2: receives i32 values, converts to String, collects results
/// Return the final Vec<String> in the order received.
fn pipeline(input: Vec<i32>) -> Vec<String> {
    // TODO: Create two channels: (tx1, rx1) and (tx2, rx2)
    // TODO: Spawn producer thread: sends each input value through tx1
    // TODO: Spawn stage 1 thread: receives from rx1, doubles, sends through tx2
    // TODO: Main thread (or stage 2 thread): receives from rx2, converts to String
    // TODO: Return collected strings
    todo!()
}

run_tests! {
    "Channels",

    // --- producer_consumer tests ---
    "producer_consumer: empty input" => {
        assert_eq!(producer_consumer(vec![]), Vec::<i32>::new());
    },
    "producer_consumer: basic doubling" => {
        assert_eq!(producer_consumer(vec![1, 2, 3, 4, 5]), vec![2, 4, 6, 8, 10]);
    },
    "producer_consumer: negative numbers" => {
        assert_eq!(producer_consumer(vec![-1, 0, 1]), vec![-2, 0, 2]);
    },

    // --- multi_producer tests ---
    "multi_producer: single producer" => {
        let result = multi_producer(1, 3);
        assert_eq!(result, vec![0, 1, 2]);
    },
    "multi_producer: three producers, two items each" => {
        let result = multi_producer(3, 2);
        assert_eq!(result, vec![0, 1, 2, 3, 4, 5]);
    },
    "multi_producer: zero producers" => {
        let result = multi_producer(0, 5);
        assert_eq!(result, Vec::<i32>::new());
    },
    "multi_producer: five producers, three items each" => {
        let result = multi_producer(5, 3);
        let expected: Vec<i32> = (0..15).collect();
        assert_eq!(result, expected);
    },

    // --- pipeline tests ---
    "pipeline: empty input" => {
        assert_eq!(pipeline(vec![]), Vec::<String>::new());
    },
    "pipeline: basic pipeline" => {
        let result = pipeline(vec![1, 2, 3]);
        assert_eq!(result, vec!["2", "4", "6"]);
    },
    "pipeline: larger input" => {
        let result = pipeline(vec![5, 10, 15, 20]);
        assert_eq!(result, vec!["10", "20", "30", "40"]);
    },
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_producer_consumer_large() {
        let input: Vec<i32> = (1..=100).collect();
        let expected: Vec<i32> = (1..=100).map(|x| x * 2).collect();
        assert_eq!(producer_consumer(input), expected);
    }

    #[test]
    fn test_multi_producer_values_complete() {
        let result = multi_producer(4, 4);
        assert_eq!(result.len(), 16);
        assert_eq!(result, (0..16).collect::<Vec<i32>>());
    }

    #[test]
    fn test_pipeline_preserves_order() {
        let result = pipeline(vec![1, 2, 3, 4, 5]);
        assert_eq!(result, vec!["2", "4", "6", "8", "10"]);
    }
}
