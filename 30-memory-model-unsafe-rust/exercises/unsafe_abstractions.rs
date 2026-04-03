/// # Unsafe Abstractions Kata
///
/// Build a simple Box reimplementation using raw pointers.
/// The unsafe code is internal; the API is safe.
///
/// ## Types to implement:
/// - `MyBox<T> { ptr: *mut T }`
///
/// ## Methods to implement:
/// - `MyBox::new(value: T) -> Self` -- allocate on heap
/// - `MyBox::as_ref(&self) -> &T` -- get shared reference
/// - `MyBox::as_mut(&mut self) -> &mut T` -- get mutable reference
/// - `MyBox::into_inner(self) -> T` -- consume box, return value
/// - `impl Drop for MyBox<T>` -- deallocate
///
/// ## Hints:
/// - Use std::alloc::{alloc, dealloc, Layout} for manual allocation
/// - new: alloc layout for T, write value with ptr::write
/// - as_ref: unsafe { &*self.ptr }
/// - as_mut: unsafe { &mut *self.ptr }
/// - into_inner: read value with ptr::read, dealloc, use ManuallyDrop to skip Drop
/// - Drop: call ptr::drop_in_place then dealloc
///
/// ## Tests: 8

use kata_harness::run_tests;
use std::alloc::{alloc, dealloc, Layout};
use std::ptr;

/// A simple heap-allocated box, reimplementing Box<T> from scratch.
/// All unsafe is contained inside -- the public API is safe.
struct MyBox<T> {
    ptr: *mut T,
}

impl<T> MyBox<T> {
    /// Allocate space on the heap and store `value` there.
    fn new(_value: T) -> Self {
        // TODO: get Layout for T, alloc, write value to pointer
        let _ = (alloc, Layout::new::<T>(), ptr::write::<T>); // hints
        todo!()
    }

    /// Get a shared reference to the contained value.
    fn as_ref(&self) -> &T {
        // TODO: unsafe { &*self.ptr }
        todo!()
    }

    /// Get a mutable reference to the contained value.
    fn as_mut(&mut self) -> &mut T {
        // TODO: unsafe { &mut *self.ptr }
        todo!()
    }

    /// Consume the box and return the contained value.
    fn into_inner(self) -> T {
        // TODO: read the value with ptr::read, dealloc the memory
        // TODO: use std::mem::forget(self) to prevent Drop from running
        let _ = (ptr::read::<T>, dealloc, std::mem::forget::<Self>); // hints
        todo!()
    }
}

impl<T> Drop for MyBox<T> {
    fn drop(&mut self) {
        // TODO: drop_in_place the value, then dealloc the memory
        // TODO: unsafe { ptr::drop_in_place(self.ptr); dealloc(...) }
        let _ = (ptr::drop_in_place::<T>, dealloc); // hints
        todo!()
    }
}

// --- Tests ---

run_tests! {
    "Unsafe Abstractions (MyBox)",

    "new and as_ref" => {
        let b = MyBox::new(42);
        assert_eq!(*b.as_ref(), 42);
    },

    "as_mut modifies value" => {
        let mut b = MyBox::new(10);
        *b.as_mut() = 20;
        assert_eq!(*b.as_ref(), 20);
    },

    "into_inner returns value" => {
        let b = MyBox::new(String::from("hello"));
        let s = b.into_inner();
        assert_eq!(s, "hello");
    },

    "works with string" => {
        let b = MyBox::new(String::from("world"));
        assert_eq!(b.as_ref(), "world");
    },

    "works with zero-sized type" => {
        let b = MyBox::new(());
        assert_eq!(*b.as_ref(), ());
    },

    "multiple boxes independent" => {
        let b1 = MyBox::new(1);
        let b2 = MyBox::new(2);
        assert_eq!(*b1.as_ref(), 1);
        assert_eq!(*b2.as_ref(), 2);
    },

    "modify does not affect other" => {
        let mut b1 = MyBox::new(10);
        let b2 = MyBox::new(10);
        *b1.as_mut() = 99;
        assert_eq!(*b1.as_ref(), 99);
        assert_eq!(*b2.as_ref(), 10);
    },

    "into_inner with complex type" => {
        let b = MyBox::new(vec![1, 2, 3]);
        let v = b.into_inner();
        assert_eq!(v, vec![1, 2, 3]);
    },
}
