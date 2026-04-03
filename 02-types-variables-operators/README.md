# Module 02: Types, Variables, and Operators

## Why Types Matter

Every value in your program sits in memory as a pattern of bits.
A **type** tells the compiler two things:

1. **How many bytes** to reserve for this value.
2. **How to interpret** those bytes (integer? float? character?).

Without types, the bit pattern `01000001` could mean the number 65, the
character 'A', or part of a floating-point number. The type resolves the
ambiguity.

```
  Memory (one byte shown):
  +---------+
  |01000001 |   <-- What is this?
  +---------+
      |
      +-- as u8:   65
      +-- as char:  'A' (ASCII)
      +-- as i8:    65
```

Rust is **statically typed**: every variable's type is known at compile
time. This lets the compiler catch mistakes before your program ever runs.

---

## Variables and `let` Bindings

In Rust, you create variables with `let`:

```rust
let x = 42;        // x is immutable (cannot be changed)
let mut y = 10;    // y is mutable (can be changed)
y = 20;            // OK
// x = 99;         // ERROR: cannot assign twice to immutable variable
```

**Immutable by default.** This is the opposite of C, where every variable
is mutable unless you add `const`. Rust makes the safe choice the default:
if you do not need to change a value, do not allow it to be changed.

### Shadowing vs. Mutation

Shadowing is **re-declaring** a variable with a new `let`:

```rust
let x = 5;         // x is i32, value 5
let x = x + 1;     // NEW variable x, value 6 (old x is gone)
let x = "hello";   // NEW variable x, now a &str! Different type!
```

This is NOT the same as mutation. Mutation changes the value in place.
Shadowing creates a brand-new variable that happens to reuse the name.

```
  Shadowing:                          Mutation:
  let x = 5;                         let mut x = 5;
  +---------+                        +---------+
  | x  = 5  |  (slot A)             | x  = 5  |  (slot A)
  +---------+                        +---------+
  let x = x + 1;                     x = 6;
  +---------+---------+              +---------+
  | x  = 5  | x  = 6 |             | x  = 6  |  (same slot A!)
  +---------+---------+              +---------+
   (dead)    (active)
```

---

## Integer Types from First Principles

An integer is a whole number. The computer stores it as a fixed number
of bits. More bits = bigger range of values.

### Signed vs. Unsigned

| Signed  | Unsigned | Bits | Bytes |
|---------|----------|------|-------|
| i8      | u8       |  8   |  1    |
| i16     | u16      | 16   |  2    |
| i32     | u32      | 32   |  4    |
| i64     | u64      | 64   |  8    |
| i128    | u128     | 128  | 16    |
| isize   | usize    | ptr  | ptr   |

`isize` and `usize` match the pointer width of the platform (8 bytes
on 64-bit systems, 4 bytes on 32-bit systems).

**Unsigned** integers (`u8`, `u16`, ...) store only non-negative values.
An N-bit unsigned integer ranges from 0 to 2^N - 1.

```
  u8 range: 0 to 255
  Bit pattern for 200:
  +---+---+---+---+---+---+---+---+
  | 1 | 1 | 0 | 0 | 1 | 0 | 0 | 0 |
  +---+---+---+---+---+---+---+---+
   128  64  32  16   8   4   2   1    = 128+64+8 = 200
```

### Two's Complement (Signed Integers)

**Signed** integers (`i8`, `i16`, ...) use **two's complement** encoding,
the same scheme used in C and virtually every modern processor.

The key idea: the most significant bit has a **negative weight**.

```
  i8: bit weights
  +----+---+---+---+---+---+---+---+
  |-128| 64| 32| 16|  8|  4|  2|  1|
  +----+---+---+---+---+---+---+---+
    MSB                          LSB

  Example: -50 as i8
  +---+---+---+---+---+---+---+---+
  | 1 | 1 | 0 | 0 | 1 | 1 | 1 | 0 |
  +---+---+---+---+---+---+---+---+
  -128 +64  +0  +0  +8  +4  +2  +0  = -128 + 78 = -50

  i8 range: -128 to 127
  General: -(2^(N-1))  to  2^(N-1) - 1
```

Why two's complement? Because addition hardware works the same for signed
and unsigned -- the CPU does not need separate circuits.

### Overflow Behavior: Rust vs. C

This is a **critical difference** between Rust and C.

In **C**, signed integer overflow is **undefined behavior** (UB). The
compiler can do literally anything -- demons could fly out of your nose.

In **Rust**:
- **Debug mode** (`cargo run`): overflow causes a **panic** (crash with a
  helpful error message). This catches bugs early.
- **Release mode** (`cargo run --release`): overflow **wraps around** using
  two's complement, just like C unsigned arithmetic. This is defined
  behavior, not UB.

```
  u8 wrapping: 255 + 1
  11111111
+ 00000001
----------
 100000000  <-- 9 bits! The top bit is lost.
  00000000  =  0       Wraps back to zero.
```

### Explicit Overflow Control

Rust gives you four methods on every integer type to handle overflow
**explicitly** -- no surprises:

```rust
let a: u8 = 250;

a.wrapping_add(10)     // => 4       (wraps around)
a.saturating_add(10)   // => 255     (clamps at max)
a.checked_add(10)      // => None    (returns Option)
a.overflowing_add(10)  // => (4, true)  (value + did-it-overflow flag)
```

This is much better than C, where you have to write your own overflow
checks and hope you did not miss one.

---

## Floating-Point Types: f32 and f64

Floating-point numbers represent real numbers (with fractional parts).
Rust uses **IEEE 754**, the same standard as C, Java, Python, and
virtually every language on every modern CPU.

| Type | Bits | Precision        | Range (approx)      |
|------|------|------------------|----------------------|
| f32  | 32   | ~7 decimal digits  | +/-3.4 x 10^38    |
| f64  | 64   | ~15 decimal digits | +/-1.8 x 10^308   |

### IEEE 754 Bit Layout

```
  f32 (32 bits):
  +---+----------+-----------------------+
  | S | Exponent |       Mantissa        |
  +---+----------+-----------------------+
    1     8 bits        23 bits

  f64 (64 bits):
  +---+-------------+--------------------------------------------+
  | S |  Exponent   |                 Mantissa                   |
  +---+-------------+--------------------------------------------+
    1     11 bits                    52 bits

  S = sign bit (0 = positive, 1 = negative)
  Value = (-1)^S  x  1.mantissa  x  2^(exponent - bias)
```

### Why 0.1 + 0.2 != 0.3

The number 0.1 cannot be represented exactly in binary, just like 1/3
cannot be written exactly in decimal (0.33333...). When the computer
stores 0.1, it actually stores the closest representable value:

```
  0.1 in binary: 0.0001100110011001100110011... (repeating forever)

  Stored f64 value: 0.1000000000000000055511151231257827021181583404541015625

  So: 0.1 + 0.2 = 0.30000000000000004  (not exactly 0.3)
```

**Never compare floats with `==`.** Instead, check if they are "close
enough":

```rust
fn almost_equal(a: f64, b: f64, epsilon: f64) -> bool {
    (a - b).abs() < epsilon
}
```

### Special Float Values

```rust
f64::INFINITY       //  1.0 / 0.0
f64::NEG_INFINITY   // -1.0 / 0.0
f64::NAN            //  0.0 / 0.0  (Not a Number)
```

NaN is strange: `NaN != NaN` is TRUE. Use `x.is_nan()` to test for it.

---

## Boolean Type: `bool`

```rust
let flag: bool = true;   // 1 byte in memory (not 1 bit!)
let done = false;
```

A `bool` occupies 1 byte (8 bits) even though it only needs 1 bit.
Why? Because memory is byte-addressable -- you cannot take the address
of a single bit.

```
  bool in memory:
  +---------+
  |00000001 |  = true
  +---------+
  |00000000 |  = false
  +---------+
   (1 byte)
```

---

## Character Type: `char`

In C, `char` is 1 byte and represents an ASCII character (or a small
integer). In Rust, `char` is **4 bytes** and represents a **Unicode
scalar value**.

```
  C char:                    Rust char:
  +--------+                 +--------+--------+--------+--------+
  |01000001|  = 'A'          |00000000|00000000|00000000|01000001| = 'A'
  +--------+                 +--------+--------+--------+--------+
   1 byte                     4 bytes (can hold any Unicode character)
```

A Rust `char` can represent any character from any language, plus emoji:

```rust
let letter = 'A';       // ASCII
let kanji = '漢';       // Chinese character
let emoji = '🦀';       // Rust's crab!
```

The 4-byte size ensures every `char` is the same size in memory, which
makes indexing predictable. A `char` always holds a valid Unicode scalar
value (U+0000 to U+D7FF and U+E000 to U+10FFFF).

---

## Strings Preview: String vs &str

Rust has two main string types (covered in depth in Module 07):

- **`&str`** — a string slice, a reference to UTF-8 bytes somewhere.
  Think of it like a C `const char*` with a known length. Immutable.
- **`String`** — an owned, heap-allocated, growable string.
  Think of it like a C `char*` that you malloc'd and can realloc.

```rust
let s1: &str = "hello";          // string literal, lives in binary
let s2: String = String::from("hello");  // heap-allocated copy
```

```
  &str "hello":
  Stack                       Binary data segment
  +-------+------+            +---+---+---+---+---+
  | ptr   | len  |  -------> | h | e | l | l | o |
  +-------+------+            +---+---+---+---+---+
   (pointer, 5)

  String "hello":
  Stack                       Heap
  +-------+------+------+    +---+---+---+---+---+---+---+---+
  | ptr   | len  | cap  |    | h | e | l | l | o |   |   |   |
  +-------+------+------+    +---+---+---+---+---+---+---+---+
   (pointer, 5, 8)             len=5, capacity=8 (room to grow)
```

---

## Type Inference

Rust can often figure out types from context:

```rust
let x = 42;          // inferred as i32 (default integer type)
let y = 3.14;        // inferred as f64 (default float type)
let z = true;        // inferred as bool
let v = vec![1, 2];  // inferred as Vec<i32>
```

You can annotate explicitly when needed:

```rust
let x: i64 = 42;         // force i64 instead of i32
let y: f32 = 3.14;       // force f32 instead of f64
let z = 42_u8;            // suffix annotation
let w = 3.14_f32;         // suffix annotation
```

---

## No Implicit Conversions

In C, types convert silently and sometimes dangerously:

```c
int x = -1;
unsigned int y = x;   // y is now 4294967295. Surprise!
float f = 1000000000;
int i = f;             // silent truncation
```

Rust **never** converts types implicitly. You must be explicit:

```rust
let x: i32 = 42;
// let y: i64 = x;       // ERROR: mismatched types
let y: i64 = x as i64;   // OK: explicit cast with `as`
let z: i64 = i64::from(x); // OK: safe conversion via From trait
```

The `as` keyword can truncate or lose data (like C casts). The `From`
trait only works for lossless conversions. Prefer `From` when possible.

---

## Constants: `const` vs `let`

```rust
const MAX_SCORE: u32 = 100;   // compile-time constant, MUST have type
let threshold = 50;            // runtime immutable binding
```

| Feature          | `const`          | `let`              |
|------------------|------------------|--------------------|
| Evaluated        | Compile time     | Runtime            |
| Type annotation  | Required         | Optional (infer)   |
| Naming           | UPPER_SNAKE_CASE | snake_case         |
| Scope            | Any (often global)| Block-local       |
| Can shadow?      | No               | Yes                |

There is also `static` for global variables with a fixed memory address,
but prefer `const` unless you need a stable address.

---

## Tuples and Arrays

### Tuples: Fixed-Size, Mixed Types

```rust
let point: (i32, i32) = (10, 20);
let mixed = (42, 3.14, true);      // (i32, f64, bool)

// Access by index:
let x = point.0;   // 10
let y = point.1;   // 20

// Destructuring:
let (a, b) = point;  // a = 10, b = 20
```

```
  Tuple (i32, f64, bool) in memory:
  +------+----------+------+-------+
  | i32  |  padding |  f64 | bool  |
  +------+----------+------+-------+
   4 bytes  4 bytes  8 bytes 1 byte  (+ padding for alignment)
```

### Arrays: Fixed-Size, Same Type

```rust
let nums: [i32; 5] = [1, 2, 3, 4, 5];
let zeros = [0; 10];   // ten zeros: [0, 0, 0, 0, ...]

let first = nums[0];   // 1
let third = nums[2];   // 3
// nums[10];            // PANIC at runtime! Rust checks bounds.
```

```
  Array [i32; 5] in memory:
  +-----+-----+-----+-----+-----+
  |  1  |  2  |  3  |  4  |  5  |
  +-----+-----+-----+-----+-----+
   4B    4B    4B    4B    4B     = 20 bytes total, contiguous
```

Arrays in Rust are bounds-checked at runtime. In C, accessing past the
end of an array is undefined behavior. In Rust, it panics with a clear
error message. Safety first.

---

## Operators

### Arithmetic

| Operator | Meaning        | Example      |
|----------|----------------|--------------|
| `+`      | Addition       | `5 + 3 = 8`  |
| `-`      | Subtraction    | `5 - 3 = 2`  |
| `*`      | Multiplication | `5 * 3 = 15` |
| `/`      | Division       | `7 / 2 = 3`  |
| `%`      | Remainder      | `7 % 2 = 1`  |

Integer division truncates toward zero, just like C.

### Comparison

| Operator | Meaning                | Returns |
|----------|------------------------|---------|
| `==`     | Equal                  | bool    |
| `!=`     | Not equal              | bool    |
| `<`      | Less than              | bool    |
| `>`      | Greater than           | bool    |
| `<=`     | Less than or equal     | bool    |
| `>=`     | Greater than or equal  | bool    |

### Logical (Boolean)

| Operator | Meaning     |
|----------|-------------|
| `&&`     | Logical AND |
| `\|\|`   | Logical OR  |
| `!`      | Logical NOT |

Short-circuit evaluation: `&&` stops if the left side is false, `||`
stops if the left side is true. Same as C.

### Bitwise

| Operator | Meaning     | Example            |
|----------|-------------|--------------------|
| `&`      | AND         | `0b1100 & 0b1010 = 0b1000` |
| `\|`     | OR          | `0b1100 \| 0b1010 = 0b1110` |
| `^`      | XOR         | `0b1100 ^ 0b1010 = 0b0110` |
| `!`      | NOT         | `!0b1100_u8 = 0b11110011`   |
| `<<`     | Left shift  | `1 << 3 = 8`       |
| `>>`     | Right shift | `8 >> 2 = 2`       |

These work exactly like C for unsigned types. For signed types, right
shift is arithmetic (preserves sign bit) in Rust, which is
implementation-defined in C but typically arithmetic on most compilers.

---

## `sizeof` Equivalent: `std::mem::size_of`

In C, you use `sizeof(int)` to get a type's size. In Rust:

```rust
use std::mem;

mem::size_of::<i32>()    // 4
mem::size_of::<char>()   // 4  (Unicode scalar value)
mem::size_of::<bool>()   // 1
mem::size_of::<f64>()    // 8
mem::size_of::<usize>()  // 8 on 64-bit, 4 on 32-bit
```

You can also get the size of a value:

```rust
let x = 42_i32;
mem::size_of_val(&x)   // 4
```

---

## Memory Layout Summary

```
  Type sizes on a 64-bit system:

  Type    Bytes   Bit layout
  -----   -----   ----------
  bool      1     [0 or 1_______]
  i8/u8     1     [XXXXXXXX]
  i16/u16   2     [XXXXXXXX XXXXXXXX]
  i32/u32   4     [XXXXXXXX XXXXXXXX XXXXXXXX XXXXXXXX]
  f32       4     [S EEEEEEEE MMMMMMMMMMMMMMMMMMMMMMM]
  char      4     [XXXXXXXX XXXXXXXX XXXXXXXX XXXXXXXX]  (Unicode)
  i64/u64   8     [8 bytes...]
  f64       8     [S EEEEEEEEEEE MMMM...52 bits...MMMM]
  i128/u128 16    [16 bytes...]
  usize     8     [8 bytes...]  (pointer-sized)
```

---

## Exercises

1. **type_explorer** — discover type sizes, max values, and overflow methods
2. **float_mysteries** — explore floating-point quirks and safe comparison
3. **bit_operations** — implement classic bitwise operations from scratch
