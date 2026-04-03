/// # FFI Basics Kata -- Solution
///
/// C calling conventions and #[repr(C)] struct layout.

use kata_harness::run_tests;
use std::mem;

#[repr(C)]
struct Point {
    x: f64,
    y: f64,
}

#[repr(C)]
struct Color {
    r: u8,
    g: u8,
    b: u8,
    a: u8,
}

extern "C" fn add_c_style(a: i32, b: i32) -> i32 {
    a + b
}

extern "C" fn multiply_c_style(a: i32, b: i32) -> i32 {
    a * b
}

fn point_distance(a: &Point, b: &Point) -> f64 {
    let dx = a.x - b.x;
    let dy = a.y - b.y;
    (dx * dx + dy * dy).sqrt()
}

fn size_of_point() -> usize {
    mem::size_of::<Point>()
}

fn offset_of_y() -> usize {
    mem::size_of::<f64>()
}

// --- Tests ---

run_tests! {
    "FFI Basics",

    "add_c_style" => {
        assert_eq!(add_c_style(3, 4), 7);
        assert_eq!(add_c_style(-1, 1), 0);
    },

    "multiply_c_style" => {
        assert_eq!(multiply_c_style(3, 4), 12);
        assert_eq!(multiply_c_style(-2, 5), -10);
    },

    "point_distance" => {
        let a = Point { x: 0.0, y: 0.0 };
        let b = Point { x: 3.0, y: 4.0 };
        let d = point_distance(&a, &b);
        assert!((d - 5.0).abs() < 1e-10);
    },

    "size_of_point is 16" => {
        assert_eq!(size_of_point(), 16);
    },

    "offset_of_y is 8" => {
        assert_eq!(offset_of_y(), 8);
    },

    "color size is 4" => {
        assert_eq!(mem::size_of::<Color>(), 4);
    },
}
