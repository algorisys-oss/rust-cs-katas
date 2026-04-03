/// # Linked List Kata -- Solution
///
/// Singly linked list using Box<Node> for ownership.

use kata_harness::run_tests;

struct Node {
    data: i32,
    next: Option<Box<Node>>,
}

struct LinkedList {
    head: Option<Box<Node>>,
}

impl LinkedList {
    fn new() -> LinkedList {
        LinkedList { head: None }
    }

    fn push_front(&mut self, data: i32) {
        let new_node = Box::new(Node {
            data,
            next: self.head.take(),
        });
        self.head = Some(new_node);
    }

    fn pop_front(&mut self) -> Option<i32> {
        self.head.take().map(|node| {
            self.head = node.next;
            node.data
        })
    }

    fn len(&self) -> usize {
        let mut count = 0;
        let mut current = &self.head;
        while let Some(node) = current {
            count += 1;
            current = &node.next;
        }
        count
    }

    fn contains(&self, value: i32) -> bool {
        let mut current = &self.head;
        while let Some(node) = current {
            if node.data == value {
                return true;
            }
            current = &node.next;
        }
        false
    }

    fn to_vec(&self) -> Vec<i32> {
        let mut result = Vec::new();
        let mut current = &self.head;
        while let Some(node) = current {
            result.push(node.data);
            current = &node.next;
        }
        result
    }

    fn reverse(&mut self) {
        let mut prev = None;
        let mut current = self.head.take();
        while let Some(mut node) = current {
            let next = node.next.take();
            node.next = prev;
            prev = Some(node);
            current = next;
        }
        self.head = prev;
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
        assert_eq!(list.to_vec(), vec![4, 3, 2, 1]);
        list.reverse();
        assert_eq!(list.to_vec(), vec![1, 2, 3, 4]);
    },
}
