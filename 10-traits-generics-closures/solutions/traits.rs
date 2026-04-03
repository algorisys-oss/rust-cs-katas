/// # Traits Kata -- Solution
///
/// Demonstrates defining traits, implementing them for types, and using both
/// static (monomorphization) and dynamic (vtable) dispatch.

use kata_harness::run_tests;
use std::f64::consts::PI;
use std::fmt;

// --- Define traits ---

trait Describable {
    fn describe(&self) -> String;
}

trait Area {
    fn area(&self) -> f64;
}

trait Printable: fmt::Display {
    fn print(&self) -> String {
        format!("{}", self)
    }
}

// --- Define structs ---

#[derive(Debug)]
struct Circle {
    radius: f64,
}

#[derive(Debug)]
struct Square {
    side: f64,
}

// --- Implement traits for Circle ---

impl Describable for Circle {
    fn describe(&self) -> String {
        format!("A circle with radius {}", self.radius)
    }
}

impl Area for Circle {
    fn area(&self) -> f64 {
        PI * self.radius * self.radius
    }
}

impl fmt::Display for Circle {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "Circle(r={})", self.radius)
    }
}

impl Printable for Circle {}

// --- Implement traits for Square ---

impl Describable for Square {
    fn describe(&self) -> String {
        format!("A square with side {}", self.side)
    }
}

impl Area for Square {
    fn area(&self) -> f64 {
        self.side * self.side
    }
}

impl fmt::Display for Square {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "Square(s={})", self.side)
    }
}

impl Printable for Square {}

// --- Functions using traits ---

/// Dynamic dispatch: accepts any type implementing Area via a trait object.
fn print_area(shape: &dyn Area) -> String {
    format!("Area: {:.2}", shape.area())
}

/// Static dispatch: finds the largest area in a slice of same-type shapes.
fn largest_area<T: Area>(shapes: &[T]) -> f64 {
    shapes
        .iter()
        .map(|s| s.area())
        .fold(0.0_f64, f64::max)
}

// --- Tests ---

run_tests! {
    "Traits",

    "Circle::describe" => {
        let c = Circle { radius: 3.0 };
        assert_eq!(c.describe(), "A circle with radius 3");
    },

    "Square::describe" => {
        let s = Square { side: 4.0 };
        assert_eq!(s.describe(), "A square with side 4");
    },

    "Circle::area" => {
        let c = Circle { radius: 2.0 };
        let area = c.area();
        assert!((area - 4.0 * PI).abs() < 1e-10);
    },

    "Square::area" => {
        let s = Square { side: 5.0 };
        assert!((s.area() - 25.0).abs() < 1e-10);
    },

    "print_area with Circle (dynamic dispatch)" => {
        let c = Circle { radius: 3.0 };
        assert_eq!(print_area(&c), "Area: 28.27");
    },

    "print_area with Square (dynamic dispatch)" => {
        let s = Square { side: 4.0 };
        assert_eq!(print_area(&s), "Area: 16.00");
    },

    "largest_area with circles (static dispatch)" => {
        let circles = vec![
            Circle { radius: 1.0 },
            Circle { radius: 3.0 },
            Circle { radius: 2.0 },
        ];
        let max = largest_area(&circles);
        assert!((max - 9.0 * PI).abs() < 1e-10);
    },

    "largest_area with squares (static dispatch)" => {
        let squares = vec![
            Square { side: 2.0 },
            Square { side: 5.0 },
            Square { side: 3.0 },
        ];
        assert!((largest_area(&squares) - 25.0).abs() < 1e-10);
    },

    "largest_area with empty slice" => {
        let empty: Vec<Circle> = vec![];
        assert!((largest_area(&empty) - 0.0).abs() < 1e-10);
    },

    "Display for Circle" => {
        let c = Circle { radius: 3.0 };
        assert_eq!(format!("{}", c), "Circle(r=3)");
    },

    "Display for Square" => {
        let s = Square { side: 4.0 };
        assert_eq!(format!("{}", s), "Square(s=4)");
    },

    "Printable supertrait" => {
        let c = Circle { radius: 2.5 };
        let s = Square { side: 3.5 };
        assert_eq!(c.print(), "Circle(r=2.5)");
        assert_eq!(s.print(), "Square(s=3.5)");
    },
}
