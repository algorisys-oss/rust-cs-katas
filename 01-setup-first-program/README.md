# Module 01: Setup & First Program

## Installing Rust

Rust has one official installer: **rustup**. It manages your Rust toolchain
(compiler, package manager, standard library) across versions and platforms.

```
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh
```

After installation, you have three tools:

| Tool       | What it does                                        |
|------------|-----------------------------------------------------|
| `rustup`   | Manages Rust versions and components (like nvm/pyenv)|
| `rustc`    | The Rust compiler — turns `.rs` files into binaries  |
| `cargo`    | Build system + package manager (like make + apt)     |

Verify your install:

```
rustc --version
cargo --version
```

You almost never call `rustc` directly. Instead, you use `cargo`, which calls
`rustc` for you with the right flags. Think of `cargo` as the front door to
everything Rust.


## Hello, World!

Create a file called `hello.rs`:

```rust
fn main() {
    println!("Hello, world!");
}
```

Compile and run it directly:

```
rustc hello.rs    # produces ./hello binary
./hello           # prints: Hello, world!
```

Or, more commonly, use Cargo:

```
cargo new hello-project   # creates a project directory
cd hello-project
cargo run                 # compiles AND runs
```


## What Happens When You Compile Rust?

When you type `cargo build`, your source code goes through a pipeline of
transformations. Each stage catches different kinds of errors and applies
different optimizations.

```
                        The Rust Compilation Pipeline
  +---------------------------------------------------------------------------+
  |                                                                           |
  |  Source Code (.rs)                                                        |
  |       |                                                                   |
  |       v                                                                   |
  |  +------------+    Catches: syntax errors (missing semicolons,            |
  |  |  1. Parse  |              mismatched braces, bad tokens)               |
  |  +------------+                                                           |
  |       |                                                                   |
  |       v                                                                   |
  |  Abstract Syntax Tree (AST)                                               |
  |       |                                                                   |
  |       v                                                                   |
  |  +------------+    Catches: type mismatches, unknown names,               |
  |  |  2. HIR    |              trait errors, lifetime annotations           |
  |  +------------+    (High-Level Intermediate Representation)               |
  |       |                                                                   |
  |       v                                                                   |
  |  +------------+    Catches: borrow violations, use-after-move,            |
  |  |  3. MIR    |              dangling references, dead code               |
  |  +------------+    (Mid-Level Intermediate Representation)                |
  |       |                                                                   |
  |       v                                                                   |
  |  +------------+    Applies: inlining, loop unrolling,                     |
  |  |  4. LLVM   |             constant folding, vectorization              |
  |  +------------+    (Machine-independent optimization)                     |
  |       |                                                                   |
  |       v                                                                   |
  |  +------------+    Produces: x86_64, ARM, RISC-V, WebAssembly            |
  |  |  5. Binary |              — whatever your target platform is           |
  |  +------------+                                                           |
  |                                                                           |
  +---------------------------------------------------------------------------+
```

### Stage 1: Parsing (Source -> AST)

The compiler reads your text file character by character and builds a tree
structure called an **Abstract Syntax Tree** (AST). This is like diagramming
a sentence in English class — it figures out the structure.

At this stage, the compiler only cares about **syntax**. It checks:
- Are all braces `{}` and parentheses `()` matched?
- Is every statement ended with a semicolon (where required)?
- Are keywords used correctly (`fn`, `let`, `if`, etc.)?

It does NOT check whether your types make sense or your logic is correct.

### Stage 2: HIR — High-Level Intermediate Representation

The AST is lowered into **HIR**, a simplified version of your code where
syntactic sugar is removed. This is where the compiler does:

- **Type checking**: Does `let x: u32 = "hello"` make sense? No — type error.
- **Name resolution**: Does the variable `count` actually exist in this scope?
- **Trait resolution**: Does this type implement the trait you are calling?

If you have ever seen an error like `expected u32, found &str`, it came from
this stage.

### Stage 3: MIR — Mid-Level Intermediate Representation

HIR is lowered into **MIR**, an even simpler representation that looks almost
like assembly but is still platform-independent. This is where Rust's
**borrow checker** runs.

The borrow checker enforces Rust's core safety rules:
- No two mutable references to the same data at the same time.
- No references to data that has been moved or freed.
- No dangling pointers — ever.

This stage is what makes Rust special. C has nothing equivalent — those bugs
only show up at runtime (if you are lucky) or cause silent corruption (if you
are not).

### Stage 4: LLVM IR

MIR is translated into **LLVM IR** (Intermediate Representation). LLVM is a
shared backend used by many languages (C, C++, Swift, Zig). It performs
machine-independent optimizations:

- **Inlining**: replacing function calls with the function body.
- **Constant folding**: computing `3 + 4` at compile time instead of runtime.
- **Dead code elimination**: removing code that can never execute.
- **Loop unrolling**: converting small loops into repeated straight-line code.

### Stage 5: Machine Code

LLVM generates actual machine code for your target platform — x86_64 on most
desktops, ARM on phones and Raspberry Pi, or even WebAssembly for browsers.

The result is a **statically linked binary** (by default). Unlike C, you do
not need to worry about shared library versions on the target machine.

### Comparison with C

```
  C Compilation:                    Rust Compilation:

  source.c                          source.rs
     |                                  |
     v                                  v
  Preprocessor (#include, #define)   Parsing (AST)
     |                                  |
     v                                  v
  Parsing (AST)                      HIR (type check, trait resolution)
     |                                  |
     v                                  v
  Type checking (basic)              MIR (borrow check!) <-- C has NOTHING here
     |                                  |
     v                                  v
  Assembly / LLVM IR                 LLVM IR (same backend!)
     |                                  |
     v                                  v
  Machine code                       Machine code
```

Both produce native machine code. The key difference is that Rust has **more
analysis stages** between parsing and code generation. The MIR stage catches
entire classes of bugs — use-after-free, data races, buffer overflows — that
C leaves for you to find at runtime with tools like Valgrind or AddressSanitizer.


## Anatomy of a Rust Program

```rust
fn main() {
    let name = "Rust";
    let year: u32 = 2015;
    println!("{} was released in {}", name, year);
}
```

Let us break down every piece:

### `fn main()`

Every Rust program starts by running the `main` function. `fn` declares a
function. The parentheses `()` hold parameters (none here). The curly braces
`{}` delimit the function body.

### `let` Bindings

`let` creates a variable binding. By default, bindings are **immutable** — you
cannot change them after creation.

```rust
let x = 5;
x = 10;  // ERROR: cannot assign twice to immutable variable
```

To make a binding mutable, add `mut`:

```rust
let mut x = 5;
x = 10;  // OK
```

This is the opposite of C, where everything is mutable by default and you add
`const` to prevent mutation. Rust's default is safer.

### Type Annotations

Rust can usually **infer** the type, but you can be explicit:

```rust
let age = 17;           // inferred as i32 (default integer type)
let age: u32 = 17;      // explicitly unsigned 32-bit integer
let name: &str = "Ada"; // explicitly a string slice
```

### Semicolons

Every **statement** ends with a semicolon. The last expression in a block can
omit the semicolon to become the block's **return value**:

```rust
fn add(a: i32, b: i32) -> i32 {
    a + b   // no semicolon — this value is returned
}
```

### Braces

Braces `{}` define blocks. Every function body, if-branch, loop body, etc.
is a block. Blocks can have a value (the last expression without a semicolon).


## The `println!` Macro

`println!` is a **macro**, not a regular function. You can tell because of the
`!` at the end. Here is why it must be a macro:

1. **Variadic arguments**: Rust functions must have a fixed number of
   parameters. `println!` can take any number of arguments. The macro expands
   to different code depending on how many arguments you pass.

2. **Compile-time format checking**: If you write `println!("{} {}", x)` with
   only one argument for two placeholders, the compiler catches it at compile
   time. A regular function could only detect this at runtime.

### Format Specifiers

```rust
let x = 42;
let name = "Ada";

println!("{}",    x);     // Display:  42
println!("{:?}",  name);  // Debug:    "Ada"
println!("{:#?}", vec);   // Pretty:   multi-line debug output
println!("{:b}",  x);     // Binary:   101010
println!("{:x}",  x);     // Hex:      2a
println!("{:o}",  x);     // Octal:    52
println!("{:08b}", x);    // Padded:   00101010  (8 digits, zero-filled)
```

| Specifier | Meaning              | Example (42)  |
|-----------|----------------------|---------------|
| `{}`      | Display (human)      | `42`          |
| `{:?}`    | Debug (programmer)   | `42`          |
| `{:#?}`   | Pretty debug         | multi-line    |
| `{:b}`    | Binary               | `101010`      |
| `{:x}`    | Hex (lowercase)      | `2a`          |
| `{:X}`    | Hex (uppercase)      | `2A`          |
| `{:o}`    | Octal                | `52`          |

### Named Parameters

```rust
println!("{name} is {age} years old", name = "Ada", age = 17);
```

You can also use variables directly if they share the name:

```rust
let name = "Ada";
let age = 17;
println!("{name} is {age} years old");
```


## Cargo Basics

Cargo is your build system, package manager, and task runner.

| Command          | What it does                                        |
|------------------|-----------------------------------------------------|
| `cargo new foo`  | Create a new project called `foo`                   |
| `cargo build`    | Compile the project (debug mode, `target/debug/`)   |
| `cargo run`      | Build + run the default binary                      |
| `cargo test`     | Build + run all `#[test]` functions                 |
| `cargo check`    | Type-check without producing a binary (fast!)       |
| `cargo clippy`   | Run the linter — catches common mistakes            |
| `cargo fmt`      | Auto-format your code                               |

### Debug vs Release

```
cargo build              # debug: fast compile, slow binary, includes checks
cargo build --release    # release: slow compile, fast binary, optimized
```

Debug builds include **overflow checks** (integer overflow panics instead of
wrapping silently) and **debug symbols** (so debuggers can show variable names).

### Cargo.toml

Every Rust project has a `Cargo.toml` at the root. Here is what each section
means:

```toml
[package]
name = "my-project"      # crate name (used in `cargo run -p`)
version = "0.1.0"        # semantic version
edition = "2021"         # Rust edition (language feature set)

[dependencies]
serde = "1.0"            # external library (downloaded from crates.io)
kata-harness = { path = "../kata-harness" }  # local dependency

[[bin]]
name = "my-binary"       # name for `cargo run --bin my-binary`
path = "src/my_file.rs"  # source file for this binary
```

- `[package]` — metadata about your crate.
- `[dependencies]` — libraries your code uses. Cargo downloads and compiles
  them automatically.
- `[[bin]]` — each entry defines a binary target. One project can produce
  multiple executables, each with its own `main()`.


## Exercises

1. **hello** — Practice `println!`-style formatting by writing functions that
   return formatted strings. You will use `format!` (which is like `println!`
   but returns a `String` instead of printing).

2. **about_me** — Build small functions that return strings and vectors,
   practicing `let` bindings, `format!`, `if/else`, and basic control flow.

Run exercises:
```
cargo run --bin ex-hello -p kata-01-setup-first-program
cargo run --bin ex-about-me -p kata-01-setup-first-program
```

Run tests:
```
cargo test -p kata-01-setup-first-program
```
