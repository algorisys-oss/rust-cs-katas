/// # Structs Kata -- Solution
///
/// Demonstrates struct definition, impl blocks, methods, and associated functions.

use kata_harness::run_tests;

#[derive(Debug, Clone, PartialEq)]
struct Point {
    x: f64,
    y: f64,
}

impl Point {
    fn new(x: f64, y: f64) -> Self {
        Self { x, y }
    }

    fn origin() -> Self {
        Self { x: 0.0, y: 0.0 }
    }

    fn distance_to(&self, other: &Point) -> f64 {
        ((self.x - other.x).powi(2) + (self.y - other.y).powi(2)).sqrt()
    }

    fn translate(&mut self, dx: f64, dy: f64) {
        self.x += dx;
        self.y += dy;
    }
}

#[derive(Debug, Clone, PartialEq)]
struct Rectangle {
    top_left: Point,
    bottom_right: Point,
}

impl Rectangle {
    fn new(top_left: Point, bottom_right: Point) -> Self {
        Self { top_left, bottom_right }
    }

    fn width(&self) -> f64 {
        (self.bottom_right.x - self.top_left.x).abs()
    }

    fn height(&self) -> f64 {
        (self.bottom_right.y - self.top_left.y).abs()
    }

    fn area(&self) -> f64 {
        self.width() * self.height()
    }

    fn contains(&self, point: &Point) -> bool {
        point.x >= self.top_left.x
            && point.x <= self.bottom_right.x
            && point.y >= self.top_left.y
            && point.y <= self.bottom_right.y
    }
}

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
