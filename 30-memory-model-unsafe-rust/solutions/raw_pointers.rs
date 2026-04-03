/// # Raw Pointers Kata -- Solution
///
/// Safe wrappers around raw pointer operations.

use kata_harness::run_tests;

fn swap_values(a: &mut i32, b: &mut i32) {
    unsafe {
        let pa: *mut i32 = a;
        let pb: *mut i32 = b;
        std::ptr::swap(pa, pb);
    }
}

unsafe fn sum_raw_slice(ptr: *const i32, len: usize) -> i32 {
    let mut sum = 0;
    for i in 0..len {
        sum += *ptr.add(i);
    }
    sum
}

fn safe_sum(slice: &[i32]) -> i32 {
    unsafe { sum_raw_slice(slice.as_ptr(), slice.len()) }
}

unsafe fn read_at_offset(ptr: *const i32, offset: usize) -> i32 {
    *ptr.add(offset)
}

unsafe fn write_at_offset(ptr: *mut i32, offset: usize, value: i32) {
    *ptr.add(offset) = value;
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
