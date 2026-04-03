/// # Generics Kata -- Solution
///
/// Demonstrates generic functions, structs, and enums with trait bounds.

use kata_harness::run_tests;

// --- Generic functions ---

/// Return the larger of two values. If equal, return either.
fn max_of_two<T: PartialOrd>(a: T, b: T) -> T {
    if a >= b {
        a
    } else {
        b
    }
}

/// Find the index of the first occurrence of target in slice.
fn find_first<T: PartialEq>(slice: &[T], target: &T) -> Option<usize> {
    for (i, item) in slice.iter().enumerate() {
        if item == target {
            return Some(i);
        }
    }
    None
}

// --- Generic struct ---

#[derive(Debug, PartialEq)]
struct Pair<T> {
    first: T,
    second: T,
}

impl<T> Pair<T> {
    fn new(first: T, second: T) -> Pair<T> {
        Pair { first, second }
    }

    fn swap(self) -> Pair<T> {
        Pair {
            first: self.second,
            second: self.first,
        }
    }
}

// --- Generic enum (rebuild Option from scratch) ---

#[derive(Debug, PartialEq)]
enum MyOption<T> {
    Some(T),
    None,
}

impl<T> MyOption<T> {
    fn map<U>(self, f: impl FnOnce(T) -> U) -> MyOption<U> {
        match self {
            MyOption::Some(v) => MyOption::Some(f(v)),
            MyOption::None => MyOption::None,
        }
    }

    fn unwrap_or(self, default: T) -> T {
        match self {
            MyOption::Some(v) => v,
            MyOption::None => default,
        }
    }
}

// --- Tests ---

run_tests! {
    "Generics",

    "max_of_two with integers" => {
        assert_eq!(max_of_two(3, 7), 7);
        assert_eq!(max_of_two(10, 2), 10);
    },

    "max_of_two with floats" => {
        assert_eq!(max_of_two(3.14, 2.71), 3.14);
    },

    "max_of_two with strings" => {
        assert_eq!(max_of_two("apple", "banana"), "banana");
    },

    "find_first: element exists" => {
        let data = vec![10, 20, 30, 40, 50];
        assert_eq!(find_first(&data, &30), Some(2));
    },

    "find_first: element at start" => {
        let data = vec![10, 20, 30];
        assert_eq!(find_first(&data, &10), Some(0));
    },

    "find_first: element not found" => {
        let data = vec![10, 20, 30];
        assert_eq!(find_first(&data, &99), None);
    },

    "Pair::new and swap" => {
        let p = Pair::new(1, 2);
        assert_eq!(p.first, 1);
        assert_eq!(p.second, 2);
        let swapped = p.swap();
        assert_eq!(swapped, Pair { first: 2, second: 1 });
    },

    "Pair with strings" => {
        let p = Pair::new(String::from("hello"), String::from("world"));
        let swapped = p.swap();
        assert_eq!(swapped.first, "world");
        assert_eq!(swapped.second, "hello");
    },

    "MyOption::map" => {
        let some_val: MyOption<i32> = MyOption::Some(5);
        let mapped = some_val.map(|x| x * 2);
        assert_eq!(mapped, MyOption::Some(10));

        let none_val: MyOption<i32> = MyOption::None;
        let mapped_none = none_val.map(|x| x * 2);
        assert_eq!(mapped_none, MyOption::None);
    },

    "MyOption::unwrap_or" => {
        let some_val: MyOption<i32> = MyOption::Some(42);
        assert_eq!(some_val.unwrap_or(0), 42);

        let none_val: MyOption<i32> = MyOption::None;
        assert_eq!(none_val.unwrap_or(0), 0);
    },
}
