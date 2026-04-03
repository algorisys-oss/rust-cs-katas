/// # Debug List Kata
///
/// Each function below has a bug related to linked list operations.
/// Find and fix the bugs! The tests tell you what the correct behavior should be.
///
/// Debugging strategies:
/// - Read the test expectations carefully
/// - Trace through the code with a small example on paper
/// - Think about ownership: where does .take() need to be called?
/// - Watch for off-by-one errors in traversal
///
/// ## Functions to fix:
/// - `buggy_push_back` -- appends to end of list (ownership bug)
/// - `buggy_count` -- counts nodes (off-by-one)
/// - `buggy_nth` -- gets nth element (wrong index logic)
/// - `buggy_remove_last` -- removes last element (traversal bug)
///
/// ## Tests: 8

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

// ── Buggy Function 1 ───────────────────────────────────────────────────────
/// Append a value to the END of the list.
///
/// BUG HINT: When the list is non-empty, the new node is created but never
/// actually linked into the list. Think about what needs to happen to the
/// last node's `next` field.
// TODO: Fix so the new node is actually appended.

fn buggy_push_back(list: &mut SimpleList, data: i32) {
    let new_node = Box::new(Node { data, next: None });
    if list.head.is_none() {
        list.head = Some(new_node);
        return;
    }
    let mut current = &mut list.head;
    while let Some(ref node) = current {
        if node.next.is_some() {
            current = &mut current.as_mut().unwrap().next;
        } else {
            break;
        }
    }
    // BUG: this line does nothing useful -- the new_node is dropped!
    let _last = new_node;
}

// ── Buggy Function 2 ───────────────────────────────────────────────────────
/// Count the number of nodes in the list.
///
/// BUG HINT: The count starts at the wrong value.
// TODO: Fix the initial count.

fn buggy_count(list: &SimpleList) -> usize {
    let mut count = 1; // BUG: should this start at 1?
    let mut current = &list.head;
    while let Some(node) = current {
        count += 1;
        current = &node.next;
    }
    count
}

// ── Buggy Function 3 ───────────────────────────────────────────────────────
/// Get the data value at index n (0-based). Returns None if out of bounds.
///
/// BUG HINT: The index comparison is wrong -- think about when i == n.
// TODO: Fix the index check.

fn buggy_nth(list: &SimpleList, n: usize) -> Option<i32> {
    let mut current = &list.head;
    let mut i = 0;
    while let Some(node) = current {
        if i > n { // BUG: should this be > or == ?
            return Some(node.data);
        }
        i += 1;
        current = &node.next;
    }
    None
}

// ── Buggy Function 4 ───────────────────────────────────────────────────────
/// Remove the last element from the list and return its data.
/// Returns None if the list is empty.
///
/// BUG HINT: The traversal goes one node too far (or not far enough).
///           We need to stop at the second-to-last node to unlink the last.
// TODO: Fix the traversal so we stop at the right node.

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
        // BUG: this checks the wrong condition -- we skip past the second-to-last
        if node.next.as_ref().unwrap().next.is_some() {
            current = &mut current.as_mut().unwrap().next;
        } else {
            // We should remove the next node here, but we remove current instead
            let removed = node.next.take(); // BUG: we take next but never return its data
            return removed.map(|_| 0); // BUG: returns 0 instead of the actual data!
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
        // List is [1, 2, 3], remove last should return 3
        assert_eq!(buggy_remove_last(&mut list), Some(3));
        assert_eq!(list.to_vec(), vec![1, 2]);
    },
}
