/// # Heap Kata -- Solution
///
/// A min-heap built from scratch using a Vec.

use kata_harness::run_tests;

struct MinHeap {
    data: Vec<i32>,
}

impl MinHeap {
    fn new() -> MinHeap {
        MinHeap { data: Vec::new() }
    }

    fn push(&mut self, value: i32) {
        self.data.push(value);
        // Bubble up
        let mut i = self.data.len() - 1;
        while i > 0 {
            let parent = (i - 1) / 2;
            if self.data[i] < self.data[parent] {
                self.data.swap(i, parent);
                i = parent;
            } else {
                break;
            }
        }
    }

    fn pop(&mut self) -> Option<i32> {
        if self.data.is_empty() {
            return None;
        }
        let n = self.data.len();
        self.data.swap(0, n - 1);
        let min = self.data.pop();

        // Bubble down
        let mut i = 0;
        let n = self.data.len();
        loop {
            let left = 2 * i + 1;
            let right = 2 * i + 2;
            let mut smallest = i;

            if left < n && self.data[left] < self.data[smallest] {
                smallest = left;
            }
            if right < n && self.data[right] < self.data[smallest] {
                smallest = right;
            }
            if smallest == i {
                break;
            }
            self.data.swap(i, smallest);
            i = smallest;
        }

        min
    }

    fn peek(&self) -> Option<&i32> {
        self.data.first()
    }

    fn len(&self) -> usize {
        self.data.len()
    }
}

fn heap_sort(arr: &mut [i32]) {
    let mut heap = MinHeap::new();
    for &val in arr.iter() {
        heap.push(val);
    }
    for slot in arr.iter_mut() {
        *slot = heap.pop().unwrap();
    }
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
