/// # RefCell Kata
///
/// Practice interior mutability with RefCell<T> and the Rc<RefCell<T>> pattern
/// for shared mutable state.
///
/// ## Functions to implement:
/// - `SharedCounter::new() -> SharedCounter` -- create counter starting at 0
/// - `SharedCounter::increment(&self)` -- add 1 to the counter (note: &self, not &mut self!)
/// - `SharedCounter::get(&self) -> i32` -- read the current count
/// - `SharedCounter::clone_counter(&self) -> SharedCounter` -- another handle to same counter
///
/// ## Hints:
/// - `Rc::new(RefCell::new(0))` creates shared mutable state
/// - `self.count.borrow()` returns Ref<i32> for reading
/// - `self.count.borrow_mut()` returns RefMut<i32> for writing
/// - `*self.count.borrow_mut() += 1` increments the inner value
/// - `Rc::clone(&self.count)` creates a new handle to the same RefCell
///
/// ## Tests: 10

use kata_harness::run_tests;
use std::cell::RefCell;
use std::rc::Rc;

// --- Implement this struct and its methods ---

struct SharedCounter {
    count: Rc<RefCell<i32>>,
}

impl SharedCounter {
    /// Create a new SharedCounter starting at 0.
    fn new() -> SharedCounter {
        // TODO: wrap 0 in Rc<RefCell<i32>>
        todo!()
    }

    /// Increment the counter by 1.
    /// Note: this takes &self (shared reference), NOT &mut self!
    /// This is the whole point of RefCell -- mutate through a shared reference.
    fn increment(&self) {
        // TODO: borrow_mut the RefCell and add 1
        todo!()
    }

    /// Read the current value of the counter.
    fn get(&self) -> i32 {
        // TODO: borrow the RefCell and return the value
        todo!()
    }

    /// Create another SharedCounter that points to the SAME underlying counter.
    /// Both the original and the clone will see each other's increments.
    fn clone_counter(&self) -> SharedCounter {
        // TODO: Rc::clone the inner count, wrap in new SharedCounter
        todo!()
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
        // c2 sees c1's increment because they share the same RefCell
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
        let c3 = c2.clone_counter();  // clone of a clone
        c3.increment();
        assert_eq!(c1.get(), 1);
    },

    "independent counters are separate" => {
        let c1 = SharedCounter::new();
        let c2 = SharedCounter::new();  // separate counter, NOT a clone
        c1.increment();
        c1.increment();
        assert_eq!(c1.get(), 2);
        assert_eq!(c2.get(), 0);  // c2 is unaffected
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
