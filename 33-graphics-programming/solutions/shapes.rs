/// # Shapes Kata -- Solution
///
/// Bresenham's line, rectangles, and midpoint circle algorithm.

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

    fn set_pixel_i(&mut self, x: i32, y: i32, color: (u8, u8, u8)) {
        if x >= 0 && y >= 0 && (x as usize) < self.width && (y as usize) < self.height {
            self.set_pixel(x as usize, y as usize, color);
        }
    }
}

fn draw_line(img: &mut Image, x0: i32, y0: i32, x1: i32, y1: i32, color: (u8, u8, u8)) {
    let dx = (x1 - x0).abs();
    let dy = -(y1 - y0).abs();
    let sx = if x0 < x1 { 1 } else { -1 };
    let sy = if y0 < y1 { 1 } else { -1 };
    let mut err = dx + dy;
    let mut x = x0;
    let mut y = y0;

    loop {
        img.set_pixel_i(x, y, color);
        if x == x1 && y == y1 {
            break;
        }
        let e2 = 2 * err;
        if e2 >= dy {
            err += dy;
            x += sx;
        }
        if e2 <= dx {
            err += dx;
            y += sy;
        }
    }
}

fn draw_rect(img: &mut Image, x: i32, y: i32, w: i32, h: i32, color: (u8, u8, u8)) {
    let x2 = x + w - 1;
    let y2 = y + h - 1;
    draw_line(img, x, y, x2, y, color);     // top
    draw_line(img, x, y2, x2, y2, color);   // bottom
    draw_line(img, x, y, x, y2, color);     // left
    draw_line(img, x2, y, x2, y2, color);   // right
}

fn draw_circle(img: &mut Image, cx: i32, cy: i32, r: i32, color: (u8, u8, u8)) {
    let mut x = r;
    let mut y = 0;
    let mut d = 1 - r;

    while x >= y {
        img.set_pixel_i(cx + x, cy + y, color);
        img.set_pixel_i(cx - x, cy + y, color);
        img.set_pixel_i(cx + x, cy - y, color);
        img.set_pixel_i(cx - x, cy - y, color);
        img.set_pixel_i(cx + y, cy + x, color);
        img.set_pixel_i(cx - y, cy + x, color);
        img.set_pixel_i(cx + y, cy - x, color);
        img.set_pixel_i(cx - y, cy - x, color);

        y += 1;
        if d < 0 {
            d += 2 * y + 1;
        } else {
            x -= 1;
            d += 2 * (y - x) + 1;
        }
    }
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
        for x in 1..=5 {
            assert_eq!(img.get_pixel(x, 1), (255, 255, 255));
        }
        for x in 1..=5 {
            assert_eq!(img.get_pixel(x, 4), (255, 255, 255));
        }
        assert_eq!(img.get_pixel(3, 2), (0, 0, 0));
    },

    "draw_rect left and right edges" => {
        let mut img = Image::new(10, 10, (0, 0, 0));
        draw_rect(&mut img, 2, 2, 4, 5, (255, 0, 0));
        for y in 2..=6 {
            assert_eq!(img.get_pixel(2, y), (255, 0, 0));
        }
        for y in 2..=6 {
            assert_eq!(img.get_pixel(5, y), (255, 0, 0));
        }
    },

    "draw_circle sets pixels" => {
        let mut img = Image::new(20, 20, (0, 0, 0));
        draw_circle(&mut img, 10, 10, 5, (255, 255, 255));
        assert_eq!(img.get_pixel(10, 5), (255, 255, 255));
        assert_eq!(img.get_pixel(10, 15), (255, 255, 255));
        assert_eq!(img.get_pixel(5, 10), (255, 255, 255));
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
