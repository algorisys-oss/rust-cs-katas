/// # Mandelbrot Kata -- Solution
///
/// Mandelbrot set renderer using escape-time algorithm.

use kata_harness::run_tests;

fn mandelbrot_escape(cx: f64, cy: f64, max_iter: u32) -> u32 {
    let mut zx = 0.0;
    let mut zy = 0.0;
    for i in 0..max_iter {
        if zx * zx + zy * zy > 4.0 {
            return i;
        }
        let new_zx = zx * zx - zy * zy + cx;
        let new_zy = 2.0 * zx * zy + cy;
        zx = new_zx;
        zy = new_zy;
    }
    max_iter
}

fn render_mandelbrot(width: usize, height: usize, max_iter: u32) -> Vec<Vec<u32>> {
    let mut grid = vec![vec![0u32; width]; height];
    for py in 0..height {
        for px in 0..width {
            let cx = -2.0 + (px as f64 / width as f64) * 3.0;
            let cy = -1.5 + (py as f64 / height as f64) * 3.0;
            grid[py][px] = mandelbrot_escape(cx, cy, max_iter);
        }
    }
    grid
}

// --- Tests ---

run_tests! {
    "Mandelbrot",

    "origin is in the set" => {
        assert_eq!(mandelbrot_escape(0.0, 0.0, 100), 100);
    },

    "far away point escapes immediately" => {
        let iters = mandelbrot_escape(10.0, 0.0, 100);
        assert!(iters <= 2, "expected quick escape, got {}", iters);
    },

    "point on boundary escapes slowly" => {
        let iters = mandelbrot_escape(-0.75, 0.0, 1000);
        assert!(iters > 10, "boundary point should take many iterations, got {}", iters);
    },

    "point clearly in the set" => {
        assert_eq!(mandelbrot_escape(-0.5, 0.0, 100), 100);
    },

    "render_mandelbrot correct dimensions" => {
        let grid = render_mandelbrot(80, 60, 50);
        assert_eq!(grid.len(), 60);
        assert_eq!(grid[0].len(), 80);
    },

    "render_mandelbrot center is in set" => {
        let grid = render_mandelbrot(100, 100, 50);
        // px=50 maps to cx = -2.0 + (50/100)*3.0 = -0.5, py=50 maps to cy = 0.0
        let center_val = grid[50][50];
        assert_eq!(center_val, 50, "center region should be in the set");
    },
}
