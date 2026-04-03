# Module 34: Image Manipulation and Effects

## Image Processing from First Principles

Image processing transforms images pixel-by-pixel. Many powerful effects --
blur, sharpen, edge detection -- are all variations of one fundamental operation:
**convolution with a kernel**.

## Grayscale Images

We'll work with grayscale images where each pixel is a single floating-point
value between 0.0 (black) and 1.0 (white). This simplifies the math while
teaching the same concepts that apply to full-color images.

```
A 4x4 grayscale image:

  0.0  0.2  0.4  0.6
  0.1  0.3  0.5  0.7
  0.2  0.4  0.6  0.8
  0.3  0.5  0.7  1.0

  0.0 = black, 1.0 = white, values in between = shades of gray
```

## Convolution: The Universal Image Operation

Convolution slides a small grid of numbers (the **kernel**) over every pixel in
the image. At each position, it multiplies the kernel values by the
corresponding pixel values and sums the results. This sum becomes the new pixel
value.

```
3x3 Kernel sliding over an image:

Image:                  Kernel (box blur):
+---+---+---+---+       +-----+-----+-----+
| a | b | c | d |       | 1/9 | 1/9 | 1/9 |
+---+---+---+---+       +-----+-----+-----+
| e | f | g | h |       | 1/9 | 1/9 | 1/9 |
+---+---+---+---+       +-----+-----+-----+
| i | j | k | l |       | 1/9 | 1/9 | 1/9 |
+---+---+---+---+       +-----+-----+-----+
| m | n | o | p |
+---+---+---+---+

To compute the new value of pixel 'f':
  new_f = a*(1/9) + b*(1/9) + c*(1/9)
        + e*(1/9) + f*(1/9) + g*(1/9)
        + i*(1/9) + j*(1/9) + k*(1/9)

  = average of f and its 8 neighbors = blur!
```

The kernel slides one pixel at a time. For pixels on the edges, we either
skip them (shrink the image) or treat out-of-bounds pixels as 0.0.

## Common Kernels

### Box Blur (Average)
Replaces each pixel with the average of its neighborhood:
```
1/9  1/9  1/9
1/9  1/9  1/9
1/9  1/9  1/9
```

### Sharpen
Emphasizes the center pixel relative to its neighbors:
```
 0  -1   0
-1   5  -1
 0  -1   0
```

### Sobel Edge Detection
Detects edges by computing the gradient (rate of change) in x and y:
```
Sobel X:          Sobel Y:
-1  0  1          -1  -2  -1
-2  0  2           0   0   0
-1  0  1           1   2   1

Edge magnitude = sqrt(Sx^2 + Sy^2)
```

The Sobel operator finds where pixel values change rapidly -- these are edges
in the image. Horizontal edges show up in Sobel Y, vertical edges in Sobel X.

## Point Operations

Not all image operations use kernels. **Point operations** transform each pixel
independently:

- **Invert**: `new_pixel = 1.0 - old_pixel` (negative image)
- **Threshold**: `new_pixel = if old_pixel >= t { 1.0 } else { 0.0 }` (binary)
- **Brightness**: `new_pixel = old_pixel + offset` (clamped to 0.0-1.0)
- **Contrast**: `new_pixel = (old_pixel - 0.5) * factor + 0.5`

## Exercises

| Exercise | Binary | What you'll build |
|----------|--------|-------------------|
| `image_ops.rs` | `ex-image-ops` | Convolution, blur, sharpen, edge detection, invert, threshold |

Run an exercise:
```bash
cargo run --bin ex-image-ops -p kata-34-image-manipulation-effects
```

Run the solution:
```bash
cargo run --bin sol-image-ops -p kata-34-image-manipulation-effects
```
