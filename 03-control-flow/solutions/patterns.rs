//! # Patterns — Solution
//!
//! Demonstrates nested loops, string building, and symmetry in patterns.

use kata_harness::run_tests;

/// Right-aligned triangle of stars.
fn triangle(rows: usize) -> String {
    let mut lines = Vec::with_capacity(rows);
    for i in 1..=rows {
        let spaces = " ".repeat(rows - i);
        let stars = "*".repeat(i);
        lines.push(format!("{spaces}{stars}"));
    }
    lines.join("\n")
}

/// Diamond pattern. `size` is the half-height (rows in the top half including center).
fn diamond(size: usize) -> String {
    let mut lines = Vec::with_capacity(2 * size - 1);

    // Top half (including center row)
    for i in 1..=size {
        let spaces = " ".repeat(size - i);
        let stars = "*".repeat(2 * i - 1);
        lines.push(format!("{spaces}{stars}"));
    }

    // Bottom half (mirror, excluding center)
    for i in (1..size).rev() {
        let spaces = " ".repeat(size - i);
        let stars = "*".repeat(2 * i - 1);
        lines.push(format!("{spaces}{stars}"));
    }

    lines.join("\n")
}

/// Centered pyramid where row i contains the digit i repeated (2*i - 1) times.
fn number_pyramid(rows: usize) -> String {
    let mut lines = Vec::with_capacity(rows);
    for i in 1..=rows {
        let spaces = " ".repeat(rows - i);
        let digits = i.to_string().repeat(2 * i - 1);
        lines.push(format!("{spaces}{digits}"));
    }
    lines.join("\n")
}

run_tests! {
    "Patterns",

    "triangle: 1 row" => {
        assert_eq!(triangle(1), "*");
    },
    "triangle: 4 rows" => {
        let expected = "   *\n  **\n ***\n****";
        assert_eq!(triangle(4), expected);
    },
    "triangle: 5 rows" => {
        let expected = "    *\n   **\n  ***\n ****\n*****";
        assert_eq!(triangle(5), expected);
    },
    "diamond: size 1" => {
        assert_eq!(diamond(1), "*");
    },
    "diamond: size 3" => {
        let expected = "  *\n ***\n*****\n ***\n  *";
        assert_eq!(diamond(3), expected);
    },
    "diamond: size 2" => {
        let expected = " *\n***\n *";
        assert_eq!(diamond(2), expected);
    },
    "number_pyramid: 1 row" => {
        assert_eq!(number_pyramid(1), "1");
    },
    "number_pyramid: 4 rows" => {
        let expected = "   1\n  222\n 33333\n4444444";
        assert_eq!(number_pyramid(4), expected);
    },
}
