/// # Mandelbrot Kata
///
/// Render the Mandelbrot set by computing escape times for each pixel.
/// The Mandelbrot set is defined by iterating z = z^2 + c starting from z = 0.
///
/// ## Functions to implement:
/// - `mandelbrot_escape(cx, cy, max_iter) -> u32` -- iterations until |z| > 2
/// - `render_mandelbrot(width, height, max_iter) -> Vec<Vec<u32>>` -- pixel grid
///
/// ## Hints:
/// - Complex multiplication: (a+bi)(c+di) = (ac-bd) + (ad+bc)i
/// - z^2 + c where z = (zx, zy) and c = (cx, cy):
///   new_zx = zx*zx - zy*zy + cx
///   new_zy = 2*zx*zy + cy
/// - |z|^2 = zx^2 + zy^2 -- compare against 4.0 to avoid sqrt
/// - Default view: x in [-2.0, 1.0], y in [-1.5, 1.5]
///
/// ## Tests: 6

use kata_harness::run_tests;

/// Compute how many iterations it takes for the Mandelbrot sequence to escape
/// (|z| > 2) starting from c = (cx, cy). Returns max_iter if it doesn't escape.
fn mandelbrot_escape(_cx: f64, _cy: f64, _max_iter: u32) -> u32 {
    // TODO: start with z = (0, 0)
    // Iterate: z = z^2 + c
    // If |z|^2 > 4.0, return the iteration count
    // If max_iter reached without escape, return max_iter
    todo!()
}

/// Render the Mandelbrot set as a grid of escape times.
/// Maps pixel coordinates to the complex plane: x in [-2.0, 1.0], y in [-1.5, 1.5].
/// Returns a Vec of rows, each row is a Vec of escape times.
fn render_mandelbrot(_width: usize, _height: usize, _max_iter: u32) -> Vec<Vec<u32>> {
    // TODO: for each pixel (px, py):
    //   cx = -2.0 + (px as f64 / width as f64) * 3.0
    //   cy = -1.5 + (py as f64 / height as f64) * 3.0
    //   grid[py][px] = mandelbrot_escape(cx, cy, max_iter)
    todo!()
}

// --- Tests ---

run_tests! {
    "Mandelbrot",

    "origin is in the set" => {
        // c = (0, 0): z stays at 0 forever
        assert_eq!(mandelbrot_escape(0.0, 0.0, 100), 100);
    },

    "far away point escapes immediately" => {
        // c = (10, 0): escapes on first iteration
        let iters = mandelbrot_escape(10.0, 0.0, 100);
        assert!(iters <= 2, "expected quick escape, got {}", iters);
    },

    "point on boundary escapes slowly" => {
        // c = (-0.75, 0.0) is near the boundary -- should take many iterations
        let iters = mandelbrot_escape(-0.75, 0.0, 1000);
        assert!(iters > 10, "boundary point should take many iterations, got {}", iters);
    },

    "point clearly in the set" => {
        // c = (-0.5, 0.0) is in the main cardioid
        assert_eq!(mandelbrot_escape(-0.5, 0.0, 100), 100);
    },

    "render_mandelbrot correct dimensions" => {
        let grid = render_mandelbrot(80, 60, 50);
        assert_eq!(grid.len(), 60);
        assert_eq!(grid[0].len(), 80);
    },

    "render_mandelbrot center is in set" => {
        // The center of the default view maps to about (-0.5, 0.0)
        let grid = render_mandelbrot(100, 100, 50);
        // px=50 maps to cx = -2.0 + (50/100)*3.0 = -0.5, py=50 maps to cy = 0.0
        let center_val = grid[50][50];
        assert_eq!(center_val, 50, "center region should be in the set");
    },
}
