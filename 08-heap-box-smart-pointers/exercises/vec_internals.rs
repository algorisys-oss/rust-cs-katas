/// # Vec Internals Kata
///
/// Build a simplified Vec wrapper to understand the Vec<T> API from the inside.
/// MyVec wraps a standard Vec<i32> -- the goal is to understand each operation,
/// not to implement raw memory management (that comes in Module 11).
///
/// ## Functions to implement:
/// - `MyVec::new() -> MyVec` -- create empty vec
/// - `MyVec::push(&mut self, value: i32)` -- add to end
/// - `MyVec::pop(&mut self) -> Option<i32>` -- remove from end
/// - `MyVec::get(&self, index: usize) -> Option<&i32>` -- safe index access
/// - `MyVec::len(&self) -> usize` -- number of elements
/// - `MyVec::is_empty(&self) -> bool` -- true if len == 0
/// - `MyVec::contains(&self, value: &i32) -> bool` -- linear search
/// - `MyVec::reverse(&mut self)` -- reverse in place
///
/// ## Hints:
/// - Delegate to the inner Vec's methods where possible
/// - `Vec::get(index)` returns `Option<&T>`
/// - `Vec::contains(&value)` does linear search
/// - `Vec::reverse()` reverses in place
/// - Think about what each method does to (ptr, len, cap) under the hood
///
/// ## Tests: 12

use kata_harness::run_tests;

// --- Implement this struct and its methods ---

struct MyVec {
    data: Vec<i32>,
}

impl MyVec {
    /// Create a new, empty MyVec.
    /// Internally: ptr is dangling, len = 0, cap = 0 (no heap allocation yet!)
    fn new() -> MyVec {
        // TODO: create MyVec with an empty Vec
        todo!()
    }

    /// Add a value to the end.
    /// Internally: if len == cap, allocate/reallocate (double capacity), then
    /// write value at data[len] and increment len.
    fn push(&mut self, _value: i32) {
        // TODO: push value onto self.data
        todo!()
    }

    /// Remove and return the last value, or None if empty.
    /// Internally: decrement len, return the value at old data[len].
    /// Does NOT shrink capacity (memory stays allocated for future pushes).
    fn pop(&mut self) -> Option<i32> {
        // TODO: pop from self.data
        todo!()
    }

    /// Return a reference to the element at index, or None if out of bounds.
    /// Internally: check index < len, then return &data[index].
    fn get(&self, _index: usize) -> Option<&i32> {
        // TODO: delegate to self.data.get(index)
        todo!()
    }

    /// Return the number of elements.
    /// Internally: just return the len field.
    fn len(&self) -> usize {
        // TODO: return self.data.len()
        todo!()
    }

    /// Return true if the vec has no elements.
    fn is_empty(&self) -> bool {
        // TODO: check if len is 0
        todo!()
    }

    /// Return true if the vec contains the given value.
    /// Internally: linear scan from index 0 to len-1.
    fn contains(&self, _value: &i32) -> bool {
        // TODO: delegate to self.data.contains(value)
        todo!()
    }

    /// Reverse the order of elements in place.
    /// Internally: swap data[i] with data[len-1-i] for i in 0..len/2.
    fn reverse(&mut self) {
        // TODO: delegate to self.data.reverse()
        todo!()
    }
}

run_tests! {
    "Vec Internals",

    "new creates empty vec" => {
        let v = MyVec::new();
        assert_eq!(v.len(), 0);
        assert!(v.is_empty());
    },

    "push adds elements" => {
        let mut v = MyVec::new();
        v.push(10);
        v.push(20);
        assert_eq!(v.len(), 2);
    },

    "push and get retrieve by index" => {
        let mut v = MyVec::new();
        v.push(10);
        v.push(20);
        v.push(30);
        assert_eq!(v.get(0), Some(&10));
        assert_eq!(v.get(1), Some(&20));
        assert_eq!(v.get(2), Some(&30));
    },

    "get returns None for out of bounds" => {
        let mut v = MyVec::new();
        v.push(1);
        assert_eq!(v.get(5), None);
        assert_eq!(v.get(1), None);
    },

    "pop removes last element" => {
        let mut v = MyVec::new();
        v.push(1);
        v.push(2);
        v.push(3);
        assert_eq!(v.pop(), Some(3));
        assert_eq!(v.pop(), Some(2));
        assert_eq!(v.len(), 1);
    },

    "pop on empty returns None" => {
        let mut v = MyVec::new();
        assert_eq!(v.pop(), None);
    },

    "is_empty reflects state" => {
        let mut v = MyVec::new();
        assert!(v.is_empty());
        v.push(1);
        assert!(!v.is_empty());
        v.pop();
        assert!(v.is_empty());
    },

    "contains finds existing value" => {
        let mut v = MyVec::new();
        v.push(10);
        v.push(20);
        v.push(30);
        assert!(v.contains(&20));
        assert!(!v.contains(&99));
    },

    "reverse reverses elements" => {
        let mut v = MyVec::new();
        v.push(1);
        v.push(2);
        v.push(3);
        v.reverse();
        assert_eq!(v.get(0), Some(&3));
        assert_eq!(v.get(1), Some(&2));
        assert_eq!(v.get(2), Some(&1));
    },

    "reverse empty vec does nothing" => {
        let mut v = MyVec::new();
        v.reverse();
        assert!(v.is_empty());
    },

    "many pushes grow correctly" => {
        let mut v = MyVec::new();
        for i in 0..100 {
            v.push(i);
        }
        assert_eq!(v.len(), 100);
        assert_eq!(v.get(0), Some(&0));
        assert_eq!(v.get(99), Some(&99));
    },

    "push pop push sequence" => {
        let mut v = MyVec::new();
        v.push(1);
        v.push(2);
        v.pop();
        v.push(3);
        assert_eq!(v.len(), 2);
        assert_eq!(v.get(0), Some(&1));
        assert_eq!(v.get(1), Some(&3));
    },
}
