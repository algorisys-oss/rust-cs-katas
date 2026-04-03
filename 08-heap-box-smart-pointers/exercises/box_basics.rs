/// # Box Basics Kata
///
/// Practice heap allocation with Box<T> and build a recursive linked list.
///
/// ## Functions to implement:
/// - `boxed_value(x: i32) -> Box<i32>` -- put a value on the heap
/// - `unbox(b: Box<i32>) -> i32` -- take a value out of a box
/// - `box_sum(a: Box<i32>, b: Box<i32>) -> i32` -- sum two boxed values
/// - `list_from_vec(v: &[i32]) -> List` -- build a linked list from a slice
/// - `list_sum(list: &List) -> i32` -- sum all values in the list
/// - `list_len(list: &List) -> usize` -- count elements in the list
///
/// ## Hints:
/// - `Box::new(value)` allocates value on the heap
/// - `*boxed` dereferences a Box to get the inner value
/// - For the recursive List, process the slice from right to left (fold right)
///   or from left to right building up the list
/// - Pattern match on `List::Cons(head, tail)` and `List::Nil`
///
/// ## Tests: 10

use kata_harness::run_tests;

// --- A recursive linked list type ---
// This MUST use Box because List contains itself.
// Without Box, the compiler cannot determine the size of List.

enum List {
    Cons(i32, Box<List>),
    Nil,
}

// --- Implement these functions ---

/// Put a value on the heap and return a Box pointing to it.
fn boxed_value(_x: i32) -> Box<i32> {
    // TODO: use Box::new
    todo!()
}

/// Extract the value from a Box, returning it on the stack.
fn unbox(_b: Box<i32>) -> i32 {
    // TODO: dereference the box with *
    todo!()
}

/// Sum two boxed integers, returning the result as a plain i32.
fn box_sum(_a: Box<i32>, _b: Box<i32>) -> i32 {
    // TODO: dereference both boxes and add them
    todo!()
}

/// Build a linked list from a slice of integers.
/// list_from_vec(&[1, 2, 3]) should produce: Cons(1, Cons(2, Cons(3, Nil)))
fn list_from_vec(_v: &[i32]) -> List {
    // TODO: iterate over the slice in reverse, building up the list
    // Start with Nil, then wrap each element: Cons(elem, Box::new(rest))
    todo!()
}

/// Sum all values in a linked list.
/// Nil => 0, Cons(head, tail) => head + list_sum(tail)
fn list_sum(_list: &List) -> i32 {
    // TODO: pattern match on the list
    // List::Nil => 0
    // List::Cons(val, next) => val + list_sum(next)
    todo!()
}

/// Count the number of elements in a linked list.
/// Nil => 0, Cons(_, tail) => 1 + list_len(tail)
fn list_len(_list: &List) -> usize {
    // TODO: pattern match, count recursively
    todo!()
}

run_tests! {
    "Box Basics",

    "boxed_value puts value on heap" => {
        let b = boxed_value(42);
        assert_eq!(*b, 42);
    },

    "boxed_value with zero" => {
        let b = boxed_value(0);
        assert_eq!(*b, 0);
    },

    "unbox extracts value from box" => {
        let b = Box::new(99);
        assert_eq!(unbox(b), 99);
    },

    "box_sum adds two boxed values" => {
        let a = Box::new(10);
        let b = Box::new(20);
        assert_eq!(box_sum(a, b), 30);
    },

    "box_sum with negative values" => {
        let a = Box::new(-5);
        let b = Box::new(15);
        assert_eq!(box_sum(a, b), 10);
    },

    "list_from_vec creates list from slice" => {
        let list = list_from_vec(&[1, 2, 3]);
        // Verify by summing
        assert_eq!(list_sum(&list), 6);
    },

    "list_from_vec with empty slice" => {
        let list = list_from_vec(&[]);
        assert_eq!(list_sum(&list), 0);
        assert_eq!(list_len(&list), 0);
    },

    "list_sum sums all elements" => {
        let list = list_from_vec(&[10, 20, 30, 40]);
        assert_eq!(list_sum(&list), 100);
    },

    "list_len counts elements" => {
        let list = list_from_vec(&[1, 2, 3, 4, 5]);
        assert_eq!(list_len(&list), 5);
    },

    "list with single element" => {
        let list = list_from_vec(&[42]);
        assert_eq!(list_sum(&list), 42);
        assert_eq!(list_len(&list), 1);
    },
}
