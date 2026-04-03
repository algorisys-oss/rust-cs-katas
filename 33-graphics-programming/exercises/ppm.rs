/// # PPM Image Kata
///
/// Implement a simple image struct that stores RGB pixels and can output the
/// PPM (P3) image format -- the simplest human-readable image format.
///
/// ## Types and functions to implement:
/// - `Image { width, height, pixels: Vec<(u8, u8, u8)> }`
/// - `Image::new(width, height, bg_color) -> Image`
/// - `Image::set_pixel(&mut self, x, y, color)`
/// - `Image::get_pixel(&self, x, y) -> (u8, u8, u8)`
/// - `Image::to_ppm(&self) -> String` -- P3 format output
///
/// ## Hints:
/// - Pixel at (x, y) is stored at index: y * width + x
/// - PPM P3 format: "P3\n{width} {height}\n255\n" followed by R G B values
/// - Each pixel's R, G, B values are space-separated
///
/// ## Tests: 8

use kata_harness::run_tests;

struct Image {
    width: usize,
    height: usize,
    pixels: Vec<(u8, u8, u8)>,
}

impl Image {
    /// Create a new image filled with `bg_color`.
    fn new(_width: usize, _height: usize, _bg_color: (u8, u8, u8)) -> Self {
        // TODO: allocate pixel buffer of width*height, filled with bg_color
        todo!()
    }

    /// Set the color of pixel at (x, y).
    fn set_pixel(&mut self, _x: usize, _y: usize, _color: (u8, u8, u8)) {
        // TODO: compute index = y * width + x, set pixels[index]
        todo!()
    }

    /// Get the color of pixel at (x, y).
    fn get_pixel(&self, _x: usize, _y: usize) -> (u8, u8, u8) {
        // TODO: compute index = y * width + x, return pixels[index]
        todo!()
    }

    /// Convert the image to PPM P3 format string.
    fn to_ppm(&self) -> String {
        // TODO: build "P3\n{width} {height}\n255\n" header
        // Then for each pixel, append "R G B\n"
        todo!()
    }
}

// --- Tests ---

run_tests! {
    "PPM Image",

    "new creates correct size" => {
        let img = Image::new(3, 2, (0, 0, 0));
        assert_eq!(img.width, 3);
        assert_eq!(img.height, 2);
        assert_eq!(img.pixels.len(), 6);
    },

    "new fills with background color" => {
        let img = Image::new(2, 2, (255, 0, 0));
        for pixel in &img.pixels {
            assert_eq!(*pixel, (255, 0, 0));
        }
    },

    "set_pixel and get_pixel" => {
        let mut img = Image::new(3, 3, (0, 0, 0));
        img.set_pixel(1, 2, (255, 128, 64));
        assert_eq!(img.get_pixel(1, 2), (255, 128, 64));
    },

    "get_pixel returns background for unset pixels" => {
        let img = Image::new(3, 3, (10, 20, 30));
        assert_eq!(img.get_pixel(0, 0), (10, 20, 30));
        assert_eq!(img.get_pixel(2, 2), (10, 20, 30));
    },

    "set_pixel overwrites previous value" => {
        let mut img = Image::new(2, 2, (0, 0, 0));
        img.set_pixel(0, 0, (100, 100, 100));
        img.set_pixel(0, 0, (200, 200, 200));
        assert_eq!(img.get_pixel(0, 0), (200, 200, 200));
    },

    "to_ppm header" => {
        let img = Image::new(2, 1, (0, 0, 0));
        let ppm = img.to_ppm();
        assert!(ppm.starts_with("P3\n2 1\n255\n"));
    },

    "to_ppm pixel values" => {
        let mut img = Image::new(2, 1, (0, 0, 0));
        img.set_pixel(0, 0, (255, 0, 0));
        img.set_pixel(1, 0, (0, 255, 0));
        let ppm = img.to_ppm();
        assert!(ppm.contains("255 0 0"));
        assert!(ppm.contains("0 255 0"));
    },

    "to_ppm 1x1 image" => {
        let img = Image::new(1, 1, (128, 64, 32));
        let ppm = img.to_ppm();
        assert_eq!(ppm, "P3\n1 1\n255\n128 64 32\n");
    },
}
