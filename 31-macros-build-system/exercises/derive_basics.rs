/// # Derive Basics Kata
///
/// Work with derive macros and manual trait implementations.
/// Understand what #[derive(...)] generates and when to implement manually.
///
/// ## Types to implement:
/// - `#[derive(Debug, Clone, PartialEq)] struct Point { x: f64, y: f64 }`
/// - `struct Color { r: u8, g: u8, b: u8 }` -- with manual Display impl
/// - `struct Config { width: u32, height: u32, title: String }` -- with Default impl
///
/// ## Functions to implement:
/// - `fn format_point(p: &Point) -> String` -- use Debug formatting
/// - `fn clone_and_modify(p: &Point, dx: f64, dy: f64) -> Point` -- clone then modify
/// - `fn display_color(c: &Color) -> String` -- use Display formatting
/// - `fn default_config() -> Config` -- use Default::default()
/// - `fn config_with_title(title: &str) -> Config` -- default but with custom title
///
/// ## Hints:
/// - format!("{:?}", p) uses Debug, format!("{}", c) uses Display
/// - Clone: p.clone() creates an independent copy
/// - Default: Config::default() creates a config with default values
/// - Implement Display with impl fmt::Display for Color { fn fmt(...) }
///
/// ## Tests: 8

use kata_harness::run_tests;
use std::fmt;

/// A 2D point with derived traits.
#[derive(Debug, Clone, PartialEq)]
struct Point {
    x: f64,
    y: f64,
}

/// An RGB color. We'll implement Display manually instead of deriving it.
#[derive(Debug, Clone, PartialEq)]
struct Color {
    r: u8,
    g: u8,
    b: u8,
}

// TODO: implement fmt::Display for Color
// Format as "rgb(R, G, B)" e.g. "rgb(255, 128, 0)"
impl fmt::Display for Color {
    fn fmt(&self, _f: &mut fmt::Formatter<'_>) -> fmt::Result {
        // TODO: write!(f, "rgb({}, {}, {})", self.r, self.g, self.b)
        todo!()
    }
}

/// Application configuration with sensible defaults.
struct Config {
    width: u32,
    height: u32,
    title: String,
}

// TODO: implement Default for Config
// Default values: width=800, height=600, title="Untitled"
impl Default for Config {
    fn default() -> Self {
        // TODO: return Config with default values
        todo!()
    }
}

/// Format a Point using its Debug representation.
fn format_point(_p: &Point) -> String {
    // TODO: format!("{:?}", p)
    todo!()
}

/// Clone a point and modify the clone by adding dx and dy.
fn clone_and_modify(_p: &Point, _dx: f64, _dy: f64) -> Point {
    // TODO: clone p, add dx to x and dy to y, return the clone
    todo!()
}

/// Format a Color using its Display representation.
fn display_color(_c: &Color) -> String {
    // TODO: format!("{}", c) -- uses Display trait
    todo!()
}

/// Create a Config with all default values.
fn default_config() -> Config {
    // TODO: Config::default()
    todo!()
}

/// Create a Config with default values but a custom title.
fn config_with_title(_title: &str) -> Config {
    // TODO: start with default, override title
    todo!()
}

// --- Tests ---

run_tests! {
    "Derive Basics",

    "debug format point" => {
        let p = Point { x: 1.0, y: 2.5 };
        let s = format_point(&p);
        assert!(s.contains("1.0"));
        assert!(s.contains("2.5"));
        assert!(s.contains("Point"));
    },

    "clone and modify" => {
        let p = Point { x: 1.0, y: 2.0 };
        let p2 = clone_and_modify(&p, 10.0, 20.0);
        // Original unchanged
        assert_eq!(p.x, 1.0);
        assert_eq!(p.y, 2.0);
        // Clone modified
        assert_eq!(p2.x, 11.0);
        assert_eq!(p2.y, 22.0);
    },

    "partial_eq points" => {
        let a = Point { x: 1.0, y: 2.0 };
        let b = Point { x: 1.0, y: 2.0 };
        let c = Point { x: 3.0, y: 4.0 };
        assert_eq!(a, b);
        assert_ne!(a, c);
    },

    "display color" => {
        let c = Color { r: 255, g: 128, b: 0 };
        assert_eq!(display_color(&c), "rgb(255, 128, 0)");
    },

    "display color black" => {
        let c = Color { r: 0, g: 0, b: 0 };
        assert_eq!(display_color(&c), "rgb(0, 0, 0)");
    },

    "default config" => {
        let cfg = default_config();
        assert_eq!(cfg.width, 800);
        assert_eq!(cfg.height, 600);
        assert_eq!(cfg.title, "Untitled");
    },

    "config with title" => {
        let cfg = config_with_title("My App");
        assert_eq!(cfg.title, "My App");
        assert_eq!(cfg.width, 800);  // still default
        assert_eq!(cfg.height, 600); // still default
    },

    "clone color independence" => {
        let c1 = Color { r: 100, g: 200, b: 50 };
        let mut c2 = c1.clone();
        c2.r = 0;
        assert_eq!(c1.r, 100); // original unchanged
        assert_eq!(c2.r, 0);
    },
}
