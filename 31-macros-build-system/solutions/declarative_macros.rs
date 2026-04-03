/// # Declarative Macros Kata -- Solution
///
/// macro_rules! implementations of vec, hashmap, and assert_approx_eq.

use kata_harness::run_tests;
use std::collections::HashMap;

macro_rules! my_vec {
    () => {
        Vec::new()
    };
    ($($x:expr),+ $(,)?) => {
        {
            let mut v = Vec::new();
            $( v.push($x); )+
            v
        }
    };
    ($val:expr ; $count:expr) => {
        ::std::vec::from_elem($val, $count)
    };
}

macro_rules! hashmap {
    ($($k:expr => $v:expr),* $(,)?) => {
        {
            #[allow(unused_mut)]
            let mut m = HashMap::new();
            $( m.insert($k, $v); )*
            m
        }
    };
}

macro_rules! assert_approx_eq {
    ($a:expr, $b:expr) => {
        assert_approx_eq!($a, $b, 1e-6)
    };
    ($a:expr, $b:expr, $eps:expr) => {
        {
            let (a, b, eps) = ($a, $b, $eps);
            let diff = (a - b).abs();
            assert!(
                diff < eps,
                "assertion failed: |{} - {}| = {} >= {}",
                a, b, diff, eps
            );
        }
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
        let v = my_vec![1, 2, 3];
        assert_eq!(v, vec![1, 2, 3]);
    },

    "my_vec trailing comma" => {
        let v = my_vec![10, 20, 30,];
        assert_eq!(v, vec![10, 20, 30]);
    },

    "my_vec fill syntax" => {
        let v = my_vec![0; 5];
        assert_eq!(v, vec![0, 0, 0, 0, 0]);
    },

    "hashmap empty" => {
        let m: HashMap<String, i32> = hashmap!{};
        assert!(m.is_empty());
    },

    "hashmap with entries" => {
        let m = hashmap!{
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
        let m = hashmap!{ 42 => "forty-two" };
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
