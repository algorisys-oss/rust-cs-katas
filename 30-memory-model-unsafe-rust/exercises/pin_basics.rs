/// # Pin Basics Kata
///
/// Understand Pin<P> conceptually: why it exists, when it matters, basic usage.
/// We keep this simple -- the goal is understanding, not complex self-referential types.
///
/// ## Functions to implement:
/// - `fn create_pinned_value(val: i32) -> Pin<Box<i32>>` -- pin a value on the heap
/// - `fn read_pinned(pinned: &Pin<Box<i32>>) -> i32` -- read from a pinned value
/// - `fn modify_pinned(pinned: &mut Pin<Box<i32>>, new_val: i32)` -- modify pinned value
/// - `fn demonstrate_unpin_move() -> i32` -- show that Unpin types can still be moved
/// - `fn pin_and_compare(a: i32, b: i32) -> bool` -- pin two values, compare them
///
/// ## Hints:
/// - Box::pin(value) creates a Pin<Box<T>>
/// - For types that implement Unpin (most types), Pin doesn't restrict much
/// - Pin is mainly meaningful for !Unpin types (self-referential, async futures)
/// - You can dereference Pin<Box<T>> when T: Unpin
/// - Pin::as_ref() gives Pin<&T>, Pin::as_mut() gives Pin<&mut T>
///
/// ## Tests: 6

use kata_harness::run_tests;
use std::pin::Pin;

/// Create a pinned, heap-allocated value.
fn create_pinned_value(_val: i32) -> Pin<Box<i32>> {
    // TODO: use Box::pin(val)
    todo!()
}

/// Read the value inside a pinned box.
fn read_pinned(_pinned: &Pin<Box<i32>>) -> i32 {
    // TODO: dereference the pin -- i32 implements Unpin so this is straightforward
    // Hint: **pinned (deref Pin, then deref Box)
    todo!()
}

/// Modify the value inside a pinned box.
/// This works because i32 implements Unpin.
fn modify_pinned(_pinned: &mut Pin<Box<i32>>, _new_val: i32) {
    // TODO: **pinned = new_val
    // This is safe because i32: Unpin -- pinning doesn't restrict Unpin types
    todo!()
}

/// Demonstrate that Unpin types can be moved out of a Pin.
/// Pin only truly restricts !Unpin types.
fn demonstrate_unpin_move() -> i32 {
    // TODO: create a Pin<Box<i32>>, move the inner value out using *Pin::into_inner(pinned)
    // This shows that Pin<Box<i32>> is not very restrictive for simple types
    todo!()
}

/// Pin two values and compare them.
fn pin_and_compare(_a: i32, _b: i32) -> bool {
    // TODO: pin both values, read and compare them
    todo!()
}

// --- Tests ---

run_tests! {
    "Pin Basics",

    "create and read pinned" => {
        let pinned = create_pinned_value(42);
        assert_eq!(read_pinned(&pinned), 42);
    },

    "modify pinned value" => {
        let mut pinned = create_pinned_value(10);
        modify_pinned(&mut pinned, 20);
        assert_eq!(read_pinned(&pinned), 20);
    },

    "unpin types can move" => {
        let val = demonstrate_unpin_move();
        assert_eq!(val, 99);
    },

    "pin and compare equal" => {
        assert!(pin_and_compare(5, 5));
    },

    "pin and compare not equal" => {
        assert!(!pin_and_compare(5, 10));
    },

    "multiple pinned values independent" => {
        let p1 = create_pinned_value(1);
        let p2 = create_pinned_value(2);
        let p3 = create_pinned_value(3);
        assert_eq!(read_pinned(&p1) + read_pinned(&p2) + read_pinned(&p3), 6);
    },
}
