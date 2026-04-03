/// # PPM Image Kata -- Solution
///
/// Image struct with PPM P3 format output.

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
        let idx = y * self.width + x;
        self.pixels[idx] = color;
    }

    fn get_pixel(&self, x: usize, y: usize) -> (u8, u8, u8) {
        self.pixels[y * self.width + x]
    }

    fn to_ppm(&self) -> String {
        let mut out = format!("P3\n{} {}\n255\n", self.width, self.height);
        for pixel in &self.pixels {
            out.push_str(&format!("{} {} {}\n", pixel.0, pixel.1, pixel.2));
        }
        out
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
