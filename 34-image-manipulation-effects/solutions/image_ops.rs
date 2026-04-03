/// # Image Operations Kata -- Solution
///
/// Convolution, blur, sharpen, edge detection, invert, threshold.

use kata_harness::run_tests;

struct GrayImage {
    width: usize,
    height: usize,
    pixels: Vec<f64>,
}

impl GrayImage {
    fn new(width: usize, height: usize) -> Self {
        GrayImage {
            width,
            height,
            pixels: vec![0.0; width * height],
        }
    }

    fn get(&self, x: usize, y: usize) -> f64 {
        if x >= self.width || y >= self.height {
            return 0.0;
        }
        self.pixels[y * self.width + x]
    }

    fn set(&mut self, x: usize, y: usize, val: f64) {
        if x < self.width && y < self.height {
            self.pixels[y * self.width + x] = val;
        }
    }

    fn get_i(&self, x: i32, y: i32) -> f64 {
        if x < 0 || y < 0 || x as usize >= self.width || y as usize >= self.height {
            0.0
        } else {
            self.get(x as usize, y as usize)
        }
    }
}

fn apply_kernel(img: &GrayImage, kernel: &[f64], ksize: usize) -> GrayImage {
    let mut result = GrayImage::new(img.width, img.height);
    let half = ksize as i32 / 2;
    for y in 0..img.height {
        for x in 0..img.width {
            let mut sum = 0.0;
            for ky in 0..ksize {
                for kx in 0..ksize {
                    let ix = x as i32 + kx as i32 - half;
                    let iy = y as i32 + ky as i32 - half;
                    sum += img.get_i(ix, iy) * kernel[ky * ksize + kx];
                }
            }
            result.set(x, y, sum.clamp(0.0, 1.0));
        }
    }
    result
}

fn blur(img: &GrayImage) -> GrayImage {
    let k = 1.0 / 9.0;
    let kernel = [k, k, k, k, k, k, k, k, k];
    apply_kernel(img, &kernel, 3)
}

fn sharpen(img: &GrayImage) -> GrayImage {
    let kernel = [0.0, -1.0, 0.0, -1.0, 5.0, -1.0, 0.0, -1.0, 0.0];
    apply_kernel(img, &kernel, 3)
}

fn edge_detect(img: &GrayImage) -> GrayImage {
    let sobel_x = [-1.0, 0.0, 1.0, -2.0, 0.0, 2.0, -1.0, 0.0, 1.0];
    let sobel_y = [-1.0, -2.0, -1.0, 0.0, 0.0, 0.0, 1.0, 2.0, 1.0];

    // Apply without clamping, then combine
    let half = 1i32;
    let mut result = GrayImage::new(img.width, img.height);
    for y in 0..img.height {
        for x in 0..img.width {
            let mut sx = 0.0;
            let mut sy = 0.0;
            for ky in 0..3usize {
                for kx in 0..3usize {
                    let ix = x as i32 + kx as i32 - half;
                    let iy = y as i32 + ky as i32 - half;
                    let val = img.get_i(ix, iy);
                    sx += val * sobel_x[ky * 3 + kx];
                    sy += val * sobel_y[ky * 3 + kx];
                }
            }
            let magnitude = (sx * sx + sy * sy).sqrt().clamp(0.0, 1.0);
            result.set(x, y, magnitude);
        }
    }
    result
}

fn invert(img: &GrayImage) -> GrayImage {
    let mut result = GrayImage::new(img.width, img.height);
    for y in 0..img.height {
        for x in 0..img.width {
            result.set(x, y, 1.0 - img.get(x, y));
        }
    }
    result
}

fn threshold(img: &GrayImage, t: f64) -> GrayImage {
    let mut result = GrayImage::new(img.width, img.height);
    for y in 0..img.height {
        for x in 0..img.width {
            result.set(x, y, if img.get(x, y) >= t { 1.0 } else { 0.0 });
        }
    }
    result
}

// --- Tests ---

run_tests! {
    "Image Operations",

    "GrayImage new and get" => {
        let img = GrayImage::new(3, 3);
        assert_eq!(img.width, 3);
        assert_eq!(img.height, 3);
        assert!((img.get(0, 0) - 0.0).abs() < f64::EPSILON);
    },

    "GrayImage set and get" => {
        let mut img = GrayImage::new(3, 3);
        img.set(1, 1, 0.75);
        assert!((img.get(1, 1) - 0.75).abs() < f64::EPSILON);
    },

    "invert image" => {
        let mut img = GrayImage::new(2, 2);
        img.set(0, 0, 0.0);
        img.set(1, 0, 0.25);
        img.set(0, 1, 0.5);
        img.set(1, 1, 1.0);
        let inv = invert(&img);
        assert!((inv.get(0, 0) - 1.0).abs() < f64::EPSILON);
        assert!((inv.get(1, 0) - 0.75).abs() < f64::EPSILON);
        assert!((inv.get(0, 1) - 0.5).abs() < f64::EPSILON);
        assert!((inv.get(1, 1) - 0.0).abs() < f64::EPSILON);
    },

    "threshold image" => {
        let mut img = GrayImage::new(2, 2);
        img.set(0, 0, 0.3);
        img.set(1, 0, 0.5);
        img.set(0, 1, 0.7);
        img.set(1, 1, 0.9);
        let t = threshold(&img, 0.5);
        assert!((t.get(0, 0) - 0.0).abs() < f64::EPSILON);
        assert!((t.get(1, 0) - 1.0).abs() < f64::EPSILON);
        assert!((t.get(0, 1) - 1.0).abs() < f64::EPSILON);
        assert!((t.get(1, 1) - 1.0).abs() < f64::EPSILON);
    },

    "apply_kernel identity" => {
        let mut img = GrayImage::new(3, 3);
        img.set(1, 1, 0.8);
        let kernel = [0.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 0.0];
        let result = apply_kernel(&img, &kernel, 3);
        assert!((result.get(1, 1) - 0.8).abs() < f64::EPSILON);
    },

    "blur reduces contrast" => {
        let mut img = GrayImage::new(3, 3);
        img.set(1, 1, 1.0);
        let blurred = blur(&img);
        let center = blurred.get(1, 1);
        assert!(center < 0.2, "blur should reduce bright center, got {}", center);
        assert!(center > 0.0, "blur should not zero out center");
    },

    "sharpen increases contrast" => {
        let mut img = GrayImage::new(3, 3);
        for y in 0..3 {
            for x in 0..3 {
                img.set(x, y, 0.5);
            }
        }
        img.set(1, 1, 0.6);
        let sharpened = sharpen(&img);
        assert!(sharpened.get(1, 1) > 0.6, "sharpen should increase contrast");
    },

    "edge_detect finds edges" => {
        let mut img = GrayImage::new(5, 5);
        for y in 0..5 {
            for x in 3..5 {
                img.set(x, y, 1.0);
            }
        }
        let edges = edge_detect(&img);
        let edge_val = edges.get(2, 2);
        let flat_val = edges.get(0, 2);
        assert!(edge_val > flat_val, "edge pixel {} should be brighter than flat pixel {}", edge_val, flat_val);
    },

    "blur preserves uniform image" => {
        let mut img = GrayImage::new(5, 5);
        for y in 0..5 {
            for x in 0..5 {
                img.set(x, y, 0.5);
            }
        }
        let blurred = blur(&img);
        let val = blurred.get(2, 2);
        assert!((val - 0.5).abs() < 0.01, "uniform image blur should preserve value, got {}", val);
    },

    "invert is self-inverse" => {
        let mut img = GrayImage::new(2, 2);
        img.set(0, 0, 0.3);
        img.set(1, 0, 0.7);
        img.set(0, 1, 0.0);
        img.set(1, 1, 1.0);
        let double_inv = invert(&invert(&img));
        for y in 0..2 {
            for x in 0..2 {
                assert!((double_inv.get(x, y) - img.get(x, y)).abs() < f64::EPSILON);
            }
        }
    },
}
