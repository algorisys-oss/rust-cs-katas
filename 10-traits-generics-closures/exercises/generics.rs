/// # Generics Kata
///
/// Practice writing generic functions, structs, and enums. Rebuild Option from
/// scratch to understand how generic enums work.
///
/// ## Functions and types to implement:
/// - `fn max_of_two<T: PartialOrd>(a: T, b: T) -> T`
/// - `fn find_first<T: PartialEq>(slice: &[T], target: &T) -> Option<usize>`
/// - `struct Pair<T> { first: T, second: T }` with:
///   - `Pair::new(first, second) -> Pair<T>`
///   - `Pair::swap(self) -> Pair<T>` (consume and return swapped)
/// - `enum MyOption<T> { Some(T), None }` with:
///   - `MyOption::map<U>(self, f: impl FnOnce(T) -> U) -> MyOption<U>`
///   - `MyOption::unwrap_or(self, default: T) -> T`
///
/// ## Hints:
/// - max_of_two: use if/else with >=
/// - find_first: iterate with enumerate, compare with ==
/// - Pair::swap: return Pair { first: self.second, second: self.first }
/// - MyOption::map: match on self, apply f to the inner value
/// - MyOption::unwrap_or: match on self, return inner or default
///
/// ## Tests: 10

use kata_harness::run_tests;

// --- Generic functions ---

/// Return the larger of two values. If equal, return either.
fn max_of_two<T: PartialOrd>(_a: T, _b: T) -> T {
    // TODO: compare a and b, return the larger one
    todo!()
}

/// Find the index of the first occurrence of target in slice.
/// Return None if not found.
fn find_first<T: PartialEq>(_slice: &[T], _target: &T) -> Option<usize> {
    // TODO: iterate with enumerate, compare each element to target
    todo!()
}

// --- Generic struct ---

#[derive(Debug, PartialEq)]
struct Pair<T> {
    first: T,
    second: T,
}

impl<T> Pair<T> {
    /// Create a new Pair.
    fn new(_first: T, _second: T) -> Pair<T> {
        // TODO: construct the Pair
        todo!()
    }

    /// Consume this Pair and return a new one with first and second swapped.
    fn swap(self) -> Pair<T> {
        // TODO: return Pair with first and second swapped
        todo!()
    }
}

// --- Generic enum (rebuild Option from scratch) ---

#[derive(Debug, PartialEq)]
enum MyOption<T> {
    Some(T),
    None,
}

impl<T> MyOption<T> {
    /// Apply a function to the contained value (if any).
    /// If self is Some(v), return Some(f(v)). If None, return None.
    fn map<U>(self, _f: impl FnOnce(T) -> U) -> MyOption<U> {
        // TODO: match on self, apply f if Some
        todo!()
    }

    /// Return the contained value or a default.
    fn unwrap_or(self, _default: T) -> T {
        // TODO: match on self, return inner value or default
        todo!()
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
