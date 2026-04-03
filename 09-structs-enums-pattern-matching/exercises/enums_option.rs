/// # Enums and Option Kata
///
/// Practice defining enums with data, implementing methods on enums,
/// and working with Option<T> for safe "maybe" values.
///
/// ## Types and functions to implement:
///
/// ### Shape enum
/// - `enum Shape { Circle(f64), Rectangle(f64, f64), Triangle(f64, f64, f64) }`
/// - `Shape::area(&self) -> f64`
/// - `Shape::perimeter(&self) -> f64`
/// - `Shape::describe(&self) -> String`
///
/// ### Option exercises (free functions)
/// - `safe_head(v: &[i32]) -> Option<i32>` -- first element or None
/// - `safe_divide(a: f64, b: f64) -> Option<f64>` -- None if divisor is 0
/// - `find_index(haystack: &[i32], needle: i32) -> Option<usize>` -- index of needle
/// - `double_option(opt: Option<i32>) -> Option<i32>` -- double the inner value using .map()
///
/// ## Hints:
/// - For Triangle area, use Heron's formula:
///   s = (a + b + c) / 2
///   area = sqrt(s * (s-a) * (s-b) * (s-c))
/// - `std::f64::consts::PI` gives you pi
/// - `describe` should return strings like "Circle with radius 5"
///   "Rectangle 3 x 4", "Triangle with sides 3, 4, 5"
/// - For `safe_divide`, check if b is 0.0 before dividing
///
/// ## Tests: 12

use kata_harness::run_tests;

// --- Shape enum ---

enum Shape {
    Circle(f64),
    Rectangle(f64, f64),
    Triangle(f64, f64, f64),
}

impl Shape {
    fn area(&self) -> f64 {
        // TODO: use match to compute area for each variant
        // Circle: PI * r * r
        // Rectangle: w * h
        // Triangle: Heron's formula
        todo!()
    }

    fn perimeter(&self) -> f64 {
        // TODO: use match to compute perimeter for each variant
        // Circle: 2 * PI * r
        // Rectangle: 2 * (w + h)
        // Triangle: a + b + c
        todo!()
    }

    fn describe(&self) -> String {
        // TODO: return descriptive string for each variant
        // "Circle with radius 5", "Rectangle 3 x 4", "Triangle with sides 3, 4, 5"
        todo!()
    }
}

// --- Option exercises ---

/// Return the first element of a slice, or None if empty.
fn safe_head(_v: &[i32]) -> Option<i32> {
    // TODO: check if the slice is empty; if not, return Some of the first element
    todo!()
}

/// Divide a by b, returning None if b is zero.
fn safe_divide(_a: f64, _b: f64) -> Option<f64> {
    // TODO: check if b is 0.0; if so, return None; otherwise return Some(a / b)
    todo!()
}

/// Find the index of needle in haystack, or None if not found.
fn find_index(_haystack: &[i32], _needle: i32) -> Option<usize> {
    // TODO: iterate through the slice and return Some(index) when found
    todo!()
}

/// Double the value inside an Option using .map().
fn double_option(_opt: Option<i32>) -> Option<i32> {
    // TODO: use .map() to transform the inner value
    todo!()
}

// --- Tests ---

run_tests! {
    "Enums and Option<T>",

    "Circle area" => {
        let c = Shape::Circle(5.0);
        let expected = std::f64::consts::PI * 25.0;
        assert!((c.area() - expected).abs() < 1e-9);
    },

    "Rectangle area" => {
        let r = Shape::Rectangle(3.0, 4.0);
        assert!((r.area() - 12.0).abs() < 1e-9);
    },

    "Triangle area (3-4-5 right triangle)" => {
        let t = Shape::Triangle(3.0, 4.0, 5.0);
        assert!((t.area() - 6.0).abs() < 1e-9);
    },

    "Circle perimeter" => {
        let c = Shape::Circle(5.0);
        let expected = 2.0 * std::f64::consts::PI * 5.0;
        assert!((c.perimeter() - expected).abs() < 1e-9);
    },

    "Rectangle perimeter" => {
        let r = Shape::Rectangle(3.0, 4.0);
        assert!((r.perimeter() - 14.0).abs() < 1e-9);
    },

    "Shape::describe for Circle" => {
        let c = Shape::Circle(5.0);
        assert_eq!(c.describe(), "Circle with radius 5");
    },

    "Shape::describe for Rectangle" => {
        let r = Shape::Rectangle(3.0, 4.0);
        assert_eq!(r.describe(), "Rectangle 3 x 4");
    },

    "safe_head of non-empty slice" => {
        assert_eq!(safe_head(&[10, 20, 30]), Some(10));
    },

    "safe_head of empty slice" => {
        assert_eq!(safe_head(&[]), None);
    },

    "safe_divide normal" => {
        assert!((safe_divide(10.0, 3.0).unwrap() - 10.0 / 3.0).abs() < 1e-9);
    },

    "safe_divide by zero" => {
        assert_eq!(safe_divide(10.0, 0.0), None);
    },

    "double_option doubles Some, preserves None" => {
        assert_eq!(double_option(Some(5)), Some(10));
        assert_eq!(double_option(None), None);
    },
}
