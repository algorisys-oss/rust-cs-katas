# Module 04: Functions and Program Structure

## What Is a Function?

A function is a named block of code that performs a specific task. You give it
inputs (parameters), it does work, and it gives you back an output (return value).

In C you wrote: `int add(int a, int b) { return a + b; }`
In Rust the same idea looks like this:

```rust
fn add(a: i32, b: i32) -> i32 {
    a + b
}
```

The general form:

```
fn function_name(param1: Type1, param2: Type2) -> ReturnType {
    body
}
```

- `fn` keyword declares a function
- Parameters are always explicitly typed (Rust never guesses)
- `-> ReturnType` declares what the function gives back
- If the function returns nothing, you omit `-> ...` entirely (it returns `()`)

---

## Expression-Based Returns

This is one of the biggest differences from C. In Rust, the last expression in
a block IS the return value -- no `return` keyword needed:

```rust
fn double(x: i32) -> i32 {
    x * 2          // <-- no semicolon = this is the return value
}
```

### The Semicolon Trap

A semicolon turns an expression into a statement. Statements return `()` (nothing).

```rust
fn double(x: i32) -> i32 {
    x * 2;         // <-- semicolon! This returns () -- COMPILER ERROR
}
```

Think of it this way:
- `{ x + 1 }` -- evaluates to x + 1 (an expression)
- `{ x + 1; }` -- evaluates to () (a statement that discards the result)

### When to Use `return`

The `return` keyword is only needed for EARLY returns -- exiting before the
end of the function:

```rust
fn absolute_value(x: i32) -> i32 {
    if x < 0 {
        return -x;   // early exit
    }
    x                 // normal expression return
}
```

---

## The Unit Type `()`

Rust has no `void` keyword. Instead, functions that return nothing return the
**unit type** `()` -- a type with exactly one value, also written `()`.

```rust
fn greet(name: &str) {      // no -> means -> ()
    println!("Hello, {}!", name);
}

// This is identical:
fn greet_explicit(name: &str) -> () {
    println!("Hello, {}!", name);
}
```

In C, `void` means "no value." In Rust, `()` IS a value -- it's just the only
value of its type. This is more consistent: every function returns something.

---

## Parameters: Always Typed, Always by Value

Every parameter must have an explicit type annotation. Rust passes everything
by value -- but "value" includes references:

```rust
fn square(x: i32) -> i32 {
    x * x                    // x is a copy (i32 implements Copy)
}

fn print_length(s: &str) {
    println!("{}", s.len()); // s is a reference passed by value
}
```

We will explore references, borrowing, and ownership in depth in later modules.
For now, know that `&` means "I'm borrowing, not taking ownership."

---

## Closures: Anonymous Functions

A **closure** is an anonymous function that can capture variables from its
surrounding scope:

```rust
let add_one = |x| x + 1;     // closure that takes x, returns x + 1
let result = add_one(5);      // result = 6

let offset = 10;
let add_offset = |x| x + offset;  // captures `offset` from outer scope
let result = add_offset(5);        // result = 15
```

Closures have types that implement one of three traits:
- `Fn` -- can be called multiple times, does not mutate captured variables
- `FnMut` -- can be called multiple times, MAY mutate captured variables
- `FnOnce` -- can be called once (may consume captured variables)

We will cover closures in detail in Module 10. For now, just know:
- `|params| body` is the syntax
- They can capture variables from the enclosing scope
- Function pointers `fn(i32) -> i32` are for functions that do NOT capture anything

---

## Modules and Program Structure

In C, you split code across files using `#include` and header files. Rust uses
a **module system** instead -- it is more structured and prevents many problems.

### The `mod` Keyword: Declaring Modules

A module is a namespace that groups related code:

```rust
mod math {
    pub fn add(a: i32, b: i32) -> i32 {
        a + b
    }

    fn secret_helper() -> i32 {   // private! not pub
        42
    }
}

fn main() {
    let sum = math::add(1, 2);    // use :: to access module items
    // math::secret_helper();     // ERROR: function is private
}
```

### Visibility: Private by Default

This is the OPPOSITE of C, where everything is public unless you use `static`.

```
  C:     Everything visible by default. Use `static` to hide.
  Rust:  Everything PRIVATE by default. Use `pub` to expose.
```

- `pub fn` -- public function
- `pub struct` -- public struct (but fields are still private!)
- `pub(crate)` -- visible within the crate only
- No modifier -- private to the current module

### The `use` Keyword: Bringing Items into Scope

```rust
mod math {
    pub fn add(a: i32, b: i32) -> i32 { a + b }
    pub fn multiply(a: i32, b: i32) -> i32 { a * b }
}

use math::add;          // bring `add` directly into scope

fn main() {
    let x = add(1, 2);            // no need for math::
    let y = math::multiply(3, 4); // still need prefix for multiply
}
```

### File-Based Modules

When your code grows, you move modules to separate files:

```
src/
  main.rs         <-- crate root
  math.rs         <-- mod math; in main.rs looks for this file
  utils/
    mod.rs        <-- mod utils; looks for utils/mod.rs
    helpers.rs    <-- declared inside utils/mod.rs
```

In `main.rs`:
```rust
mod math;    // tells Rust to look for math.rs (or math/mod.rs)
mod utils;   // tells Rust to look for utils/mod.rs

fn main() {
    let x = math::add(1, 2);
}
```

### Crate Structure: lib.rs vs main.rs

```
my_project/
  Cargo.toml
  src/
    main.rs    <-- binary crate root (produces an executable)
    lib.rs     <-- library crate root (produces a reusable library)
```

- `main.rs` is for programs you run
- `lib.rs` is for code other programs can use
- A project can have BOTH (the binary uses the library)

---

## Module Tree Diagram

```
crate (root)
 |
 +-- main()
 |
 +-- mod math
 |    |
 |    +-- pub fn add()
 |    +-- pub fn multiply()
 |    +-- fn secret_helper()     <-- private
 |
 +-- mod utils
      |
      +-- pub fn format_output()
      +-- mod helpers             <-- submodule
           |
           +-- pub fn trim()
```

### Visibility Boundaries

```
  +----------------------------------------------+
  | crate root (main.rs)                         |
  |                                              |
  |   Can see:  math::add, math::multiply,       |
  |             utils::format_output              |
  |   Cannot:   math::secret_helper,             |
  |             utils::helpers::trim (unless pub) |
  |                                              |
  |   +------------------+  +------------------+ |
  |   | mod math         |  | mod utils        | |
  |   |                  |  |                  | |
  |   | pub fn add       |  | pub fn format    | |
  |   | pub fn multiply  |  |                  | |
  |   | fn secret_helper |  | +-------------+  | |
  |   |   (private)      |  | | mod helpers |  | |
  |   +------------------+  | | pub fn trim |  | |
  |                         | +-------------+  | |
  |                         +------------------+ |
  +----------------------------------------------+
```

---

## Nested Modules and Path Keywords

### `super` -- Go Up One Level

```rust
mod outer {
    pub fn hello() -> &'static str { "hello" }

    mod inner {
        pub fn call_parent() -> &'static str {
            super::hello()   // go up to `outer`, call `hello`
        }
    }
}
```

### `crate` -- Start from the Crate Root

```rust
mod deeply {
    mod nested {
        pub fn greet() -> &'static str {
            crate::top_level_function()  // absolute path from crate root
        }
    }
}

fn top_level_function() -> &'static str {
    "hi from root"
}
```

---

## Constants, Statics, and Let Bindings

### `const` -- Compile-Time Constant

```rust
const MAX_SIZE: u32 = 1024;    // must have a type, must be computable at compile time
const PI: f64 = 3.14159265358979;
```

- Inlined at every use site (like C's `#define` but type-safe)
- No fixed memory address
- Must be a constant expression (no function calls, no heap allocation)
- UPPER_SNAKE_CASE by convention

### `static` -- Global Variable with Fixed Address

```rust
static COUNTER: u32 = 0;         // lives for entire program duration
static mut GLOBAL: u32 = 0;      // mutable static -- requires `unsafe` to access
```

- Has a fixed memory address (unlike `const`)
- Lives for the entire program (`'static` lifetime)
- Mutable statics require `unsafe` because multiple threads could race

### `let` -- Local Binding

```rust
let x = 42;           // immutable by default
let mut y = 0;        // mutable
let z: f64 = 3.14;    // explicit type
```

### Comparison Table

```
+----------+------------+----------+------------------+-------------------+
| Keyword  | Scope      | Mutable? | Memory           | Evaluated         |
+----------+------------+----------+------------------+-------------------+
| const    | Anywhere   | Never    | Inlined (no addr)| Compile time      |
| static   | Global     | unsafe   | Fixed address    | Once at startup   |
| let      | Local      | if mut   | Stack frame      | Runtime           |
+----------+------------+----------+------------------+-------------------+
```

---

## Scope and Shadowing

### Scoping (Same as C)

Variables live from their declaration to the end of their enclosing block `{}`:

```rust
fn example() {
    let x = 1;          // x starts here
    {
        let y = 2;      // y starts here
        println!("{} {}", x, y);
    }                    // y dies here
    // println!("{}", y); // ERROR: y is out of scope
}                        // x dies here
```

### Shadowing (DIFFERENT from C)

In Rust, you can re-declare a variable with the same name. This creates a
COMPLETELY NEW variable that hides the old one:

```rust
let x = 5;           // x is i32, value 5
let x = x + 1;       // NEW x is i32, value 6 (old x is gone)
let x = "hello";     // NEW x is &str! (can even change the type)
```

In C, you cannot redeclare a variable in the same scope. Rust's shadowing is
useful for transforming a value step by step without needing new names.

---

## The Stack: Function Calls at the Machine Level

When you call a function, the CPU pushes a **stack frame** onto the call stack.
This is the same mechanism as C:

```
fn main() {
    let a = 10;
    let result = add(a, 20);
}

fn add(x: i32, y: i32) -> i32 {
    let sum = x + y;
    sum
}
```

```
Stack growth direction: downward (toward lower addresses)

  High addresses
  +---------------------+
  | main's stack frame  |
  |   a = 10            |
  |   result = ?        |
  |   return address    |
  +---------------------+
  | add's stack frame   |  <-- pushed when add() is called
  |   x = 10            |
  |   y = 20            |
  |   sum = 30          |
  +---------------------+
  Low addresses

  When add() returns:
  - its frame is popped
  - result gets 30
  - execution continues in main
```

The key difference from C: Rust's compiler tracks **lifetimes** at compile time
to ensure no reference ever outlives the data it points to. The stack works the
same way at runtime -- Rust just verifies correctness before the program runs.

---

## Exercises

| Exercise       | What You Practice                                     |
|----------------|-------------------------------------------------------|
| temperature    | Basic functions, expression returns, match/if chains  |
| math_lib       | Recursion, iteration, algorithms as functions         |
| higher_order   | Function pointers, closures, building map/filter      |

Run an exercise:
```bash
cargo run --bin ex-temperature -p kata-04-functions-program-structure
```

Run the solution:
```bash
cargo run --bin sol-temperature -p kata-04-functions-program-structure
```
