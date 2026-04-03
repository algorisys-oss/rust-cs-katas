/// # FFI Basics Kata
///
/// Demonstrate Foreign Function Interface concepts without actual C linking.
/// We write Rust functions with C calling conventions and use #[repr(C)] structs.
///
/// ## Functions to implement:
/// - `extern "C" fn add_c_style(a: i32, b: i32) -> i32`
/// - `extern "C" fn multiply_c_style(a: i32, b: i32) -> i32`
/// - `fn point_distance(a: &Point, b: &Point) -> f64` -- using repr(C) structs
/// - `fn size_of_point() -> usize` -- demonstrate predictable layout
/// - `fn offset_of_y() -> usize` -- demonstrate field offset
///
/// ## Types to implement:
/// - `#[repr(C)] struct Point { x: f64, y: f64 }`
/// - `#[repr(C)] struct Color { r: u8, g: u8, b: u8, a: u8 }`
///
/// ## Hints:
/// - extern "C" functions use the C calling convention (parameter passing, etc.)
/// - #[repr(C)] makes struct layout match C: fields in declaration order, C padding rules
/// - Without repr(C), Rust may reorder fields for efficiency
/// - size_of::<Point>() gives the total size
/// - For offset_of_y: size_of::<f64>() because x comes first with no padding
///
/// ## Tests: 6

use kata_harness::run_tests;
use std::mem;

/// A 2D point with C-compatible layout.
/// #[repr(C)] guarantees: x is at offset 0, y is at offset size_of::<f64>().
#[repr(C)]
struct Point {
    x: f64,
    y: f64,
}

/// An RGBA color with C-compatible layout.
/// 4 bytes, no padding needed (all fields are u8).
#[repr(C)]
struct Color {
    r: u8,
    g: u8,
    b: u8,
    a: u8,
}

/// Add two i32 values using C calling convention.
/// In real FFI, this function could be called from C code.
extern "C" fn add_c_style(_a: i32, _b: i32) -> i32 {
    // TODO: return a + b
    todo!()
}

/// Multiply two i32 values using C calling convention.
extern "C" fn multiply_c_style(_a: i32, _b: i32) -> i32 {
    // TODO: return a * b
    todo!()
}

/// Compute the Euclidean distance between two repr(C) Points.
fn point_distance(_a: &Point, _b: &Point) -> f64 {
    // TODO: sqrt((a.x - b.x)^2 + (a.y - b.y)^2)
    todo!()
}

/// Return the size of a Point struct (should be 16 bytes: two f64s).
fn size_of_point() -> usize {
    // TODO: use std::mem::size_of::<Point>()
    let _ = mem::size_of::<Point>; // hint
    todo!()
}

/// Return the offset of the `y` field in Point.
/// With #[repr(C)], this is simply size_of::<f64>() (8 bytes).
fn offset_of_y() -> usize {
    // TODO: return size_of::<f64>() since x comes first with no padding
    todo!()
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
        // repr(C) Color with 4 u8 fields should be exactly 4 bytes
        assert_eq!(mem::size_of::<Color>(), 4);
    },
}
