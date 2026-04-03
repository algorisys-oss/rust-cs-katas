/// # Derive Basics Kata -- Solution
///
/// Working with derive macros and manual trait implementations.

use kata_harness::run_tests;
use std::fmt;

#[derive(Debug, Clone, PartialEq)]
struct Point {
    x: f64,
    y: f64,
}

#[derive(Debug, Clone, PartialEq)]
struct Color {
    r: u8,
    g: u8,
    b: u8,
}

impl fmt::Display for Color {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "rgb({}, {}, {})", self.r, self.g, self.b)
    }
}

struct Config {
    width: u32,
    height: u32,
    title: String,
}

impl Default for Config {
    fn default() -> Self {
        Config {
            width: 800,
            height: 600,
            title: String::from("Untitled"),
        }
    }
}

fn format_point(p: &Point) -> String {
    format!("{:?}", p)
}

fn clone_and_modify(p: &Point, dx: f64, dy: f64) -> Point {
    let mut cloned = p.clone();
    cloned.x += dx;
    cloned.y += dy;
    cloned
}

fn display_color(c: &Color) -> String {
    format!("{}", c)
}

fn default_config() -> Config {
    Config::default()
}

fn config_with_title(title: &str) -> Config {
    Config {
        title: String::from(title),
        ..Config::default()
    }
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
        assert_eq!(p.x, 1.0);
        assert_eq!(p.y, 2.0);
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
        assert_eq!(cfg.width, 800);
        assert_eq!(cfg.height, 600);
    },

    "clone color independence" => {
        let c1 = Color { r: 100, g: 200, b: 50 };
        let mut c2 = c1.clone();
        c2.r = 0;
        assert_eq!(c1.r, 100);
        assert_eq!(c2.r, 0);
    },
}
