# Module 31: Macros and Build System

## Macros from First Principles

A **macro** is code that writes code. Instead of writing the same pattern over
and over, you describe the pattern once and the compiler fills it in.

Rust has two kinds of macros:
1. **Declarative macros** (`macro_rules!`) -- pattern matching on syntax
2. **Procedural macros** (`#[derive(...)]`, attribute macros, function-like) --
   Rust functions that manipulate token streams

We'll focus on declarative macros (they're the ones you'll write most often)
and working with derive macros (you won't write proc macros, but you'll use
them constantly).

## Declarative Macros: `macro_rules!`

A `macro_rules!` macro matches patterns in Rust syntax and expands them into
code at compile time.

```rust
macro_rules! say_hello {
    () => {
        println!("Hello!");
    };
}

say_hello!();  // expands to: println!("Hello!");
```

### Designators (Capture Types)

Macros capture pieces of syntax using **designators**:

```
$x:expr    -- any expression (1 + 2, foo(), "hello")
$x:ident   -- any identifier (foo, bar, MyStruct)
$x:ty      -- any type (i32, Vec<String>, &str)
$x:literal -- any literal (42, "hello", 3.14)
$x:tt      -- any single token tree (most flexible)
$x:block   -- a block ({ ... })
$x:stmt    -- a statement (let x = 1;)
$x:pat     -- a pattern (Some(x), (a, b))
```

### Repetitions

Process variable numbers of arguments with `$( ... ),*`:

```rust
macro_rules! my_vec {
    ( $( $x:expr ),* ) => {
        {
            let mut v = Vec::new();
            $( v.push($x); )*
            v
        }
    };
}

let v = my_vec![1, 2, 3];
// Expands to:
// {
//     let mut v = Vec::new();
//     v.push(1);
//     v.push(2);
//     v.push(3);
//     v
// }
```

Repetition operators:
- `$(...)*`  -- zero or more times
- `$(...)+`  -- one or more times
- `$(...)?`  -- zero or one time

### Multiple Arms

Like `match`, macros can have multiple pattern arms:

```rust
macro_rules! calculate {
    (add $a:expr, $b:expr) => { $a + $b };
    (mul $a:expr, $b:expr) => { $a * $b };
}

calculate!(add 1, 2);   // 3
calculate!(mul 3, 4);   // 12
```

## Procedural Macros (Overview)

Procedural macros are Rust functions that take a `TokenStream` as input and
produce a `TokenStream` as output. They're too complex to implement in a kata
(they require a separate crate), but you use them all the time:

```rust
#[derive(Debug, Clone, PartialEq)]   // derive macros
#[serde(rename_all = "camelCase")]    // attribute macros
html! { <div>"Hello"</div> }         // function-like macros
```

Jon Gjengset's *Crust of Rust* series has excellent deep dives on writing
procedural macros.

## Derive Macros

`#[derive(...)]` automatically implements traits for your types:

```rust
#[derive(Debug)]      // auto-generates Debug formatting
#[derive(Clone)]      // auto-generates Clone (deep copy)
#[derive(PartialEq)]  // auto-generates equality comparison
#[derive(Default)]    // auto-generates Default::default()
#[derive(Hash)]       // auto-generates hashing
```

These work by examining your struct's fields and generating the trait
implementation. You can still implement these traits manually if you need
custom behavior.

## Conditional Compilation: `cfg` and Features

Rust can include or exclude code based on compile-time conditions:

```rust
// Compile this function only in test mode
#[cfg(test)]
fn test_helper() -> i32 { 42 }

// Compile different code per OS
#[cfg(target_os = "linux")]
fn platform() -> &'static str { "linux" }

#[cfg(target_os = "macos")]
fn platform() -> &'static str { "macos" }

// Runtime check (always compiles, evaluates at runtime)
if cfg!(target_os = "linux") {
    println!("Running on Linux");
}
```

### Cargo Features

Features are optional functionality that users can enable:

```toml
# Cargo.toml
[features]
default = ["json"]
json = []
yaml = []
```

```rust
#[cfg(feature = "json")]
fn parse_json(s: &str) { /* ... */ }
```

## build.rs Scripts

A `build.rs` file at the crate root runs before compilation. Uses:
- Generate code from schemas
- Link to C libraries
- Set environment variables
- Run code generators

```rust
// build.rs
fn main() {
    println!("cargo:rustc-cfg=has_feature_x");
    println!("cargo:rerun-if-changed=schema.json");
}
```

## References

- Jon Gjengset: *Crust of Rust* macro episodes, *Rust for Rustaceans* Ch. 3
- The Little Book of Rust Macros: https://veykril.github.io/tlborm/
- Alex Crichton: Cargo internals and build system design

## Exercises

| Exercise | Binary | What you'll build |
|----------|--------|-------------------|
| `declarative_macros.rs` | `ex-declarative-macros` | my_vec!, hashmap!, assert_approx_eq! |
| `derive_basics.rs` | `ex-derive-basics` | Working with derive macros and trait impls |
| `cfg_features.rs` | `ex-cfg-features` | Conditional compilation patterns |

Run an exercise:
```bash
cargo run --bin ex-declarative-macros -p kata-31-macros-build-system
```

Run the solution:
```bash
cargo run --bin sol-declarative-macros -p kata-31-macros-build-system
```
