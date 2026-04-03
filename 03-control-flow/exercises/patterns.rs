//! # Patterns
//!
//! Build text patterns using nested loops and string building.
//! Each function returns a multi-line String (lines separated by '\n').
//! No trailing newline.
//!
//! ## Functions to implement
//!
//! - `triangle(rows: usize) -> String` — right-aligned triangle of stars.
//!   Example (rows=4):
//!   ```text
//!      *
//!     **
//!    ***
//!   ****
//!   ```
//!
//! - `diamond(size: usize) -> String` — diamond shape. `size` is the half-height
//!   (number of rows in the top half including the widest row).
//!   Example (size=3):
//!   ```text
//!     *
//!    ***
//!   *****
//!    ***
//!     *
//!   ```
//!
//! - `number_pyramid(rows: usize) -> String` — centered pyramid of row numbers.
//!   Example (rows=4):
//!   ```text
//!      1
//!     222
//!    33333
//!   4444444
//!   ```
//!
//! ## Hints
//! - Use `" ".repeat(n)` and `"*".repeat(n)` to build strings
//! - Build each line, push to a Vec<String>, then join with "\n"
//! - For the diamond, the top half has 1, 3, 5, ... stars (2*i - 1)
//!
//! ## Tests: 8

use kata_harness::run_tests;

/// Right-aligned triangle of stars.
fn triangle(rows: usize) -> String {
    // TODO: For each row i (1..=rows), create a line with
    //       (rows - i) spaces followed by i stars.
    //       Join lines with "\n".
    todo!()
}

/// Diamond pattern. `size` is the half-height (rows in the top half including center).
fn diamond(size: usize) -> String {
    // TODO: Top half: for i in 1..=size, line has (size - i) spaces and (2*i - 1) stars.
    //       Bottom half: mirror of the top (excluding the center row).
    //       Join all lines with "\n".
    todo!()
}

/// Centered pyramid where row i contains the digit i repeated (2*i - 1) times.
fn number_pyramid(rows: usize) -> String {
    // TODO: For each row i (1..=rows), create a line with
    //       (rows - i) spaces followed by the digit i repeated (2*i - 1) times.
    //       Join lines with "\n".
    todo!()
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
