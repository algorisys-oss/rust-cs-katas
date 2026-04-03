/// # Unsafe Abstractions Kata -- Solution
///
/// A simple Box reimplementation using raw pointers.

use kata_harness::run_tests;
use std::alloc::{alloc, dealloc, Layout};
use std::ptr;

struct MyBox<T> {
    ptr: *mut T,
}

impl<T> MyBox<T> {
    fn new(value: T) -> Self {
        let layout = Layout::new::<T>();
        let ptr = if layout.size() == 0 {
            // Zero-sized types don't need allocation, use a dangling pointer
            std::ptr::NonNull::dangling().as_ptr()
        } else {
            let raw = unsafe { alloc(layout) } as *mut T;
            if raw.is_null() {
                std::alloc::handle_alloc_error(layout);
            }
            raw
        };
        unsafe {
            ptr::write(ptr, value);
        }
        MyBox { ptr }
    }

    fn as_ref(&self) -> &T {
        unsafe { &*self.ptr }
    }

    fn as_mut(&mut self) -> &mut T {
        unsafe { &mut *self.ptr }
    }

    fn into_inner(self) -> T {
        let value = unsafe { ptr::read(self.ptr) };
        let layout = Layout::new::<T>();
        if layout.size() != 0 {
            unsafe {
                dealloc(self.ptr as *mut u8, layout);
            }
        }
        std::mem::forget(self); // prevent Drop from running
        value
    }
}

impl<T> Drop for MyBox<T> {
    fn drop(&mut self) {
        unsafe {
            ptr::drop_in_place(self.ptr);
        }
        let layout = Layout::new::<T>();
        if layout.size() != 0 {
            unsafe {
                dealloc(self.ptr as *mut u8, layout);
            }
        }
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
