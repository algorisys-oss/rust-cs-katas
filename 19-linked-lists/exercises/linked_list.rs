/// # Linked List Kata
///
/// Build a singly linked list from scratch in Rust. Each node owns the next
/// node via Box, and Option represents the end of the list.
///
/// ## Types and functions to implement:
/// - `struct Node { data: i32, next: Option<Box<Node>> }`
/// - `struct LinkedList { head: Option<Box<Node>> }`
/// - `LinkedList::new() -> LinkedList`
/// - `LinkedList::push_front(&mut self, data: i32)`
/// - `LinkedList::pop_front(&mut self) -> Option<i32>`
/// - `LinkedList::len(&self) -> usize`
/// - `LinkedList::contains(&self, value: i32) -> bool`
/// - `LinkedList::to_vec(&self) -> Vec<i32>`
/// - `LinkedList::reverse(&mut self)`
///
/// ## Hints:
/// - push_front: create new node, set its next to self.head.take(), set self.head to new node
/// - pop_front: take self.head, extract data, set self.head to node.next
/// - .take() replaces an Option with None and returns the old value -- crucial for linked lists!
/// - reverse: iterate through, re-pointing each node's next to the previous node
///
/// ## Tests: 12

use kata_harness::run_tests;

struct Node {
    data: i32,
    next: Option<Box<Node>>,
}

struct LinkedList {
    head: Option<Box<Node>>,
}

impl LinkedList {
    /// Create an empty linked list.
    fn new() -> LinkedList {
        // TODO: return a LinkedList with head = None
        todo!()
    }

    /// Insert a value at the front of the list. O(1).
    fn push_front(&mut self, _data: i32) {
        // TODO: create a new Node whose next is the current head
        // Hint: use self.head.take() to move ownership of the current head
        todo!()
    }

    /// Remove and return the value at the front of the list. O(1).
    fn pop_front(&mut self) -> Option<i32> {
        // TODO: take the head node, set self.head to node.next, return node.data
        todo!()
    }

    /// Count the number of elements. O(n).
    fn len(&self) -> usize {
        // TODO: walk the list, counting nodes
        todo!()
    }

    /// Check if the list contains a value. O(n).
    fn contains(&self, _value: i32) -> bool {
        // TODO: walk the list, return true if any node's data matches
        todo!()
    }

    /// Convert the list to a Vec for easy testing. O(n).
    fn to_vec(&self) -> Vec<i32> {
        // TODO: walk the list, pushing each data value into a Vec
        todo!()
    }

    /// Reverse the list in place. O(n).
    fn reverse(&mut self) {
        // TODO: iterate through the list, re-pointing each node's next
        // to the previous node. Track prev, current, and next.
        todo!()
    }
}

run_tests! {
    "Linked List",

    "new list is empty" => {
        let list = LinkedList::new();
        assert_eq!(list.len(), 0);
        assert_eq!(list.to_vec(), Vec::<i32>::new());
    },

    "push_front adds to front" => {
        let mut list = LinkedList::new();
        list.push_front(10);
        assert_eq!(list.to_vec(), vec![10]);
        list.push_front(20);
        assert_eq!(list.to_vec(), vec![20, 10]);
        list.push_front(30);
        assert_eq!(list.to_vec(), vec![30, 20, 10]);
    },

    "pop_front removes from front" => {
        let mut list = LinkedList::new();
        list.push_front(10);
        list.push_front(20);
        list.push_front(30);
        assert_eq!(list.pop_front(), Some(30));
        assert_eq!(list.pop_front(), Some(20));
        assert_eq!(list.pop_front(), Some(10));
        assert_eq!(list.pop_front(), None);
    },

    "pop_front on empty list returns None" => {
        let mut list = LinkedList::new();
        assert_eq!(list.pop_front(), None);
    },

    "len counts correctly" => {
        let mut list = LinkedList::new();
        assert_eq!(list.len(), 0);
        list.push_front(1);
        assert_eq!(list.len(), 1);
        list.push_front(2);
        assert_eq!(list.len(), 2);
        list.pop_front();
        assert_eq!(list.len(), 1);
    },

    "contains finds existing values" => {
        let mut list = LinkedList::new();
        list.push_front(10);
        list.push_front(20);
        list.push_front(30);
        assert!(list.contains(10));
        assert!(list.contains(20));
        assert!(list.contains(30));
    },

    "contains returns false for missing values" => {
        let mut list = LinkedList::new();
        list.push_front(10);
        list.push_front(20);
        assert!(!list.contains(99));
        assert!(!list.contains(0));
    },

    "contains on empty list" => {
        let list = LinkedList::new();
        assert!(!list.contains(1));
    },

    "to_vec preserves order" => {
        let mut list = LinkedList::new();
        list.push_front(3);
        list.push_front(2);
        list.push_front(1);
        assert_eq!(list.to_vec(), vec![1, 2, 3]);
    },

    "reverse an empty list" => {
        let mut list = LinkedList::new();
        list.reverse();
        assert_eq!(list.to_vec(), Vec::<i32>::new());
    },

    "reverse a single-element list" => {
        let mut list = LinkedList::new();
        list.push_front(42);
        list.reverse();
        assert_eq!(list.to_vec(), vec![42]);
    },

    "reverse a multi-element list" => {
        let mut list = LinkedList::new();
        list.push_front(1);
        list.push_front(2);
        list.push_front(3);
        list.push_front(4);
        // Before: [4, 3, 2, 1]
        assert_eq!(list.to_vec(), vec![4, 3, 2, 1]);
        list.reverse();
        // After: [1, 2, 3, 4]
        assert_eq!(list.to_vec(), vec![1, 2, 3, 4]);
    },
}
