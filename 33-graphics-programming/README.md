# Module 33: Graphics Programming

## Pixels and Coordinate Systems

A digital image is a rectangular grid of pixels. Each pixel has a color, usually
represented as three values: red, green, blue (RGB), each ranging from 0 to 255.

```
Pixel Coordinate System:

(0,0)-----> x (width)
  |
  |   +--+--+--+--+
  |   |  |  |  |  |  row 0
  v   +--+--+--+--+
  y   |  |  |  |  |  row 1
      +--+--+--+--+
(height) |  |  |  |  row 2
      +--+--+--+--+

  Origin is top-left corner.
  x increases to the right.
  y increases downward.
  Pixel (x, y) is at index: y * width + x
```

## The PPM Image Format

PPM (Portable Pixmap) is the simplest image format -- it's plain ASCII text that
any image viewer can display. No compression, no headers to parse.

```
P3                  <- magic number (P3 = ASCII RGB)
4 3                 <- width height
255                 <- maximum color value
255   0   0     0 255   0     0   0 255   255 255   0
255 255 255     0   0   0   128 128 128   255   0 255
  0 128 255   255 128   0     0 255 128   128   0 255
```

That's it. Each row of pixels is a sequence of R G B values. You can open
PPM files with most image viewers (GIMP, feh, ImageMagick's `display`).

## Bresenham's Line Algorithm

Drawing a line between two pixels seems simple, but the challenge is choosing
which pixels to light up when the line doesn't fall exactly on pixel boundaries.

Bresenham's algorithm uses only integer arithmetic (no floating point!) to decide
whether to step in x only, or in both x and y.

```
Drawing a line from (0,0) to (6,3):

  0 1 2 3 4 5 6
0 X . . . . . .
1 . . X . . . .     Slope = 3/6 = 0.5
2 . . . . X . .     For each x step, accumulate error.
3 . . . . . . X     When error >= 0.5, step y and reset.

Step-by-step (simplified):
  x=0, y=0: plot (0,0), error=0
  x=1, y=0: error += 0.5 = 0.5 >= 0.5, so y=1, error-=1 -> plot (1,1)
  x=2, y=1: error += 0.5 = 0.0 -> plot (2,1)
  x=3, y=1: error += 0.5 = 0.5 >= 0.5, so y=2, error-=1 -> plot (3,2)
  x=4, y=2: error += 0.5 = 0.0 -> plot (4,2)
  x=5, y=2: error += 0.5 = 0.5 >= 0.5, so y=3, error-=1 -> plot (5,3)
  x=6, y=3: error += 0.5 = 0.0 -> plot (6,3)
```

The real algorithm avoids floats by multiplying everything by `2 * dx`:

```
error_term starts at 0
for each x step:
    error_term += 2 * dy
    if error_term >= dx:
        y += 1
        error_term -= 2 * dx
```

## Midpoint Circle Algorithm

Drawing a circle also needs to choose which pixels best approximate the curve.
The midpoint algorithm exploits 8-fold symmetry: compute one octant, then
reflect to get all 8.

```
        *  *  *
      *          *
    *              *
    *              *
    *      +       *     + = center (cx, cy)
    *              *
    *              *
      *          *
        *  *  *

Given a point (x, y) relative to center,
the 8 symmetric points are:
  (cx+x, cy+y), (cx-x, cy+y),
  (cx+x, cy-y), (cx-x, cy-y),
  (cx+y, cy+x), (cx-y, cy+x),
  (cx+y, cy-x), (cx-y, cy-x)
```

## The Mandelbrot Set

The Mandelbrot set is the set of complex numbers `c` for which the sequence
`z(n+1) = z(n)^2 + c` (starting from z=0) does not diverge to infinity.

```
For each pixel (px, py), map to complex coordinate c = (cx, cy):
  z = 0
  repeat:
    z = z*z + c
    if |z| > 2: escaped after N iterations (color based on N)
  if never escaped: pixel is in the Mandelbrot set (color black)

     -2        -1         0         1
  1.0  . . . . . . * * * . . . . . .
       . . . . * * * * * * * . . . .
       . . . * * * * * * * * * . . .
  0.5  . . * * * * * * * * * * . . .
       . * * * * * * * * * * * * . .
  0.0  * * * * * * * * * * * * * . .
       . * * * * * * * * * * * * . .
 -0.5  . . * * * * * * * * * * . . .
       . . . * * * * * * * * * . . .
       . . . . * * * * * * * . . . .
 -1.0  . . . . . . * * * . . . . . .
```

The boundary of the Mandelbrot set is infinitely complex -- you can zoom in
forever and always find new detail. This is what makes it a fractal.

## Exercises

| Exercise | Binary | What you'll build |
|----------|--------|-------------------|
| `ppm.rs` | `ex-ppm` | Image struct and PPM output |
| `shapes.rs` | `ex-shapes` | Lines, rectangles, circles |
| `mandelbrot.rs` | `ex-mandelbrot` | Mandelbrot set renderer |

Run an exercise:
```bash
cargo run --bin ex-ppm -p kata-33-graphics-programming
```

Run the solution:
```bash
cargo run --bin sol-ppm -p kata-33-graphics-programming
```
