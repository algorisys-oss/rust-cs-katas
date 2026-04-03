/// # Heap Kata
///
/// Build a min-heap from scratch using a Vec as the backing array. Understand
/// bubble-up, bubble-down, and how a complete binary tree maps to array indices.
///
/// ## Struct:
/// ```
/// struct MinHeap { data: Vec<i32> }
/// ```
///
/// ## Functions to implement:
/// - `MinHeap::new() -> MinHeap`
/// - `MinHeap::push(&mut self, value: i32)` -- insert + bubble up
/// - `MinHeap::pop(&mut self) -> Option<i32>` -- extract min + bubble down
/// - `MinHeap::peek(&self) -> Option<&i32>`
/// - `MinHeap::len(&self) -> usize`
/// - `heap_sort(arr: &mut [i32])` -- sort using the min-heap
///
/// ## Hints:
/// - Parent of index i: (i - 1) / 2
/// - Left child of index i: 2 * i + 1
/// - Right child of index i: 2 * i + 2
/// - push: append to end, then bubble up (swap with parent while smaller)
/// - pop: swap root with last, remove last, bubble down (swap with smaller child)
/// - heap_sort: push all elements into heap, then pop them all out
///
/// ## Tests: 10

use kata_harness::run_tests;

// --- MinHeap struct ---

struct MinHeap {
    data: Vec<i32>,
}

impl MinHeap {
    /// Create a new empty min-heap.
    fn new() -> MinHeap {
        // TODO: return MinHeap with empty Vec
        todo!()
    }

    /// Insert a value into the heap.
    /// Append to the end, then bubble up to restore the heap property.
    fn push(&mut self, _value: i32) {
        // TODO: push value to self.data
        // Then bubble up: while the new element is smaller than its parent, swap
        todo!()
    }

    /// Remove and return the minimum value (the root).
    /// Swap root with the last element, remove last, then bubble down.
    fn pop(&mut self) -> Option<i32> {
        // TODO: if empty, return None
        // Swap first and last, pop last
        // Bubble down: while the root is larger than a child, swap with smaller child
        todo!()
    }

    /// Peek at the minimum value without removing it.
    fn peek(&self) -> Option<&i32> {
        // TODO: return self.data.first()
        todo!()
    }

    /// Return the number of elements in the heap.
    fn len(&self) -> usize {
        // TODO: return self.data.len()
        todo!()
    }
}

/// Sort an array in ascending order using a min-heap.
/// Push all elements into the heap, then pop them all out.
fn heap_sort(_arr: &mut [i32]) {
    // TODO: create a MinHeap, push all elements, pop them back into arr
    todo!()
}

// --- Tests ---

run_tests! {
    "Heap",

    "new creates empty heap" => {
        let h = MinHeap::new();
        assert_eq!(h.len(), 0);
        assert_eq!(h.peek(), None);
    },

    "push and peek" => {
        let mut h = MinHeap::new();
        h.push(5);
        assert_eq!(h.peek(), Some(&5));
        h.push(3);
        assert_eq!(h.peek(), Some(&3));
        h.push(7);
        assert_eq!(h.peek(), Some(&3));
    },

    "push maintains min at root" => {
        let mut h = MinHeap::new();
        h.push(10);
        h.push(20);
        h.push(5);
        h.push(1);
        assert_eq!(h.peek(), Some(&1));
        assert_eq!(h.len(), 4);
    },

    "pop returns minimum" => {
        let mut h = MinHeap::new();
        h.push(5);
        h.push(3);
        h.push(7);
        assert_eq!(h.pop(), Some(3));
        assert_eq!(h.pop(), Some(5));
        assert_eq!(h.pop(), Some(7));
        assert_eq!(h.pop(), None);
    },

    "pop from empty heap" => {
        let mut h = MinHeap::new();
        assert_eq!(h.pop(), None);
    },

    "push and pop interleaved" => {
        let mut h = MinHeap::new();
        h.push(10);
        h.push(5);
        assert_eq!(h.pop(), Some(5));
        h.push(3);
        h.push(8);
        assert_eq!(h.pop(), Some(3));
        assert_eq!(h.pop(), Some(8));
        assert_eq!(h.pop(), Some(10));
    },

    "len tracks size" => {
        let mut h = MinHeap::new();
        assert_eq!(h.len(), 0);
        h.push(1);
        assert_eq!(h.len(), 1);
        h.push(2);
        assert_eq!(h.len(), 2);
        h.pop();
        assert_eq!(h.len(), 1);
    },

    "heap_sort basic" => {
        let mut arr = [5, 3, 8, 1, 2];
        heap_sort(&mut arr);
        assert_eq!(arr, [1, 2, 3, 5, 8]);
    },

    "heap_sort with duplicates" => {
        let mut arr = [4, 2, 4, 1, 2];
        heap_sort(&mut arr);
        assert_eq!(arr, [1, 2, 2, 4, 4]);
    },

    "heap_sort empty and single" => {
        let mut empty: [i32; 0] = [];
        heap_sort(&mut empty);
        assert_eq!(empty, []);
        let mut single = [42];
        heap_sort(&mut single);
        assert_eq!(single, [42]);
    },
}
