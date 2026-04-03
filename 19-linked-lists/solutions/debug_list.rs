/// # Debug List Kata -- Solution
///
/// All bugs fixed. Each fix is marked with a comment.

use kata_harness::run_tests;

struct Node {
    data: i32,
    next: Option<Box<Node>>,
}

struct SimpleList {
    head: Option<Box<Node>>,
}

impl SimpleList {
    fn new() -> SimpleList {
        SimpleList { head: None }
    }

    fn push_front(&mut self, data: i32) {
        let new_node = Box::new(Node {
            data,
            next: self.head.take(),
        });
        self.head = Some(new_node);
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
}

// ── Fixed Function 1 ───────────────────────────────────────────────────────
/// FIX: Actually assign the new_node to the last node's next field.
fn buggy_push_back(list: &mut SimpleList, data: i32) {
    let new_node = Box::new(Node { data, next: None });
    if list.head.is_none() {
        list.head = Some(new_node);
        return;
    }
    let mut current = &mut list.head;
    while let Some(ref mut node) = current {
        if node.next.is_some() {
            current = &mut current.as_mut().unwrap().next;
        } else {
            break;
        }
    }
    // FIX: actually link the new node into the list
    if let Some(ref mut node) = current {
        node.next = Some(new_node);
    }
}

// ── Fixed Function 2 ───────────────────────────────────────────────────────
/// FIX: Start count at 0, not 1.
fn buggy_count(list: &SimpleList) -> usize {
    let mut count = 0; // FIX: was 1, should be 0
    let mut current = &list.head;
    while let Some(node) = current {
        count += 1;
        current = &node.next;
    }
    count
}

// ── Fixed Function 3 ───────────────────────────────────────────────────────
/// FIX: Check i == n, not i > n.
fn buggy_nth(list: &SimpleList, n: usize) -> Option<i32> {
    let mut current = &list.head;
    let mut i = 0;
    while let Some(node) = current {
        if i == n { // FIX: was i > n, should be i == n
            return Some(node.data);
        }
        i += 1;
        current = &node.next;
    }
    None
}

// ── Fixed Function 4 ───────────────────────────────────────────────────────
/// FIX: Return the actual data from the removed node, not 0.
fn buggy_remove_last(list: &mut SimpleList) -> Option<i32> {
    if list.head.is_none() {
        return None;
    }
    // Single element case
    if list.head.as_ref().unwrap().next.is_none() {
        return list.head.take().map(|n| n.data);
    }
    // Multi-element: find second-to-last
    let mut current = &mut list.head;
    while let Some(ref mut node) = current {
        if node.next.as_ref().unwrap().next.is_some() {
            current = &mut current.as_mut().unwrap().next;
        } else {
            // FIX: return the actual data from the removed node
            let removed = node.next.take();
            return removed.map(|n| n.data); // FIX: was |_| 0, now extracts n.data
        }
    }
    None
}

run_tests! {
    "Debug List",

    "buggy_push_back: append to empty list" => {
        let mut list = SimpleList::new();
        buggy_push_back(&mut list, 10);
        assert_eq!(list.to_vec(), vec![10]);
    },

    "buggy_push_back: append to non-empty list" => {
        let mut list = SimpleList::new();
        list.push_front(1);
        buggy_push_back(&mut list, 2);
        buggy_push_back(&mut list, 3);
        assert_eq!(list.to_vec(), vec![1, 2, 3]);
    },

    "buggy_count: empty list" => {
        let list = SimpleList::new();
        assert_eq!(buggy_count(&list), 0);
    },

    "buggy_count: non-empty list" => {
        let mut list = SimpleList::new();
        list.push_front(3);
        list.push_front(2);
        list.push_front(1);
        assert_eq!(buggy_count(&list), 3);
    },

    "buggy_nth: valid indices" => {
        let mut list = SimpleList::new();
        list.push_front(30);
        list.push_front(20);
        list.push_front(10);
        assert_eq!(buggy_nth(&list, 0), Some(10));
        assert_eq!(buggy_nth(&list, 1), Some(20));
        assert_eq!(buggy_nth(&list, 2), Some(30));
    },

    "buggy_nth: out of bounds" => {
        let mut list = SimpleList::new();
        list.push_front(10);
        assert_eq!(buggy_nth(&list, 1), None);
        assert_eq!(buggy_nth(&list, 5), None);
    },

    "buggy_remove_last: single element" => {
        let mut list = SimpleList::new();
        list.push_front(42);
        assert_eq!(buggy_remove_last(&mut list), Some(42));
        assert_eq!(list.to_vec(), Vec::<i32>::new());
    },

    "buggy_remove_last: multiple elements" => {
        let mut list = SimpleList::new();
        list.push_front(3);
        list.push_front(2);
        list.push_front(1);
        assert_eq!(buggy_remove_last(&mut list), Some(3));
        assert_eq!(list.to_vec(), vec![1, 2]);
    },
}
