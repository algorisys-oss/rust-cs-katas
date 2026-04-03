/// # Shapes Kata
///
/// Draw geometric shapes onto an Image using classic algorithms:
/// Bresenham's line algorithm, rectangles, and the midpoint circle algorithm.
///
/// ## Functions to implement:
/// - `draw_line(img, x0, y0, x1, y1, color)` -- Bresenham's line algorithm
/// - `draw_rect(img, x, y, w, h, color)` -- rectangle outline
/// - `draw_circle(img, cx, cy, r, color)` -- midpoint circle algorithm
///
/// ## Hints:
/// - Bresenham's: use integer arithmetic, handle all octants (steep vs shallow)
/// - Rectangle: draw four lines (top, bottom, left, right)
/// - Circle: compute one octant, plot all 8 symmetric points
/// - Bounds-check before setting pixels (skip out-of-bounds)
///
/// ## Tests: 10

use kata_harness::run_tests;

struct Image {
    width: usize,
    height: usize,
    pixels: Vec<(u8, u8, u8)>,
}

impl Image {
    fn new(width: usize, height: usize, bg_color: (u8, u8, u8)) -> Self {
        Image {
            width,
            height,
            pixels: vec![bg_color; width * height],
        }
    }

    fn set_pixel(&mut self, x: usize, y: usize, color: (u8, u8, u8)) {
        if x < self.width && y < self.height {
            self.pixels[y * self.width + x] = color;
        }
    }

    fn get_pixel(&self, x: usize, y: usize) -> (u8, u8, u8) {
        self.pixels[y * self.width + x]
    }

    /// Helper: set pixel with signed coordinates (ignores out-of-bounds).
    fn set_pixel_i(&mut self, x: i32, y: i32, color: (u8, u8, u8)) {
        if x >= 0 && y >= 0 && (x as usize) < self.width && (y as usize) < self.height {
            self.set_pixel(x as usize, y as usize, color);
        }
    }
}

/// Draw a line from (x0, y0) to (x1, y1) using Bresenham's algorithm.
fn draw_line(_img: &mut Image, _x0: i32, _y0: i32, _x1: i32, _y1: i32, _color: (u8, u8, u8)) {
    // TODO: implement Bresenham's line algorithm
    // Handle both steep (dy > dx) and shallow slopes
    // Handle all directions (left-to-right, right-to-left, up, down)
    todo!()
}

/// Draw a rectangle outline with top-left corner at (x, y), width w, height h.
fn draw_rect(_img: &mut Image, _x: i32, _y: i32, _w: i32, _h: i32, _color: (u8, u8, u8)) {
    // TODO: draw four lines forming the rectangle border
    // Top: (x, y) to (x+w-1, y)
    // Bottom: (x, y+h-1) to (x+w-1, y+h-1)
    // Left: (x, y) to (x, y+h-1)
    // Right: (x+w-1, y) to (x+w-1, y+h-1)
    todo!()
}

/// Draw a circle centered at (cx, cy) with radius r using the midpoint algorithm.
fn draw_circle(_img: &mut Image, _cx: i32, _cy: i32, _r: i32, _color: (u8, u8, u8)) {
    // TODO: midpoint circle algorithm
    // Start with x=r, y=0, decision parameter d=1-r
    // Plot all 8 symmetric points at each step
    // If d < 0: d += 2*y + 3 (move east)
    // If d >= 0: d += 2*(y-x) + 5, x -= 1 (move southeast)
    // Increment y each step, stop when x < y
    todo!()
}

// --- Tests ---

run_tests! {
    "Shapes",

    "draw_line horizontal" => {
        let mut img = Image::new(10, 10, (0, 0, 0));
        draw_line(&mut img, 2, 3, 7, 3, (255, 255, 255));
        for x in 2..=7 {
            assert_eq!(img.get_pixel(x, 3), (255, 255, 255));
        }
    },

    "draw_line vertical" => {
        let mut img = Image::new(10, 10, (0, 0, 0));
        draw_line(&mut img, 4, 1, 4, 6, (255, 0, 0));
        for y in 1..=6 {
            assert_eq!(img.get_pixel(4, y), (255, 0, 0));
        }
    },

    "draw_line diagonal" => {
        let mut img = Image::new(10, 10, (0, 0, 0));
        draw_line(&mut img, 0, 0, 5, 5, (0, 255, 0));
        // Diagonal line should set pixels along the diagonal
        for i in 0..=5 {
            assert_eq!(img.get_pixel(i, i), (0, 255, 0));
        }
    },

    "draw_line reverse direction" => {
        let mut img = Image::new(10, 10, (0, 0, 0));
        draw_line(&mut img, 7, 3, 2, 3, (255, 255, 255));
        for x in 2..=7 {
            assert_eq!(img.get_pixel(x, 3), (255, 255, 255));
        }
    },

    "draw_line single point" => {
        let mut img = Image::new(10, 10, (0, 0, 0));
        draw_line(&mut img, 5, 5, 5, 5, (128, 128, 128));
        assert_eq!(img.get_pixel(5, 5), (128, 128, 128));
    },

    "draw_rect basic" => {
        let mut img = Image::new(10, 10, (0, 0, 0));
        draw_rect(&mut img, 1, 1, 5, 4, (255, 255, 255));
        // Top edge
        for x in 1..=5 {
            assert_eq!(img.get_pixel(x, 1), (255, 255, 255));
        }
        // Bottom edge
        for x in 1..=5 {
            assert_eq!(img.get_pixel(x, 4), (255, 255, 255));
        }
        // Interior should be black
        assert_eq!(img.get_pixel(3, 2), (0, 0, 0));
    },

    "draw_rect left and right edges" => {
        let mut img = Image::new(10, 10, (0, 0, 0));
        draw_rect(&mut img, 2, 2, 4, 5, (255, 0, 0));
        // Left edge
        for y in 2..=6 {
            assert_eq!(img.get_pixel(2, y), (255, 0, 0));
        }
        // Right edge
        for y in 2..=6 {
            assert_eq!(img.get_pixel(5, y), (255, 0, 0));
        }
    },

    "draw_circle sets pixels" => {
        let mut img = Image::new(20, 20, (0, 0, 0));
        draw_circle(&mut img, 10, 10, 5, (255, 255, 255));
        // Top of circle
        assert_eq!(img.get_pixel(10, 5), (255, 255, 255));
        // Bottom of circle
        assert_eq!(img.get_pixel(10, 15), (255, 255, 255));
        // Left of circle
        assert_eq!(img.get_pixel(5, 10), (255, 255, 255));
        // Right of circle
        assert_eq!(img.get_pixel(15, 10), (255, 255, 255));
    },

    "draw_circle center is empty" => {
        let mut img = Image::new(20, 20, (0, 0, 0));
        draw_circle(&mut img, 10, 10, 5, (255, 255, 255));
        assert_eq!(img.get_pixel(10, 10), (0, 0, 0));
    },

    "draw_circle radius zero" => {
        let mut img = Image::new(10, 10, (0, 0, 0));
        draw_circle(&mut img, 5, 5, 0, (255, 255, 255));
        assert_eq!(img.get_pixel(5, 5), (255, 255, 255));
    },
}
