/// # Raw Pointers Kata
///
/// Practice using raw pointers (*const T, *mut T) inside safe wrappers.
/// Remember: creating raw pointers is safe, dereferencing them requires unsafe.
///
/// ## Functions to implement:
/// - `swap_values(a: &mut i32, b: &mut i32)` -- swap using raw pointers
/// - `sum_raw_slice(ptr: *const i32, len: usize) -> i32` -- unsafe: sum via raw ptr
/// - `safe_sum(slice: &[i32]) -> i32` -- safe wrapper around sum_raw_slice
/// - `read_at_offset(ptr: *const i32, offset: usize) -> i32` -- unsafe: pointer arithmetic
/// - `write_at_offset(ptr: *mut i32, offset: usize, value: i32)` -- unsafe: write via ptr
///
/// ## Hints:
/// - swap_values: convert &mut to *mut, use std::ptr::swap or read/write
/// - sum_raw_slice: use ptr.add(i) to advance the pointer, then *ptr to read
/// - safe_sum: get the raw pointer from a slice with slice.as_ptr()
/// - read_at_offset: use ptr.add(offset) then dereference
///
/// ## Tests: 10

use kata_harness::run_tests;

/// Swap two values using raw pointers internally.
/// This demonstrates: safe API, unsafe implementation.
fn swap_values(_a: &mut i32, _b: &mut i32) {
    // TODO: convert to raw pointers, use unsafe { std::ptr::swap(pa, pb) }
    todo!()
}

/// Sum `len` i32 values starting at `ptr`.
/// # Safety
/// `ptr` must point to a valid array of at least `len` i32 values.
unsafe fn sum_raw_slice(_ptr: *const i32, _len: usize) -> i32 {
    // TODO: iterate i from 0..len, sum *ptr.add(i)
    todo!()
}

/// Safe wrapper: sum all elements of a slice using sum_raw_slice internally.
fn safe_sum(_slice: &[i32]) -> i32 {
    // TODO: call unsafe { sum_raw_slice(slice.as_ptr(), slice.len()) }
    todo!()
}

/// Read the value at a given offset from a pointer.
/// # Safety
/// `ptr` must point to a valid array with at least `offset + 1` elements.
unsafe fn read_at_offset(_ptr: *const i32, _offset: usize) -> i32 {
    // TODO: *ptr.add(offset)
    todo!()
}

/// Write a value at a given offset from a pointer.
/// # Safety
/// `ptr` must point to a valid mutable array with at least `offset + 1` elements.
unsafe fn write_at_offset(_ptr: *mut i32, _offset: usize, _value: i32) {
    // TODO: *ptr.add(offset) = value
    todo!()
}

// --- Tests ---

run_tests! {
    "Raw Pointers",

    "swap_values basic" => {
        let mut a = 10;
        let mut b = 20;
        swap_values(&mut a, &mut b);
        assert_eq!(a, 20);
        assert_eq!(b, 10);
    },

    "swap_values same value" => {
        let mut a = 42;
        let mut b = 42;
        swap_values(&mut a, &mut b);
        assert_eq!(a, 42);
        assert_eq!(b, 42);
    },

    "sum_raw_slice basic" => {
        let data = [1, 2, 3, 4, 5];
        let sum = unsafe { sum_raw_slice(data.as_ptr(), data.len()) };
        assert_eq!(sum, 15);
    },

    "sum_raw_slice empty" => {
        let data: [i32; 0] = [];
        let sum = unsafe { sum_raw_slice(data.as_ptr(), 0) };
        assert_eq!(sum, 0);
    },

    "sum_raw_slice single" => {
        let data = [42];
        let sum = unsafe { sum_raw_slice(data.as_ptr(), 1) };
        assert_eq!(sum, 42);
    },

    "safe_sum basic" => {
        assert_eq!(safe_sum(&[1, 2, 3, 4, 5]), 15);
    },

    "safe_sum empty" => {
        assert_eq!(safe_sum(&[]), 0);
    },

    "read_at_offset" => {
        let data = [10, 20, 30, 40];
        let val = unsafe { read_at_offset(data.as_ptr(), 2) };
        assert_eq!(val, 30);
    },

    "write_at_offset" => {
        let mut data = [10, 20, 30, 40];
        unsafe { write_at_offset(data.as_mut_ptr(), 1, 99) };
        assert_eq!(data[1], 99);
    },

    "round trip read write" => {
        let mut data = [0i32; 4];
        for i in 0..4 {
            unsafe { write_at_offset(data.as_mut_ptr(), i, (i * 10) as i32) };
        }
        for i in 0..4 {
            let val = unsafe { read_at_offset(data.as_ptr(), i) };
            assert_eq!(val, (i * 10) as i32);
        }
    },
}
