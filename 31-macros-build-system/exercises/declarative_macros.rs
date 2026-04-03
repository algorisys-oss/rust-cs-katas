/// # Declarative Macros Kata
///
/// Write macro_rules! macros that generate code through pattern matching.
///
/// ## Macros to implement:
/// - `my_vec!` -- reimplementation of vec![]
/// - `hashmap!` -- hashmap!{ "key" => "value", ... }
/// - `assert_approx_eq!` -- floating point equality with epsilon
///
/// ## How this exercise works:
/// The macros below are currently implemented as thin wrappers that call
/// helper functions with todo!() stubs. Your task: REPLACE the entire
/// macro body so the macro does the work directly (no helper functions).
///
/// ## Hints:
/// - my_vec: match $( $x:expr ),* and push each into a Vec
/// - hashmap: match $( $k:expr => $v:expr ),* and insert each pair
/// - assert_approx_eq: take two expr and optional epsilon, use abs difference
///
/// ## Tests: 10

use kata_harness::run_tests;
use std::collections::HashMap;

// -- Helper stubs (replace the macros so these are no longer needed) --

fn make_empty_vec<T>() -> Vec<T> {
    // TODO: replace my_vec![] macro body so this function is not called
    todo!()
}

fn make_filled_vec<T: Clone>(val: T, count: usize) -> Vec<T> {
    // TODO: replace my_vec![val; count] macro body so this function is not called
    let _ = (val, count);
    todo!()
}

fn make_empty_hashmap<K, V>() -> HashMap<K, V> {
    // TODO: replace hashmap!{} macro body so this function is not called
    todo!()
}

fn check_approx_eq(a: f64, b: f64, eps: f64) {
    // TODO: replace assert_approx_eq! macro body so this function is not called
    let _ = (a, b, eps);
    todo!()
}

/// Create a Vec from a list of elements, like the standard vec! macro.
/// Usage: my_vec![1, 2, 3] or my_vec![0; 5] (fill with 0, length 5)
///
/// Replace the bodies below with direct implementations:
///   () => { Vec::new() };
///   ($($x:expr),+ $(,)?) => {{ let mut v = Vec::new(); $( v.push($x); )+ v }};
///   ($val:expr ; $count:expr) => { ::std::vec::from_elem($val, $count) };
macro_rules! my_vec {
    () => {
        make_empty_vec()
    };
    ($($x:expr),+ $(,)?) => {{
        // TODO: create a Vec, push each $x, return it
        let mut v = Vec::new();
        $( let _ = $x; )+  // captures used but just discarded
        v = make_empty_vec();  // placeholder -- replace everything
        v
    }};
    ($val:expr ; $count:expr) => {
        make_filled_vec($val, $count)
    };
}

/// Create a HashMap from key-value pairs.
/// Usage: hashmap!{ "a" => 1, "b" => 2 }
///
/// Replace the body below with:
///   ($($k:expr => $v:expr),* $(,)?) => {{
///       let mut m = HashMap::new();
///       $( m.insert($k, $v); )*
///       m
///   }};
macro_rules! hashmap {
    ($($k:expr => $v:expr),* $(,)?) => {{
        // TODO: create a HashMap, insert each ($k, $v) pair, return it
        $( let _ = ($k, $v); )*  // captures used but just discarded
        make_empty_hashmap()  // placeholder -- replace everything
    }};
}

/// Assert that two floating-point values are approximately equal.
/// Usage: assert_approx_eq!(1.0, 1.0000001) -- uses default epsilon 1e-6
///        assert_approx_eq!(1.0, 1.01, 0.1) -- uses custom epsilon
///
/// Replace the bodies below with:
///   ($a:expr, $b:expr) => { assert_approx_eq!($a, $b, 1e-6) };
///   ($a:expr, $b:expr, $eps:expr) => {{
///       let (a, b, eps) = ($a, $b, $eps);
///       let diff = (a - b).abs();
///       assert!(diff < eps, "|{} - {}| = {} >= {}", a, b, diff, eps);
///   }};
macro_rules! assert_approx_eq {
    ($a:expr, $b:expr) => {
        check_approx_eq($a as f64, $b as f64, 1e-6)
    };
    ($a:expr, $b:expr, $eps:expr) => {
        check_approx_eq($a as f64, $b as f64, $eps as f64)
    };
}

// --- Tests ---

run_tests! {
    "Declarative Macros",

    "my_vec empty" => {
        let v: Vec<i32> = my_vec![];
        assert!(v.is_empty());
    },

    "my_vec with elements" => {
        let v: Vec<i32> = my_vec![1, 2, 3];
        assert_eq!(v, vec![1, 2, 3]);
    },

    "my_vec trailing comma" => {
        let v: Vec<i32> = my_vec![10, 20, 30,];
        assert_eq!(v, vec![10, 20, 30]);
    },

    "my_vec fill syntax" => {
        let v: Vec<i32> = my_vec![0; 5];
        assert_eq!(v, vec![0, 0, 0, 0, 0]);
    },

    "hashmap empty" => {
        let m: HashMap<String, i32> = hashmap!{};
        assert!(m.is_empty());
    },

    "hashmap with entries" => {
        let m: HashMap<&str, i32> = hashmap!{
            "a" => 1,
            "b" => 2,
            "c" => 3,
        };
        assert_eq!(m.len(), 3);
        assert_eq!(m["a"], 1);
        assert_eq!(m["b"], 2);
        assert_eq!(m["c"], 3);
    },

    "hashmap single entry" => {
        let m: HashMap<i32, &str> = hashmap!{ 42 => "forty-two" };
        assert_eq!(m[&42], "forty-two");
    },

    "assert_approx_eq default epsilon" => {
        assert_approx_eq!(1.0_f64, 1.0000001_f64);
        assert_approx_eq!(0.0_f64, 0.0_f64);
    },

    "assert_approx_eq custom epsilon" => {
        assert_approx_eq!(1.0_f64, 1.05_f64, 0.1);
    },

    "assert_approx_eq negative values" => {
        assert_approx_eq!(-3.14_f64, -3.14_f64);
    },
}
