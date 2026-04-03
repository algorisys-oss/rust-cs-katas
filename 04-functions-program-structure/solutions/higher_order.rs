/// # Higher-Order Functions Kata -- Solution
///
/// Demonstrates function pointers, closures, and manual implementations of
/// map and filter.

use kata_harness::run_tests;

/// Apply function f to x, then apply f to the result.
fn apply_twice(f: fn(i32) -> i32, x: i32) -> i32 {
    f(f(x))
}

/// Return a closure that adds n to its argument.
fn make_adder(n: i32) -> Box<dyn Fn(i32) -> i32> {
    Box::new(move |x| x + n)
}

/// Apply f to each element of vec, returning a new Vec with the results.
fn my_map(vec: &[i32], f: fn(i32) -> i32) -> Vec<i32> {
    let mut result = Vec::with_capacity(vec.len());
    for &item in vec {
        result.push(f(item));
    }
    result
}

/// Return a new Vec containing only elements where predicate returns true.
fn my_filter(vec: &[i32], predicate: fn(i32) -> bool) -> Vec<i32> {
    let mut result = Vec::new();
    for &item in vec {
        if predicate(item) {
            result.push(item);
        }
    }
    result
}

// --- Helper functions for tests ---

fn double(x: i32) -> i32 {
    x * 2
}

fn increment(x: i32) -> i32 {
    x + 1
}

fn negate(x: i32) -> i32 {
    -x
}

fn is_positive(x: i32) -> bool {
    x > 0
}

fn is_even(x: i32) -> bool {
    x % 2 == 0
}

run_tests! {
    "Higher-Order Functions",

    "apply_twice: double applied twice (5 -> 10 -> 20)" => {
        assert_eq!(apply_twice(double, 5), 20);
    },

    "apply_twice: increment applied twice (10 -> 11 -> 12)" => {
        assert_eq!(apply_twice(increment, 10), 12);
    },

    "apply_twice: negate applied twice (3 -> -3 -> 3)" => {
        assert_eq!(apply_twice(negate, 3), 3);
    },

    "make_adder: add 5 to 3 gives 8" => {
        let add5 = make_adder(5);
        assert_eq!(add5(3), 8);
    },

    "make_adder: add 0 is identity" => {
        let add0 = make_adder(0);
        assert_eq!(add0(42), 42);
    },

    "make_adder: add -10 to 7 gives -3" => {
        let add_neg10 = make_adder(-10);
        assert_eq!(add_neg10(7), -3);
    },

    "my_map: double each element" => {
        assert_eq!(my_map(&[1, 2, 3, 4], double), vec![2, 4, 6, 8]);
    },

    "my_map: empty input gives empty output" => {
        let empty: &[i32] = &[];
        assert_eq!(my_map(empty, double), Vec::<i32>::new());
    },

    "my_filter: keep only positive numbers" => {
        assert_eq!(my_filter(&[-3, -1, 0, 2, 5], is_positive), vec![2, 5]);
    },

    "my_filter: keep only even numbers" => {
        assert_eq!(my_filter(&[1, 2, 3, 4, 5, 6], is_even), vec![2, 4, 6]);
    },
}
