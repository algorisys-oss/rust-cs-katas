/// # Higher-Order Functions Kata
///
/// Practice with function pointers and closures -- functions that take or return
/// other functions.
///
/// ## Functions to implement:
/// - `apply_twice(f: fn(i32) -> i32, x: i32) -> i32` -- apply f to x, then f to the result
/// - `make_adder(n: i32) -> Box<dyn Fn(i32) -> i32>` -- return a closure that adds n
/// - `my_map(vec: &[i32], f: fn(i32) -> i32) -> Vec<i32>` -- transform each element
/// - `my_filter(vec: &[i32], predicate: fn(i32) -> bool) -> Vec<i32>` -- keep matching elements
///
/// ## Hints:
/// - `fn(i32) -> i32` is a function pointer type (for functions that capture nothing)
/// - `Box<dyn Fn(i32) -> i32>` is a boxed closure (for closures that capture variables)
/// - `Box::new(move |x| ...)` creates a heap-allocated closure that owns its captures
/// - Iterate with `for item in vec` or `vec.iter()`
///
/// ## Tests: 10

use kata_harness::run_tests;

// --- Implement these functions ---

/// Apply function f to x, then apply f to the result.
/// Example: apply_twice(|x| x + 1, 5) => f(f(5)) => f(6) => 7
fn apply_twice(_f: fn(i32) -> i32, _x: i32) -> i32 {
    // TODO: call f on x, then call f on the result
    todo!()
}

/// Return a closure that adds n to its argument.
/// Example: let add5 = make_adder(5); add5(3) => 8
fn make_adder(_n: i32) -> Box<dyn Fn(i32) -> i32> {
    // TODO: return Box::new(move |x| ...)
    todo!()
}

/// Apply f to each element of vec, returning a new Vec with the results.
/// This is your own implementation of Iterator::map + collect.
fn my_map(_vec: &[i32], _f: fn(i32) -> i32) -> Vec<i32> {
    // TODO: create an empty Vec, iterate, push f(element), return
    todo!()
}

/// Return a new Vec containing only elements where predicate returns true.
/// This is your own implementation of Iterator::filter + collect.
fn my_filter(_vec: &[i32], _predicate: fn(i32) -> bool) -> Vec<i32> {
    // TODO: create an empty Vec, iterate, push if predicate(element), return
    todo!()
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

// --- Tests ---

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
