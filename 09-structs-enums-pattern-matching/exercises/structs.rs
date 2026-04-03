/// # Structs Kata
///
/// Practice defining structs, implementing methods with `impl` blocks,
/// and using associated functions as constructors.
///
/// ## Types to implement:
///
/// ### Point
/// - `Point::new(x, y) -> Point`
/// - `Point::origin() -> Point` (associated function, returns (0, 0))
/// - `Point::distance_to(&self, other: &Point) -> f64`
/// - `Point::translate(&mut self, dx: f64, dy: f64)`
///
/// ### Rectangle
/// - `Rectangle::new(top_left: Point, bottom_right: Point) -> Rectangle`
/// - `Rectangle::width(&self) -> f64`
/// - `Rectangle::height(&self) -> f64`
/// - `Rectangle::area(&self) -> f64`
/// - `Rectangle::contains(&self, point: &Point) -> bool`
///
/// ## Hints:
/// - Use `#[derive(Debug, Clone, PartialEq)]` on your structs
/// - `f64::sqrt()` computes square root, `f64::powi(n)` raises to integer power
/// - `f64::abs()` returns absolute value
/// - For `contains`, a point is inside if its x is between left and right edges
///   AND its y is between top and bottom edges (inclusive).
///
/// ## Tests: 12

use kata_harness::run_tests;

// --- Structs ---

/// A 2D point with x and y coordinates.
#[derive(Debug, Clone, PartialEq)]
struct Point {
    x: f64,
    y: f64,
}

impl Point {
    fn new(x: f64, y: f64) -> Self {
        // TODO: create a Point with the given x and y
        todo!()
    }

    fn origin() -> Self {
        // TODO: return a Point at (0.0, 0.0)
        todo!()
    }

    fn distance_to(&self, _other: &Point) -> f64 {
        // TODO: compute Euclidean distance: sqrt((x2-x1)^2 + (y2-y1)^2)
        todo!()
    }

    fn translate(&mut self, _dx: f64, _dy: f64) {
        // TODO: add dx to self.x and dy to self.y
        todo!()
    }
}

/// A rectangle defined by its top-left and bottom-right corners.
#[derive(Debug, Clone, PartialEq)]
struct Rectangle {
    top_left: Point,
    bottom_right: Point,
}

impl Rectangle {
    fn new(top_left: Point, bottom_right: Point) -> Self {
        // TODO: create a Rectangle from two corner points
        todo!()
    }

    fn width(&self) -> f64 {
        // TODO: compute width (absolute difference in x)
        todo!()
    }

    fn height(&self) -> f64 {
        // TODO: compute height (absolute difference in y)
        todo!()
    }

    fn area(&self) -> f64 {
        // TODO: width * height
        todo!()
    }

    fn contains(&self, _point: &Point) -> bool {
        // TODO: check if point is within the rectangle bounds (inclusive)
        todo!()
    }
}

// --- Tests ---

run_tests! {
    "Structs: Point and Rectangle",

    "Point::new creates a point" => {
        let p = Point::new(3.0, 4.0);
        assert!((p.x - 3.0).abs() < 1e-9);
        assert!((p.y - 4.0).abs() < 1e-9);
    },

    "Point::origin returns (0, 0)" => {
        let o = Point::origin();
        assert!((o.x - 0.0).abs() < 1e-9);
        assert!((o.y - 0.0).abs() < 1e-9);
    },

    "distance from origin to (3, 4) is 5" => {
        let a = Point::origin();
        let b = Point::new(3.0, 4.0);
        assert!((a.distance_to(&b) - 5.0).abs() < 1e-9);
    },

    "distance between (1, 1) and (4, 5) is 5" => {
        let a = Point::new(1.0, 1.0);
        let b = Point::new(4.0, 5.0);
        assert!((a.distance_to(&b) - 5.0).abs() < 1e-9);
    },

    "distance to self is 0" => {
        let p = Point::new(7.0, -3.0);
        assert!((p.distance_to(&p) - 0.0).abs() < 1e-9);
    },

    "translate moves a point" => {
        let mut p = Point::new(1.0, 2.0);
        p.translate(3.0, -1.0);
        assert!((p.x - 4.0).abs() < 1e-9);
        assert!((p.y - 1.0).abs() < 1e-9);
    },

    "Point derives Debug" => {
        let p = Point::new(1.0, 2.0);
        let debug = format!("{:?}", p);
        assert!(debug.contains("1.0"));
    },

    "Rectangle::width" => {
        let r = Rectangle::new(Point::new(0.0, 0.0), Point::new(5.0, 3.0));
        assert!((r.width() - 5.0).abs() < 1e-9);
    },

    "Rectangle::height" => {
        let r = Rectangle::new(Point::new(0.0, 0.0), Point::new(5.0, 3.0));
        assert!((r.height() - 3.0).abs() < 1e-9);
    },

    "Rectangle::area" => {
        let r = Rectangle::new(Point::new(1.0, 1.0), Point::new(4.0, 5.0));
        assert!((r.area() - 12.0).abs() < 1e-9);
    },

    "Rectangle::contains -- point inside" => {
        let r = Rectangle::new(Point::new(0.0, 0.0), Point::new(10.0, 10.0));
        assert!(r.contains(&Point::new(5.0, 5.0)));
    },

    "Rectangle::contains -- point outside" => {
        let r = Rectangle::new(Point::new(0.0, 0.0), Point::new(10.0, 10.0));
        assert!(!r.contains(&Point::new(15.0, 5.0)));
    },
}
