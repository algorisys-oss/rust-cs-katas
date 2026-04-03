/// # Pin Basics Kata -- Solution
///
/// Pin concepts and basic usage with Unpin types.

use kata_harness::run_tests;
use std::pin::Pin;

fn create_pinned_value(val: i32) -> Pin<Box<i32>> {
    Box::pin(val)
}

fn read_pinned(pinned: &Pin<Box<i32>>) -> i32 {
    **pinned
}

fn modify_pinned(pinned: &mut Pin<Box<i32>>, new_val: i32) {
    **pinned = new_val;
}

fn demonstrate_unpin_move() -> i32 {
    let pinned: Pin<Box<i32>> = Box::pin(99);
    // Because i32: Unpin, we can move the value out of the Pin
    *Pin::into_inner(pinned)
}

fn pin_and_compare(a: i32, b: i32) -> bool {
    let pa = create_pinned_value(a);
    let pb = create_pinned_value(b);
    read_pinned(&pa) == read_pinned(&pb)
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
