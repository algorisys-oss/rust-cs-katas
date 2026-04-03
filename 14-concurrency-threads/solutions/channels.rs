/// # Channels Kata — Solutions
///
/// Reference implementations using std::sync::mpsc for message passing.

use kata_harness::run_tests;
use std::sync::mpsc;
use std::thread;

/// Send each item through a channel. The receiver doubles each value.
fn producer_consumer(items: Vec<i32>) -> Vec<i32> {
    let (tx, rx) = mpsc::channel();

    thread::spawn(move || {
        for item in items {
            tx.send(item).unwrap();
        }
        // tx is dropped here, closing the channel
    });

    rx.iter().map(|v| v * 2).collect()
}

/// Multiple producer threads send values through cloned senders.
/// Producer `p` sends values: p * items_per + 0, p * items_per + 1, ...
fn multi_producer(num_producers: usize, items_per: usize) -> Vec<i32> {
    let (tx, rx) = mpsc::channel();

    for p in 0..num_producers {
        let tx = tx.clone();
        thread::spawn(move || {
            for i in 0..items_per {
                tx.send((p * items_per + i) as i32).unwrap();
            }
        });
    }

    // Drop the original sender so the receiver knows when all producers are done
    drop(tx);

    let mut results: Vec<i32> = rx.iter().collect();
    results.sort();
    results
}

/// Two-stage processing pipeline:
/// Stage 1: doubles values. Stage 2: converts to String.
fn pipeline(input: Vec<i32>) -> Vec<String> {
    let (tx1, rx1) = mpsc::channel();
    let (tx2, rx2) = mpsc::channel();

    // Producer: send input values into stage 1
    thread::spawn(move || {
        for val in input {
            tx1.send(val).unwrap();
        }
    });

    // Stage 1: double each value, send to stage 2
    thread::spawn(move || {
        for val in rx1.iter() {
            tx2.send(val * 2).unwrap();
        }
    });

    // Stage 2 (main thread): convert to String
    rx2.iter().map(|v| v.to_string()).collect()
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
