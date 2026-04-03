/// # RefCell Kata -- Solution
///
/// Reference implementation for interior mutability with Rc<RefCell<T>>.

use kata_harness::run_tests;
use std::cell::RefCell;
use std::rc::Rc;

struct SharedCounter {
    count: Rc<RefCell<i32>>,
}

impl SharedCounter {
    fn new() -> SharedCounter {
        SharedCounter {
            count: Rc::new(RefCell::new(0)),
        }
    }

    fn increment(&self) {
        *self.count.borrow_mut() += 1;
    }

    fn get(&self) -> i32 {
        *self.count.borrow()
    }

    fn clone_counter(&self) -> SharedCounter {
        SharedCounter {
            count: Rc::clone(&self.count),
        }
    }
}

run_tests! {
    "RefCell and Interior Mutability",

    "new counter starts at 0" => {
        let c = SharedCounter::new();
        assert_eq!(c.get(), 0);
    },

    "increment increases count" => {
        let c = SharedCounter::new();
        c.increment();
        assert_eq!(c.get(), 1);
    },

    "multiple increments" => {
        let c = SharedCounter::new();
        c.increment();
        c.increment();
        c.increment();
        assert_eq!(c.get(), 3);
    },

    "clone_counter shares same data" => {
        let c1 = SharedCounter::new();
        let c2 = c1.clone_counter();
        c1.increment();
        assert_eq!(c2.get(), 1);
    },

    "both handles can increment" => {
        let c1 = SharedCounter::new();
        let c2 = c1.clone_counter();
        c1.increment();
        c2.increment();
        c1.increment();
        assert_eq!(c1.get(), 3);
        assert_eq!(c2.get(), 3);
    },

    "multiple clones all share state" => {
        let c1 = SharedCounter::new();
        let c2 = c1.clone_counter();
        let c3 = c1.clone_counter();
        c1.increment();
        c2.increment();
        c3.increment();
        assert_eq!(c1.get(), 3);
        assert_eq!(c2.get(), 3);
        assert_eq!(c3.get(), 3);
    },

    "clone of clone shares state" => {
        let c1 = SharedCounter::new();
        let c2 = c1.clone_counter();
        let c3 = c2.clone_counter();
        c3.increment();
        assert_eq!(c1.get(), 1);
    },

    "independent counters are separate" => {
        let c1 = SharedCounter::new();
        let c2 = SharedCounter::new();
        c1.increment();
        c1.increment();
        assert_eq!(c1.get(), 2);
        assert_eq!(c2.get(), 0);
    },

    "rc strong count matches clones" => {
        let c1 = SharedCounter::new();
        assert_eq!(Rc::strong_count(&c1.count), 1);
        let c2 = c1.clone_counter();
        assert_eq!(Rc::strong_count(&c1.count), 2);
        let _c3 = c2.clone_counter();
        assert_eq!(Rc::strong_count(&c1.count), 3);
    },

    "drop reduces reference count" => {
        let c1 = SharedCounter::new();
        let c2 = c1.clone_counter();
        assert_eq!(Rc::strong_count(&c1.count), 2);
        drop(c2);
        assert_eq!(Rc::strong_count(&c1.count), 1);
    },
}
