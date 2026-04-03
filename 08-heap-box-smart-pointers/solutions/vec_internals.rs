/// # Vec Internals Kata -- Solution
///
/// Reference implementation for the simplified Vec wrapper.

use kata_harness::run_tests;

struct MyVec {
    data: Vec<i32>,
}

impl MyVec {
    fn new() -> MyVec {
        MyVec { data: Vec::new() }
    }

    fn push(&mut self, value: i32) {
        self.data.push(value);
    }

    fn pop(&mut self) -> Option<i32> {
        self.data.pop()
    }

    fn get(&self, index: usize) -> Option<&i32> {
        self.data.get(index)
    }

    fn len(&self) -> usize {
        self.data.len()
    }

    fn is_empty(&self) -> bool {
        self.data.is_empty()
    }

    fn contains(&self, value: &i32) -> bool {
        self.data.contains(value)
    }

    fn reverse(&mut self) {
        self.data.reverse();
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
