/// # Queue Kata -- Solution
///
/// Generic queue using VecDeque for O(1) enqueue and dequeue.

use kata_harness::run_tests;
use std::collections::VecDeque;

struct Queue<T> {
    elements: VecDeque<T>,
}

impl<T> Queue<T> {
    fn new() -> Queue<T> {
        Queue {
            elements: VecDeque::new(),
        }
    }

    fn enqueue(&mut self, item: T) {
        self.elements.push_back(item);
    }

    fn dequeue(&mut self) -> Option<T> {
        self.elements.pop_front()
    }

    fn peek(&self) -> Option<&T> {
        self.elements.front()
    }

    fn is_empty(&self) -> bool {
        self.elements.is_empty()
    }

    fn len(&self) -> usize {
        self.elements.len()
    }
}

run_tests! {
    "Queue",

    "new queue is empty" => {
        let queue: Queue<i32> = Queue::new();
        assert!(queue.is_empty());
        assert_eq!(queue.len(), 0);
    },

    "enqueue and dequeue" => {
        let mut queue = Queue::new();
        queue.enqueue(10);
        queue.enqueue(20);
        queue.enqueue(30);
        assert_eq!(queue.dequeue(), Some(10));
        assert_eq!(queue.dequeue(), Some(20));
        assert_eq!(queue.dequeue(), Some(30));
        assert_eq!(queue.dequeue(), None);
    },

    "FIFO ordering" => {
        let mut queue = Queue::new();
        for i in 0..100 {
            queue.enqueue(i);
        }
        for i in 0..100 {
            assert_eq!(queue.dequeue(), Some(i));
        }
        assert!(queue.is_empty());
    },

    "peek returns front without removing" => {
        let mut queue = Queue::new();
        queue.enqueue(42);
        assert_eq!(queue.peek(), Some(&42));
        assert_eq!(queue.peek(), Some(&42));
        assert_eq!(queue.len(), 1);
    },

    "peek on empty queue returns None" => {
        let queue: Queue<i32> = Queue::new();
        assert_eq!(queue.peek(), None);
    },

    "len tracks size" => {
        let mut queue = Queue::new();
        assert_eq!(queue.len(), 0);
        queue.enqueue(1);
        assert_eq!(queue.len(), 1);
        queue.enqueue(2);
        assert_eq!(queue.len(), 2);
        queue.dequeue();
        assert_eq!(queue.len(), 1);
    },

    "queue with strings" => {
        let mut queue = Queue::new();
        queue.enqueue(String::from("first"));
        queue.enqueue(String::from("second"));
        queue.enqueue(String::from("third"));
        assert_eq!(queue.dequeue(), Some(String::from("first")));
        assert_eq!(queue.dequeue(), Some(String::from("second")));
        assert_eq!(queue.dequeue(), Some(String::from("third")));
    },

    "interleaved enqueue and dequeue" => {
        let mut queue = Queue::new();
        queue.enqueue(1);
        queue.enqueue(2);
        assert_eq!(queue.dequeue(), Some(1));
        queue.enqueue(3);
        assert_eq!(queue.dequeue(), Some(2));
        assert_eq!(queue.dequeue(), Some(3));
        assert!(queue.is_empty());
    },

    "dequeue on empty returns None" => {
        let mut queue: Queue<i32> = Queue::new();
        assert_eq!(queue.dequeue(), None);
        assert_eq!(queue.dequeue(), None);
    },

    "single element" => {
        let mut queue = Queue::new();
        queue.enqueue(99);
        assert_eq!(queue.peek(), Some(&99));
        assert_eq!(queue.len(), 1);
        assert!(!queue.is_empty());
        assert_eq!(queue.dequeue(), Some(99));
        assert!(queue.is_empty());
    },
}
