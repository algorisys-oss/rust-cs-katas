/// # Enums and Option Kata -- Solution
///
/// Demonstrates enum variants with data, pattern matching on enums,
/// and idiomatic Option<T> usage.

use kata_harness::run_tests;

enum Shape {
    Circle(f64),
    Rectangle(f64, f64),
    Triangle(f64, f64, f64),
}

impl Shape {
    fn area(&self) -> f64 {
        match self {
            Shape::Circle(r) => std::f64::consts::PI * r * r,
            Shape::Rectangle(w, h) => w * h,
            Shape::Triangle(a, b, c) => {
                let s = (a + b + c) / 2.0;
                (s * (s - a) * (s - b) * (s - c)).sqrt()
            }
        }
    }

    fn perimeter(&self) -> f64 {
        match self {
            Shape::Circle(r) => 2.0 * std::f64::consts::PI * r,
            Shape::Rectangle(w, h) => 2.0 * (w + h),
            Shape::Triangle(a, b, c) => a + b + c,
        }
    }

    fn describe(&self) -> String {
        match self {
            Shape::Circle(r) => format!("Circle with radius {}", r),
            Shape::Rectangle(w, h) => format!("Rectangle {} x {}", w, h),
            Shape::Triangle(a, b, c) => format!("Triangle with sides {}, {}, {}", a, b, c),
        }
    }
}

/// Return the first element of a slice, or None if empty.
fn safe_head(v: &[i32]) -> Option<i32> {
    if v.is_empty() {
        None
    } else {
        Some(v[0])
    }
}

/// Divide a by b, returning None if b is zero.
fn safe_divide(a: f64, b: f64) -> Option<f64> {
    if b == 0.0 {
        None
    } else {
        Some(a / b)
    }
}

/// Find the index of needle in haystack, or None if not found.
fn find_index(haystack: &[i32], needle: i32) -> Option<usize> {
    for (i, &val) in haystack.iter().enumerate() {
        if val == needle {
            return Some(i);
        }
    }
    None
}

/// Double the value inside an Option using .map().
fn double_option(opt: Option<i32>) -> Option<i32> {
    opt.map(|x| x * 2)
}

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
