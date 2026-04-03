/// # Image Operations Kata
///
/// Implement image processing operations from first principles: convolution
/// with arbitrary kernels, blur, sharpen, edge detection, invert, threshold.
///
/// ## Types and functions to implement:
/// - `GrayImage { width, height, pixels: Vec<f64> }` -- grayscale 0.0 to 1.0
/// - `GrayImage::new(width, height) -> GrayImage`
/// - `GrayImage::get(x, y) -> f64`
/// - `GrayImage::set(x, y, val)`
/// - `apply_kernel(img, kernel, ksize) -> GrayImage` -- convolution
/// - `blur(img) -> GrayImage` -- 3x3 box blur
/// - `sharpen(img) -> GrayImage` -- sharpen kernel
/// - `edge_detect(img) -> GrayImage` -- Sobel edge detection
/// - `invert(img) -> GrayImage` -- 1.0 - pixel
/// - `threshold(img, t) -> GrayImage` -- binary threshold
///
/// ## Hints:
/// - Convolution: for each pixel, center the kernel and sum products
/// - Out-of-bounds pixels are treated as 0.0
/// - Clamp output values to [0.0, 1.0]
/// - Sobel: apply X and Y kernels, combine with sqrt(sx^2 + sy^2)
///
/// ## Tests: 10

use kata_harness::run_tests;

struct GrayImage {
    width: usize,
    height: usize,
    pixels: Vec<f64>,
}

impl GrayImage {
    /// Create a new grayscale image initialized to 0.0 (black).
    fn new(_width: usize, _height: usize) -> Self {
        // TODO: allocate width*height pixels, all 0.0
        todo!()
    }

    /// Get the pixel value at (x, y). Returns 0.0 if out of bounds.
    fn get(&self, _x: usize, _y: usize) -> f64 {
        // TODO: bounds check, then return pixels[y * width + x]
        todo!()
    }

    /// Set the pixel value at (x, y).
    fn set(&mut self, _x: usize, _y: usize, _val: f64) {
        // TODO: bounds check, then set pixels[y * width + x]
        todo!()
    }

    /// Helper: get pixel value with signed coordinates (returns 0.0 for out of bounds).
    fn get_i(&self, x: i32, y: i32) -> f64 {
        if x < 0 || y < 0 || x as usize >= self.width || y as usize >= self.height {
            0.0
        } else {
            self.get(x as usize, y as usize)
        }
    }
}

/// Apply a convolution kernel to the image. `kernel` is a flat array of size ksize*ksize.
/// The kernel is centered on each pixel. Out-of-bounds pixels are treated as 0.0.
/// Output values are clamped to [0.0, 1.0].
fn apply_kernel(_img: &GrayImage, _kernel: &[f64], _ksize: usize) -> GrayImage {
    // TODO: for each pixel (x, y):
    //   sum = 0
    //   for each kernel position (kx, ky):
    //     ix = x + kx - ksize/2
    //     iy = y + ky - ksize/2
    //     sum += img.get_i(ix, iy) * kernel[ky * ksize + kx]
    //   output.set(x, y, clamp(sum, 0.0, 1.0))
    todo!()
}

/// Box blur: average each pixel with its 8 neighbors using a 3x3 kernel.
fn blur(_img: &GrayImage) -> GrayImage {
    // TODO: apply 3x3 kernel where all values are 1.0/9.0
    todo!()
}

/// Sharpen: emphasize the center pixel relative to neighbors.
fn sharpen(_img: &GrayImage) -> GrayImage {
    // TODO: apply kernel [0, -1, 0, -1, 5, -1, 0, -1, 0]
    todo!()
}

/// Sobel edge detection: compute gradient magnitude from X and Y Sobel kernels.
fn edge_detect(_img: &GrayImage) -> GrayImage {
    // TODO: apply Sobel X kernel [-1,0,1, -2,0,2, -1,0,1]
    //       apply Sobel Y kernel [-1,-2,-1, 0,0,0, 1,2,1]
    //       magnitude = sqrt(sx^2 + sy^2), clamped to [0.0, 1.0]
    todo!()
}

/// Invert: new_pixel = 1.0 - old_pixel.
fn invert(_img: &GrayImage) -> GrayImage {
    // TODO: for each pixel, set 1.0 - original value
    todo!()
}

/// Binary threshold: pixels >= t become 1.0, pixels < t become 0.0.
fn threshold(_img: &GrayImage, _t: f64) -> GrayImage {
    // TODO: for each pixel, compare with threshold
    todo!()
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
        // Identity kernel: [0, 0, 0, 0, 1, 0, 0, 0, 0]
        let kernel = [0.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 0.0];
        let result = apply_kernel(&img, &kernel, 3);
        assert!((result.get(1, 1) - 0.8).abs() < f64::EPSILON);
    },

    "blur reduces contrast" => {
        let mut img = GrayImage::new(3, 3);
        img.set(1, 1, 1.0); // bright center, dark surround
        let blurred = blur(&img);
        let center = blurred.get(1, 1);
        // Center should be reduced (average of 1.0 and eight 0.0s = 1/9)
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
        img.set(1, 1, 0.6); // slightly brighter center
        let sharpened = sharpen(&img);
        // Sharpened center should be more than 0.6
        assert!(sharpened.get(1, 1) > 0.6, "sharpen should increase contrast");
    },

    "edge_detect finds edges" => {
        let mut img = GrayImage::new(5, 5);
        // Create a vertical edge: left half black, right half white
        for y in 0..5 {
            for x in 3..5 {
                img.set(x, y, 1.0);
            }
        }
        let edges = edge_detect(&img);
        // The edge column (x=2 or x=3) should have high values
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
        // Interior pixels should remain approximately 0.5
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
