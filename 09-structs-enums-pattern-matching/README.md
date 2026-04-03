# Module 09: Structs, Enums, and Pattern Matching

This module covers Rust's core type-building tools. If ownership is Rust's most
distinctive *safety* feature, structs and enums are its most distinctive
*modeling* features. Together with pattern matching they let you describe your
data precisely and have the compiler enforce that every case is handled.

---

## 1. Structs -- Grouping Related Data

A struct is a custom data type that groups named fields together. Think of it
like a blueprint for a record.

### Named-field structs

```rust
struct Point {
    x: f64,
    y: f64,
}
```

Each value of type `Point` contains exactly two `f64` values. The compiler
lays them out in memory contiguously (with possible padding for alignment):

```
Stack frame for `let p = Point { x: 1.0, y: 2.0 };`

         p
        +--------+--------+
        |  x     |  y     |
        | 1.0    | 2.0    |
        +--------+--------+
        8 bytes   8 bytes   = 16 bytes total
```

### Tuple structs

When field names would be redundant, use a tuple struct:

```rust
struct Color(u8, u8, u8);        // accessed as color.0, color.1, color.2
struct Meters(f64);               // newtype pattern -- see below
```

### Unit structs

A struct with no fields. Used as a marker or for implementing traits:

```rust
struct Marker;
```

### The newtype pattern

Wrap a single type to create a distinct type with zero runtime overhead:

```rust
struct Meters(f64);
struct Seconds(f64);

// The compiler prevents you from adding Meters + Seconds by accident.
// Same memory layout as a bare f64, but type-safe.
```

This pattern is used everywhere in idiomatic Rust.

---

## 2. Methods and Associated Functions -- `impl` Blocks

You add behavior to a struct with an `impl` block:

```rust
impl Point {
    // Associated function (no self) -- acts like a constructor.
    // Called as Point::new(1.0, 2.0)
    fn new(x: f64, y: f64) -> Self {
        Self { x, y }
    }

    // Method: immutable borrow of self. Cannot modify the point.
    fn distance_to(&self, other: &Point) -> f64 {
        ((self.x - other.x).powi(2) + (self.y - other.y).powi(2)).sqrt()
    }

    // Method: mutable borrow of self. Can modify the point.
    fn translate(&mut self, dx: f64, dy: f64) {
        self.x += dx;
        self.y += dy;
    }
}
```

Key concepts:
- `&self`     -- immutable borrow. You can read but not change.
- `&mut self` -- mutable borrow. You can read and change.
- `self`      -- takes ownership. Rare, usually for builder patterns.
- `Self`      -- alias for the type being implemented (here, `Point`).

Associated functions that don't take `self` are called with `::` syntax,
like `Point::new(...)`. They're analogous to static methods or constructors
in other languages.

---

## 3. Derive Macros

Rust can auto-generate common trait implementations:

```rust
#[derive(Debug, Clone, PartialEq)]
struct Point {
    x: f64,
    y: f64,
}
```

What each derive does:

| Derive       | What it gives you                                      |
|--------------|--------------------------------------------------------|
| `Debug`      | `{:?}` formatting for println!. Essential for debugging. |
| `Clone`      | `.clone()` method -- explicit deep copy.               |
| `Copy`       | Implicit copy on assignment (only for small, stack-only types). |
| `PartialEq`  | `==` and `!=` comparison.                              |
| `Eq`         | Marker that equality is total (reflexive). Requires PartialEq. |
| `Hash`       | Can be used as a HashMap key. Requires Eq.             |
| `Default`    | `Type::default()` -- zero/empty values.                |

You should derive `Debug` on almost everything. It costs nothing at runtime
and makes debugging vastly easier.

---

## 4. Memory Layout and `repr(C)`

By default, Rust is free to reorder struct fields for optimal alignment.
If you need C-compatible layout (for FFI or memory-mapped I/O):

```rust
#[repr(C)]
struct CPoint {
    x: f64,
    y: f64,
}
```

`#[repr(C)]` guarantees fields are laid out in declaration order with C's
padding rules. Without it, Rust may reorder fields to minimize padding.

---

## 5. Enums as Algebraic Data Types

### The problem in C: untagged unions

In C, a `union` lets you store different types in the same memory location:

```c
// C code -- dangerous!
union Data {
    int i;
    float f;
    char *s;
};

union Data d;
d.i = 42;
printf("%f\n", d.f);  // BUG: reads int bits as float. No compiler error.
```

The union doesn't track which variant is active. Reading the wrong field is
undefined behavior. C programmers work around this with manual tagged unions:

```c
// C tagged union -- manual and error-prone
struct TaggedData {
    enum { INT, FLOAT, STRING } tag;
    union {
        int i;
        float f;
        char *s;
    } data;
};
// You must manually check tag before accessing data. Nothing enforces this.
```

### Rust enums: TAGGED unions, compiler-enforced

Rust enums are tagged unions where the compiler tracks which variant is active
and FORCES you to handle every case:

```rust
enum Shape {
    Circle(f64),                    // variant with one f64 (radius)
    Rectangle(f64, f64),            // variant with two f64s (width, height)
    Triangle(f64, f64, f64),        // variant with three f64s (sides)
}
```

Memory layout of a Rust enum (conceptual):

```
  Shape::Circle(5.0)              Shape::Rectangle(3.0, 4.0)

  +-----+--------+--------+      +-----+--------+--------+
  | tag | data_0 | data_1 |      | tag | data_0 | data_1 |
  |  0  |  5.0   | (pad)  |      |  1  |  3.0   |  4.0   |
  +-----+--------+--------+      +-----+--------+--------+
   ^                               ^
   discriminant (auto-managed)     discriminant = 1 means Rectangle
```

The tag (discriminant) is managed automatically by the compiler. You can never
read Circle data from a Rectangle -- the compiler prevents it through pattern
matching.

This is one of Rust's most powerful features. It completely replaces C's
clunky, error-prone tagged unions with something safe, ergonomic, and
zero-cost.

---

## 6. Option<T> -- Rust's Replacement for NULL

### The billion-dollar mistake

Tony Hoare, who invented NULL references in 1965, later called it his
"billion-dollar mistake." NULL pointers cause crashes, security vulnerabilities,
and subtle bugs in C, C++, Java, and many other languages:

```c
// C code -- compiles fine, crashes at runtime
char *name = get_user_name();  // might return NULL
printf("Hello, %s\n", name);  // SEGFAULT if name is NULL
```

The problem: nothing in the type system tells you a value might be absent.
Every pointer could secretly be NULL.

### Rust's solution: Option<T>

Rust has no NULL. Instead, it uses the `Option` enum:

```rust
enum Option<T> {
    Some(T),    // There IS a value of type T
    None,       // There is NO value
}
```

If a function might not return a value, its return type says so explicitly:

```rust
fn find_user(id: u64) -> Option<User> { ... }
```

You CANNOT use the inner value without handling the None case:

```rust
let user = find_user(42);
// user.name       // ERROR: Option<User> has no field `name`

// You must handle both cases:
match user {
    Some(u) => println!("Found: {}", u.name),
    None    => println!("User not found"),
}
```

Comparison -- NULL vs Option:

```
  C (NULL pointer)                 Rust (Option<T>)

  +----------+                     +------+---------+
  | ptr: 0x0 |  (NULL)            | None |         |   tag says "no value"
  +----------+                     +------+---------+
       |
       v                           +------+---------+
     SEGFAULT                      | Some | value   |   tag says "has value"
                                   +------+---------+

  Nothing stops you from           Compiler FORCES you to check
  dereferencing NULL.              before accessing the value.
```

### Useful Option methods

| Method                    | What it does                                        |
|---------------------------|-----------------------------------------------------|
| `.unwrap()`               | Get the value or panic. Use only in tests.          |
| `.expect("msg")`          | Get the value or panic with a message.              |
| `.is_some()` / `.is_none()` | Check without consuming.                         |
| `.unwrap_or(default)`     | Get the value or use a default.                     |
| `.map(f)`                 | Transform the inner value: Some(x) -> Some(f(x)).  |
| `.and_then(f)`            | Chain operations that return Option (flatmap).      |
| `.filter(predicate)`      | Keep Some only if predicate is true.                |

---

## 7. Result<T, E> -- Rust's Replacement for Error Codes

In C, functions return error codes (often -1 or 0) and you must remember to
check them. Rust makes error handling explicit with `Result`:

```rust
enum Result<T, E> {
    Ok(T),      // Success, with a value of type T
    Err(E),     // Failure, with an error of type E
}
```

### The `?` operator: early return on error

Instead of verbose match statements, use `?` to propagate errors:

```rust
fn read_config(path: &str) -> Result<Config, io::Error> {
    let contents = std::fs::read_to_string(path)?;  // returns Err early if this fails
    let config = parse_config(&contents)?;           // same here
    Ok(config)
}
```

The `?` operator:
1. If the Result is `Ok(v)`, unwraps and gives you `v`.
2. If the Result is `Err(e)`, immediately returns `Err(e)` from the function.

This eliminates deeply nested error checking while keeping things explicit.

---

## 8. Pattern Matching in Depth

`match` is Rust's most powerful control flow construct. It combines
switch/case, destructuring, and conditional logic.

### Exhaustiveness -- must cover ALL cases

```rust
match shape {
    Shape::Circle(r)           => std::f64::consts::PI * r * r,
    Shape::Rectangle(w, h)     => w * h,
    Shape::Triangle(a, b, c)   => { /* Heron's formula */ },
    // If you forget a variant, the compiler gives an error.
    // This is why Rust enums are so safe.
}
```

### Destructuring

Pull values out of structs, enums, and tuples:

```rust
let Point { x, y } = point;           // destructure struct
let (first, second) = (10, 20);       // destructure tuple

match result {
    Ok(value) => println!("Got {}", value),
    Err(e)    => println!("Error: {}", e),
}
```

### Match guards

Add conditions to match arms with `if`:

```rust
match temperature {
    t if t < 0.0   => "freezing",
    t if t < 15.0  => "cold",
    t if t < 30.0  => "comfortable",
    _               => "hot",
}
```

### @ bindings

Bind a name to the matched value while also testing a pattern:

```rust
match age {
    n @ 0..=12  => println!("{} is a child", n),
    n @ 13..=19 => println!("{} is a teenager", n),
    n           => println!("{} is an adult", n),
}
```

### `if let` and `while let`

When you only care about one pattern, use `if let` instead of a full match:

```rust
// Instead of:
match maybe_value {
    Some(v) => println!("{}", v),
    None => {},
}

// Write:
if let Some(v) = maybe_value {
    println!("{}", v);
}
```

`while let` is the loop version -- keeps looping as long as the pattern matches:

```rust
while let Some(item) = stack.pop() {
    process(item);
}
```

---

## Exercises

| Exercise            | Focus                                     | Tests |
|---------------------|-------------------------------------------|-------|
| `structs.rs`        | Struct definition, impl blocks, methods   | 12    |
| `enums_option.rs`   | Enum variants, Option<T>, safe functions  | 12    |
| `pattern_matching.rs` | match, destructuring, guards, expression trees | 10 |

Run an exercise:
```bash
cargo run --bin ex-structs -p kata-09-structs-enums-pattern-matching
```

Run a solution:
```bash
cargo run --bin sol-structs -p kata-09-structs-enums-pattern-matching
```

---

## References

- Steve Klabnik & Carol Nichols, *The Rust Programming Language*, Chapters 5-6
  (structs, enums, pattern matching)
- Jon Gjengset, *Crust of Rust* series -- episodes on enums and error handling
- Aleksey Kladov (matklad), blog posts on idiomatic struct/enum design patterns
