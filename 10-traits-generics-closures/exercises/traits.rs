/// # Traits Kata
///
/// Practice defining traits, implementing them for types, and using both
/// static (monomorphization) and dynamic (vtable) dispatch.
///
/// ## Types and traits to implement:
/// - `trait Describable { fn describe(&self) -> String; }`
/// - `trait Area { fn area(&self) -> f64; }`
/// - `struct Circle { radius: f64 }` -- implement Describable, Area, Display
/// - `struct Square { side: f64 }` -- implement Describable, Area, Display
/// - `fn print_area(shape: &dyn Area) -> String` -- dynamic dispatch
/// - `fn largest_area<T: Area>(shapes: &[T]) -> f64` -- static dispatch
/// - `trait Printable: std::fmt::Display { fn print(&self) -> String; }` -- supertrait
/// - Implement Printable for Circle and Square
///
/// ## Hints:
/// - Area of circle: PI * radius^2 (use std::f64::consts::PI)
/// - Area of square: side * side
/// - Display for Circle: "Circle(r=3.0)"
/// - Display for Square: "Square(s=4.0)"
/// - print_area returns format!("Area: {:.2}", shape.area())
/// - largest_area returns the maximum area from a slice of shapes
///
/// ## Tests: 12

use kata_harness::run_tests;
use std::f64::consts::PI;
use std::fmt;

// --- Define traits ---

/// A trait for types that can describe themselves.
trait Describable {
    // TODO: define fn describe(&self) -> String
    fn describe(&self) -> String;
}

/// A trait for shapes that have an area.
trait Area {
    // TODO: define fn area(&self) -> f64
    fn area(&self) -> f64;
}

/// A supertrait: any type implementing Printable must also implement Display.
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
        // TODO: return "A circle with radius <radius>"
        todo!()
    }
}

impl Area for Circle {
    fn area(&self) -> f64 {
        // TODO: PI * radius * radius
        todo!()
    }
}

impl fmt::Display for Circle {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        // TODO: write "Circle(r=<radius>)"
        todo!()
    }
}

impl Printable for Circle {}

// --- Implement traits for Square ---

impl Describable for Square {
    fn describe(&self) -> String {
        // TODO: return "A square with side <side>"
        todo!()
    }
}

impl Area for Square {
    fn area(&self) -> f64 {
        // TODO: side * side
        todo!()
    }
}

impl fmt::Display for Square {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        // TODO: write "Square(s=<side>)"
        todo!()
    }
}

impl Printable for Square {}

// --- Functions using traits ---

/// Dynamic dispatch: accepts any type implementing Area via a trait object.
/// Returns a string like "Area: 28.27"
fn print_area(_shape: &dyn Area) -> String {
    // TODO: format!("Area: {:.2}", shape.area())
    todo!()
}

/// Static dispatch: finds the largest area in a slice of same-type shapes.
/// Returns 0.0 for an empty slice.
fn largest_area<T: Area>(_shapes: &[T]) -> f64 {
    // TODO: iterate through shapes, find the one with the largest area
    todo!()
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
