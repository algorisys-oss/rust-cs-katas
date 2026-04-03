# Rust Systems Programming — Agenda (Spiral Builder Model)

A builder-loop curriculum: from "what is a computer" to building real systems — in Rust.

---

## Philosophy: Learn Like an Apprentice Builder, Not a Syllabus Follower

The under-17 builders who get unusually far in systems programming don't follow "learn syntax first, then theory, then someday build something real." They learn through **project-driven, tool-heavy, feedback-rich loops**: build a tiny thing, hit a wall, read source/docs, debug, ask a community, then repeat.

They start from **concrete artifacts instead of abstractions**. Rather than "I should first master all of CS," they start with goals like: boot a kernel, write an emulator, build a toy compiler, make a shell, reverse a binary. That is exactly how the best systems resources (OSDev, xv6, nand2tetris) are structured: build-first, artifact-centered.

**The builder loop:** Build -> Break -> Debug -> Read -> Fix -> Repeat

### The Real Learning Path

1. **Enough language to move** — just enough Rust to start building, not "all of Rust"
2. **Enough tooling to survive** — terminal, editor, git, cargo, clippy, debugger
3. **One real project** — allocator, VM, shell, TCP server, database, text editor
4. **Theory pulled in on demand** — CPU modes, memory layout, filesystems, compilers, concurrency
5. **Reading real code** — crates, standard library source, small teaching systems
6. **Public iteration** — GitHub, forums, debugging in the open

### What Makes Them Fast

1. **They don't "finish courses"** — they abandon anything not tied to a build
2. **They debug A LOT** — debugging is the primary learning tool, not a side activity
3. **They read real code early** — standard library internals, small crates, emulators
4. **They stay in tight feedback loops** — terminal, compiler errors, logs, visual output
5. **They build in public** — GitHub, Reddit, Discord — working code over credentials

### What They're NOT Doing

- Waiting to "finish all basics" before starting
- Relying only on video courses
- Optimizing for certificates
- Treating programming as memorizing syntax

### One Rule

> Build things that force you to see what the computer is actually doing.

### Why Rust for Systems Programming

Rust is a systems language that gives you the same control as C — raw memory access, zero-cost abstractions, no garbage collector — but with a compiler that catches entire classes of bugs before your program runs. The borrow checker is not an obstacle; it is a **mentor** that teaches you memory discipline that C programmers have to learn through painful crashes.

Every ownership error the Rust compiler rejects is a use-after-free, double-free, or data race that C would have silently compiled and let crash at 3 AM in production. The compiler is your first debugger.

The tradeoff: Rust's learning curve is steeper. You will fight the borrow checker. You will feel like the compiler is being unreasonable. Push through — once you internalize ownership, you will write correct systems code *faster* than in C, because the compiler is catching bugs instantly instead of after hours of debugging.

---

**Target**: 1-2 years. ~1 module per week, with build modules taking 2-3 weeks.

---

## Phase 1: Foundations (Modules 00-05)

*Just enough language to move — then we build something real.*

### 00 — How a Computer Works

This module is language-agnostic. Before writing a single line of Rust, understand the machine.

- What's inside a computer: CPU, RAM, storage, bus — what each does and how they talk
- The fetch-decode-execute cycle: CPU reads instruction, figures out what it means, does it, repeats
- Why binary? Electricity is either on or off — that's a bit
- Number systems from scratch:
  - Decimal (base 10): what "place value" really means (347 = 3x100 + 4x10 + 7x1)
  - Binary (base 2): same idea, different base (1011 = 1x8 + 0x4 + 1x2 + 1x1 = 11)
  - Hexadecimal (base 16): shorthand for binary (0xFF = 1111 1111 = 255)
  - Converting between them: the algorithm (repeated division)
- Bits, bytes, kilobytes: units of data (8 bits = 1 byte, why 8?)
- What is a program? Human-readable text -> machine instructions (high-level overview)
- What is an operating system? The program that manages all other programs
  - Processes: programs in motion
  - Files: named chunks of data on disk
  - Memory: the workspace programs use
- **Katas**: Convert between binary/hex/decimal by hand, build a base converter in pseudocode, count in binary on fingers (up to 1023!)

### 01 — Setup & First Program

- Installing Rust: rustup, the toolchain manager
  - `rustup` manages Rust versions, components, and targets
  - `stable`, `beta`, `nightly` channels — always start with stable
  - Cross-compilation targets: Rust can compile for ARM, WASM, and more from your laptop
- Cargo: Rust's build system and package manager (think make + package manager in one)
  - `cargo new project_name` — creates a new project with Cargo.toml and src/main.rs
  - `cargo build` — compile your project
  - `cargo run` — compile and run in one step
  - `cargo check` — type-check without producing a binary (faster during development)
  - Cargo.toml: your project manifest — name, version, dependencies, edition
  - The `[dependencies]` section: add a crate and cargo fetches it from crates.io
- Hello world: write, compile, run — the ritual
  - `fn main()` — every Rust program starts here
  - `println!("Hello, world!");` — the `!` means it's a macro, not a function (we'll explain why later)
  - Semicolons: required at the end of statements (not expressions — this will matter later)
  - Curly braces: delimit blocks
- What happens when you compile Rust? (each step explained):
  1. Parsing: Rust source code -> Abstract Syntax Tree (AST)
  2. Type checking & borrow checking: the compiler verifies your program is correct
  3. MIR (Mid-level IR): a simplified intermediate representation used for optimization and borrow checking
  4. LLVM IR: Rust hands off to LLVM (the same backend used by Clang/C++)
  5. Machine code: LLVM produces native code for your target architecture
  - Key insight: Rust compiles to native machine code, just like C. No runtime, no VM, no garbage collector.
  - The compilation is slower than C because the compiler does more work — it is checking ownership, lifetimes, and types more thoroughly. This is a deliberate tradeoff: more compile time, fewer runtime bugs.
- println! format strings:
  - `{}` — Display trait (human-readable), `{:?}` — Debug trait (programmer-readable)
  - `{:b}` binary, `{:x}` hex, `{:o}` octal, `{:#?}` pretty-printed Debug
  - Named parameters: `println!("{name} is {age}", name="Alice", age=17);`
- stdin/stdout/stderr: every program has 3 default streams
  - stdout: normal output, stderr: error output (they can be redirected independently)
  - `eprintln!` for stderr output
- Rust editions (2015, 2018, 2021, 2024):
  - Allow language evolution without breaking old code
  - Set in Cargo.toml — always use the latest edition for new projects
- **Katas**: Hello world, inspect compilation stages (`cargo build --verbose`), print your name/age with format specifiers, explore `{:b}`, `{:x}`, `{:#b}` formatting, read error messages from intentionally broken code (Rust's errors are famously helpful — start reading them now)

### 02 — Types, Variables & Operators

- Variables and mutability from first principles:
  - `let x = 5;` — immutable by default (you cannot change x after this)
  - `let mut x = 5;` — opt-in mutability with `mut`
  - Why immutable by default? Fewer bugs. If something doesn't change, the compiler can optimize better and you can reason about your code more easily.
  - Shadowing: `let x = 5; let x = x + 1;` — a new variable that happens to have the same name. This is NOT mutation — it's a new binding. The old x is gone.
  - Shadowing can change types: `let x = "5"; let x: i32 = x.parse().unwrap();` — perfectly legal
- How integers work from the ground up:
  - Unsigned: just binary numbers
    - `u8` (0 to 255), `u16` (0 to 65535), `u32` (0 to ~4 billion), `u64`, `u128`
    - `usize` — pointer-sized unsigned integer (used for array indices and memory sizes)
  - Signed: two's complement — how computers represent negative numbers (flip bits, add 1)
    - `i8` (-128 to 127), `i16`, `i32` (the default), `i64`, `i128`
    - `isize` — pointer-sized signed integer
  - Integer overflow in Rust — a critical difference from C:
    - In debug mode: overflow **panics** (crashes with a helpful message). This is intentional — it catches bugs.
    - In release mode: overflow wraps (like C's unsigned overflow). Use `wrapping_add`, `checked_add`, `saturating_add`, or `overflowing_add` for explicit control.
    - C's signed integer overflow is *undefined behavior* — anything can happen. Rust eliminates this entire class of bugs.
  - Integer literals: `1_000_000` (underscores for readability), `0xFF` (hex), `0b1010` (binary), `0o77` (octal), `255u8` (type suffix)
- How floating point works from the ground up:
  - The problem: how do you represent 3.14 in binary?
  - Scientific notation analogy: 3.14 = 314 x 10^(-2)
  - IEEE 754: sign bit + exponent + mantissa (fraction)
  - `f32` (32-bit, ~7 decimal digits precision) and `f64` (64-bit, ~15 digits, the default)
  - Why 0.1 + 0.2 != 0.3: some decimals can't be exactly represented in binary (like 1/3 can't be exact in decimal)
  - When to use floats vs. integers (money = integers in cents, not floats in dollars)
  - Rust does NOT allow implicit float-to-int or int-to-float conversion. You must use `as` or `.into()`.
- Boolean: `bool` — `true` or `false`, exactly 1 byte
  - No implicit conversion: `if 1 { ... }` is a compile error in Rust. Must be `if true { ... }`.
  - C treats 0 as false and anything else as true. Rust rejects this — booleans are booleans.
- Character type from first principles:
  - `char` in Rust is 4 bytes (32 bits) — a Unicode scalar value
  - This is radically different from C's `char` (1 byte, ASCII only)
  - `'A'`, `'世'`, `'🦀'` — all valid `char` values
  - A `char` is NOT a byte. A string is NOT an array of chars. This distinction matters enormously.
- The unit type `()`: Rust's "void" — a type with exactly one value. Functions that return nothing actually return `()`.
- Type annotations and inference:
  - `let x: i32 = 5;` — explicit annotation
  - `let x = 5;` — compiler infers `i32` (the default integer type)
  - `let x = 5.0;` — compiler infers `f64` (the default float type)
  - Rust's type inference is powerful — you rarely need to annotate. But you always *can*.
- No implicit type conversions — EVER:
  - `let x: i32 = 5; let y: i64 = x;` — compile error! Must be `let y: i64 = x as i64;` or `let y: i64 = x.into();`
  - `as` casts: can truncate silently. `.into()` conversions: only works when it's lossless.
  - `From`/`Into` traits: the safe conversion story (preview — traits come in Module 10)
- Constants and statics:
  - `const MAX_SIZE: usize = 1024;` — always inlined, must have a type annotation, evaluated at compile time
  - `static GREETING: &str = "hello";` — has a fixed address in memory, lives for the entire program
  - No `#define` — Rust doesn't have a C-style preprocessor
- Operators from first principles:
  - Arithmetic: `+`, `-`, `*`, `/`, `%` (modulo = remainder after division)
  - Comparison: `==`, `!=`, `<`, `>`, `<=`, `>=` (result is `bool`, not 0/1 like C)
  - Logical: `&&` (and), `||` (or), `!` (not) — short-circuit evaluation
  - Bitwise: `&` (AND), `|` (OR), `^` (XOR), `!` (NOT — same symbol as logical NOT, context determines which), `<<` (shift left), `>>` (shift right)
    - Why bitwise matters: flags, masks, fast multiply/divide by powers of 2, low-level hardware control
  - No `++` or `--` operators. Use `x += 1` instead. Rust is explicit.
- `std::mem::size_of::<T>()`: asks "how many bytes does this type use?" (Rust's equivalent of C's sizeof)
- Concept: **data representation** — everything in memory is just bits; the type tells you how to interpret them
- Concept: **zero-cost abstractions** — Rust's types add safety at compile time but vanish at runtime. A `u32` is still just 4 bytes of machine word.
- **Katas**: Bit manipulation exercises (set/clear/toggle/check a bit), overflow detection (try debug vs release mode), type size explorer (`size_of` for every type), build a binary printer (print any integer as 0s and 1s using `{:b}`), demonstrate shadowing vs mutation

### 03 — Control Flow

- if/else — and the key Rust difference: **if is an expression**:
  - `let x = if condition { 5 } else { 10 };` — if returns a value!
  - Both branches must return the same type (enforced at compile time)
  - No parentheses needed around the condition: `if x > 5 { ... }` not `if (x > 5) { ... }`
  - No truthy/falsy: the condition must be `bool`, period
- match — exhaustive pattern matching:
  - `match value { pattern => result, ... }` — like C's switch but vastly more powerful
  - **Exhaustive**: you must handle every possible case. The compiler forces completeness.
  - `_` is the wildcard pattern (catch-all, like `default` in C's switch)
  - No fall-through: each arm is independent (no need for `break`)
  - match is also an expression: `let label = match score { 90..=100 => "A", ... };`
  - Pattern matching basics (full treatment in Module 09):
    - Literal patterns: `1 => "one"`
    - Range patterns: `1..=5 => "small"`
    - Or patterns: `1 | 2 | 3 => "tiny"`
    - Variable binding: `n => println!("got {n}")`
    - Guards: `n if n > 0 => "positive"`
- Loops:
  - `loop` — infinite loop (Rust's most fundamental loop):
    - `loop { ... break; }` — runs forever until `break`
    - `break` can return a value: `let result = loop { if done { break 42; } };`
    - Labeled loops: `'outer: loop { ... break 'outer; }` — break out of nested loops
  - `while` — "keep going while this is true": `while condition { ... }`
  - `for` — iterate over anything that implements `Iterator`:
    - `for i in 0..10 { ... }` — range (0 to 9, exclusive end)
    - `for i in 0..=10 { ... }` — inclusive range (0 to 10)
    - `for item in collection.iter() { ... }` — iterate by reference
    - `for item in &collection { ... }` — same thing, syntactic sugar
    - No C-style `for (i = 0; i < n; i++)` — use ranges instead
  - `break` and `continue` work like C, but with labels for nested loops
- Concept: **boolean logic** from first principles:
  - Truth tables: enumerate all possibilities (2 inputs = 4 rows)
  - AND: both must be true
  - OR: at least one must be true
  - NOT: flip it
  - De Morgan's laws: `!(A && B) == (!A || !B)` — why this matters for writing conditions
  - Short-circuit evaluation: Rust stops evaluating as soon as it knows the answer
- Concept: **expressions vs statements**:
  - In Rust, almost everything is an expression (returns a value)
  - A block `{ ... }` is an expression — the last line (without semicolon) is its value
  - Adding a semicolon turns an expression into a statement (returns `()`)
  - `let x = { let y = 5; y + 1 };` — x is 6
  - This is fundamental to Rust — it will feel strange at first, then feel powerful
- Concept: **algorithmic thinking** — breaking a problem into clear, unambiguous steps
  - What is an algorithm? A recipe. Precise, finite, unambiguous.
  - Pseudocode: write the steps in English first, then translate to Rust
  - Tracing: walk through your code by hand, line by line, tracking variable values
- **Katas**: FizzBuzz, number guessing game (with `std::io::stdin`), multiplication table, pattern printing (triangles, diamonds), prime number checker, rewrite each kata using `match` instead of `if/else` to feel the difference

### 04 — Functions & Program Structure

- Why functions? Avoid repetition, organize code, make it testable
- Function syntax: `fn name(param: Type) -> ReturnType { body }`
  - All parameters must have type annotations (no inference for function signatures)
  - Return type after `->` (omit for `()`)
  - The last expression in a function body (without semicolon) is the return value
  - `return` keyword exists but is idiomatic only for early returns
  - `fn add(a: i32, b: i32) -> i32 { a + b }` — no return, no semicolon, this is the Rust way
- Expression-based returns — the crucial Rust idiom:
  - Functions, `if`, `match`, and blocks all return their last expression
  - `fn classify(n: i32) -> &'static str { if n > 0 { "positive" } else { "non-positive" } }`
  - The semicolon trap: `fn add(a: i32, b: i32) -> i32 { a + b; }` — compile error! The semicolon turns the expression into a statement returning `()`, not `i32`.
- Parameters: pass by value (like C — Rust copies the argument for Copy types)
  - But: non-Copy types are **moved**, not copied. The caller loses access! (Preview of ownership — Module 07)
  - Copy types: all primitives (`i32`, `f64`, `bool`, `char`), tuples of Copy types
  - Non-Copy types: `String`, `Vec<T>`, anything that owns heap data
- Tuples: `(i32, String, bool)` — group multiple values, can be returned from functions
  - Destructure: `let (x, y, z) = get_values();`
  - Access by index: `tuple.0`, `tuple.1`
- Modules, visibility, and crate structure:
  - `mod module_name { ... }` or `mod module_name;` (load from file)
  - Everything is private by default. `pub` makes it public.
  - `pub fn`, `pub struct`, `pub mod` — explicit visibility
  - `use module::item;` — bring items into scope (like a targeted import)
  - `use module::*;` — glob import (avoid this except in preludes and tests)
  - File = module: `src/foo.rs` or `src/foo/mod.rs` defines module `foo`
  - Crate: the compilation unit. `src/main.rs` = binary crate, `src/lib.rs` = library crate
  - Cargo workspace: multiple crates in one repository
- Closures preview (full treatment in Module 10):
  - `let add = |a, b| a + b;` — anonymous functions that capture their environment
  - Why preview here: you'll see closures in iterator chains like `vec.iter().filter(|x| x > &5)`
- Scope and shadowing:
  - Variables are scoped to their enclosing block `{ ... }`
  - When the block ends, the variable is dropped (Rust's deterministic destruction)
  - No global mutable state without `unsafe` or synchronization primitives — by design
- Concept: **abstraction** — hiding details behind a function interface
  - The caller doesn't need to know *how* it works, just *what* it does
  - This is the foundation of all software engineering
- Concept: **modules as namespaces** — Rust's module system replaces C's header files
  - No `#include` — no textual inclusion, no header guards, no include order issues
  - The compiler sees the entire crate structure, not individual translation units
- **Katas**: Calculator (functions for each operation), temperature converter, basic math library (in a separate module with `pub` API), function that returns multiple values via tuple, rewrite katas from Module 03 as functions, practice expression-based returns until the semicolon rule is second nature

### 05 — Tool Mastery

- Why tools matter: you'll spend more time debugging than writing — make it fast
- **cargo clippy** — Rust's linter:
  - Like having a Rust expert review your code in real time
  - Catches: unnecessary clones, idiomatic improvements, performance issues, common mistakes
  - `#[allow(clippy::lint_name)]` to silence specific warnings when you disagree
  - Make clippy part of your workflow — run it after every significant change
- **cargo fmt** — automatic code formatting:
  - One standard style for all Rust code, everywhere
  - No arguments about tabs vs spaces, brace placement — `rustfmt` decides
  - `rustfmt.toml` for project-specific tweaks (but resist the urge — defaults are good)
- **cargo test** — built-in testing:
  - `#[test]` attribute on any function makes it a test
  - `assert!`, `assert_eq!`, `assert_ne!` — the three assertion macros
  - `#[should_panic]` — test that code panics correctly
  - `#[cfg(test)] mod tests { ... }` — test modules compiled only during testing
  - Integration tests: `tests/` directory, each file is a separate test binary
  - Doc tests: code examples in `///` comments are automatically run as tests
- **cargo doc** — documentation generation:
  - `///` for doc comments on items, `//!` for module-level docs
  - Doc comments are Markdown — code blocks, links, headers all work
  - `cargo doc --open` — generates HTML docs and opens them in your browser
  - The standard library docs are generated by the same tool — learn to read them
- **cargo bench** — benchmarking:
  - Use `criterion` crate for stable benchmarks (built-in benches require nightly)
  - Measure before optimizing — always
- **rust-gdb / rust-lldb** — debuggers:
  - `rust-gdb` wraps GDB with Rust-aware pretty printers (Vec, String, HashMap display nicely)
  - `rust-lldb` wraps LLDB similarly (better on macOS)
  - Breakpoints: `break main`, `break src/main.rs:42`
  - Stepping: `next` (step over), `step` (step into), `continue`
  - Inspecting: `print variable`, `print *pointer`
  - Backtrace: `bt` — show the call stack
  - Compile with `cargo build` (debug profile) for debug symbols
- **cargo miri** — the Rust memory interpreter:
  - Runs your code in an interpreter that catches undefined behavior in unsafe code
  - Catches: out-of-bounds access, use-after-free, data races, uninitialized memory, invalid pointer arithmetic
  - Think of it as Rust's valgrind — but it understands Rust's ownership model
  - `cargo +nightly miri run` — requires nightly toolchain
  - Essential when writing `unsafe` code (Module 11 and beyond)
- **Compiler error messages** — Rust's secret weapon:
  - Rust errors include the exact location, what went wrong, and often a suggestion for how to fix it
  - `--explain E0382` — get a detailed explanation of any error code
  - Learn to read errors from top to bottom — the first error is usually the real one
  - The borrow checker's error messages are your tutor for ownership
- The debugging mindset:
  - Reproduce the bug reliably first
  - Isolate: what's the smallest input that triggers it?
  - Read the error message — Rust's errors are famously helpful
  - If the compiler says no, it's (almost always) right. Don't fight it — understand why.
  - `dbg!` macro: quick-and-dirty debugging (`dbg!(x)` prints file, line, expression, and value)
  - `#[derive(Debug)]` on your structs — make them printable for debugging
- **Katas**: Clippy detective (write code with 10 anti-patterns, fix all clippy warnings), debug a program with rust-gdb (find 5 logic bugs), write tests for all previous katas, document a module with doc comments and generate HTML docs, use `dbg!` to trace execution through a recursive function

---

## Phase 2: Ownership & Memory (Modules 06-11)

*This is where Rust diverges from every other language. These modules are THE differentiator. Take your time.*

### 06 — Build: CLI Tools

- The Unix philosophy: small, composable tools connected by pipes
- stdin/stdout/stderr as data streams
- Command-line arguments in Rust:
  - `std::env::args()` — returns an iterator over arguments
  - `args().collect::<Vec<String>>()` — collect into a Vec for indexing
  - The `clap` crate for serious CLI parsing (preview — use raw args for now)
- Exit codes: `std::process::exit(1)` or return `ExitCode` from main
- Error handling — the Rust way (critical introduction):
  - `Result<T, E>` — a value that is either `Ok(T)` (success) or `Err(E)` (error)
  - No exceptions, no null returns — errors are values you must handle
  - The `?` operator: `let contents = std::fs::read_to_string(path)?;`
    - If the result is `Ok`, unwrap and continue. If `Err`, return the error immediately.
    - This replaces hundreds of `if (result == NULL) { return -1; }` patterns from C
  - `fn main() -> Result<(), Box<dyn Error>>` — main can return errors
  - `.unwrap()` — crash if error (fine for katas, never in production)
  - `.expect("message")` — crash with a message (slightly better for debugging)
- File reading with `BufRead`:
  - `std::fs::read_to_string` — read entire file at once (simple but uses lots of memory)
  - `BufReader::new(file)` + `.lines()` — read line by line (efficient for large files)
  - The pattern: open file -> wrap in BufReader -> iterate lines -> process each
- Reading from stdin:
  - `std::io::stdin().lock().lines()` — read stdin line by line
  - This enables piping: `cat file | your_tool`
- How pipes work: `cat file | grep pattern | wc -l` — each tool's stdout becomes the next tool's stdin
- **Katas**: Build 4 real Unix tools from scratch:
  - `mini_wc`: count lines, words, and characters (like `wc`)
  - `mini_grep`: search for patterns in files (like `grep` with -n, -i, -c flags)
  - `mini_head`: print first N lines of a file (like `head`)
  - `mini_uniq`: remove adjacent duplicate lines (like `uniq` with -c, -d flags)
  - Each tool should read from a file argument or stdin (if no file given)
  - Each tool should use `Result` and `?` for error handling

### 07 — Ownership, Borrowing & References

**This is THE module. Take as long as you need. Everything in Rust builds on this.**

- The three rules of ownership:
  1. Each value in Rust has exactly one owner (a variable)
  2. There can only be one owner at a time
  3. When the owner goes out of scope, the value is dropped (memory freed)
- Move semantics from first principles:
  - `let s1 = String::from("hello"); let s2 = s1;` — s1 is MOVED to s2. s1 is now invalid.
  - Using s1 after this is a compile error. Not a runtime error. Not undefined behavior. A compile error.
  - Why: String owns heap-allocated data. If both s1 and s2 "owned" it, who frees it? Double-free bug! Rust prevents this by design.
  - Draw it: s1 has a pointer to heap data. After move, s2 has the pointer. s1 has nothing.
  - Copy types bypass this: `let x: i32 = 5; let y = x;` — both x and y are valid, because integers are cheap to copy (they live entirely on the stack)
  - The `Copy` trait: types that can be safely duplicated bit-for-bit. All primitives, references, tuples of Copy types.
  - The `Clone` trait: explicit deep copy. `let s2 = s1.clone();` — now both are valid, but you paid for a heap allocation.
- Borrowing and references:
  - `&T` — shared (immutable) reference: "I can look but not touch"
  - `&mut T` — exclusive (mutable) reference: "I can look AND touch, but nobody else can look"
  - The borrowing rules (enforced at compile time):
    1. You can have **either** one `&mut T` **or** any number of `&T` — never both at the same time
    2. References must always be valid (no dangling references)
  - Why these rules? They prevent data races at compile time:
    - Multiple readers: safe (nobody is changing anything)
    - One writer with no readers: safe (no conflict)
    - One writer with readers: UNSAFE (reader might see half-written data) — Rust forbids this
  - `fn print_length(s: &String)` — borrows s, doesn't own it, s is still valid in the caller
  - `fn push_char(s: &mut String)` — mutably borrows s, can modify it
- The borrow checker:
  - A compile-time analysis that enforces the borrowing rules
  - Non-Lexical Lifetimes (NLL): the compiler is smart — a borrow ends when it's last used, not at the end of the scope
  - When you fight the borrow checker, the question to ask is: "what potential bug is the compiler preventing?"
- Slices — references to a contiguous sequence:
  - `&[T]` — a slice of T: a pointer + a length
  - `&str` — a string slice: a pointer into UTF-8 data + a length
  - `let s = String::from("hello world"); let hello: &str = &s[0..5];`
  - Slices are views into data — they don't own anything
  - Array slices: `let arr = [1, 2, 3, 4, 5]; let mid: &[i32] = &arr[1..4];`
- String vs &str — the duality you must understand:
  - `String`: owned, heap-allocated, growable, mutable string. Like `Vec<u8>` with a UTF-8 guarantee.
  - `&str`: borrowed string slice. A view into a `String` or a string literal.
  - String literals `"hello"` are `&'static str` — compiled into the binary, live forever.
  - When to use which: `&str` for function parameters (accept the widest range of inputs), `String` when you need to own the data.
  - Conversion: `&str` -> `String` via `.to_string()` or `String::from()`. `String` -> `&str` via `&s` or `s.as_str()` (automatic via Deref coercion).
- Lifetimes introduction (just enough to stop being confused):
  - `'a` in `&'a str` means "this reference is valid for lifetime 'a"
  - Lifetime elision: the compiler infers lifetimes in most cases — you usually don't write them
  - When you do need them: functions that return references need to tell the compiler where the reference comes from
  - `fn longest<'a>(x: &'a str, y: &'a str) -> &'a str` — the returned reference lives as long as the shorter of x and y
  - Full treatment of advanced lifetimes comes later. For now: understand the concept, don't fear the syntax.
- Concept: **ownership is THE systems programming insight**:
  - C makes you track ownership manually — the programmer must remember who frees what
  - Rust makes the compiler track it — the rules are enforced automatically
  - Every Rust ownership error you see corresponds to a real bug that C would have let through
- Concept: **aliasing XOR mutability** — you can alias (multiple references) or mutate (one mutable reference), but never both. This is the foundation of Rust's memory safety and thread safety.
- **Katas**: Move semantics experiments (what compiles, what doesn't — build intuition), rewrite CLI tools from Module 06 using references instead of cloning, string manipulation (split, join, reverse) without unnecessary allocations, lifetime puzzles (write functions that return references, understand why some don't compile), implement a function that takes `&str` and returns a `String` and vice versa

### 08 — Heap, Box & Smart Pointers

- Stack vs. heap from first principles:
  - Stack: automatic, fast, limited size, LIFO — perfect for local variables with known sizes
  - Heap: manual (in C) / managed by ownership (in Rust), flexible, slower — for data with dynamic size or that outlives a function
  - Draw a picture: stack grows down, heap grows up, they share the address space
  - Key difference from C: in Rust, heap memory is freed automatically when the owner goes out of scope. No `free()`, no leaks (in safe code).
- `Box<T>` — the simplest smart pointer:
  - Allocates T on the heap, gives you an owning pointer
  - `let b = Box::new(5);` — 5 is on the heap, b owns it
  - When b goes out of scope, the heap memory is freed. Always. Automatically.
  - When to use: recursive types (a struct that contains itself), large data you don't want to copy on the stack, trait objects
  - Deref: `*b` gives you the value (like dereferencing in C, but safe)
- `Vec<T>` internals — understanding how vectors work:
  - A Vec is: a pointer to heap-allocated buffer + length + capacity
  - Push: if length < capacity, write and increment length. If length == capacity, allocate a new buffer (usually 2x), copy everything, free the old one.
  - This is amortized O(1) — same as C's dynamic arrays, but with automatic memory management
  - `vec.as_slice()` or `&vec[..]` gives you a `&[T]` — the slice/vector duality
  - Invalidation: pushing to a vec might reallocate, which invalidates all existing references. The borrow checker catches this!
- `Rc<T>` — reference-counted pointer:
  - Multiple owners sharing the same data
  - `Rc::clone(&rc)` increments the reference count (cheap — just an integer increment)
  - When the last Rc is dropped, the data is freed
  - Single-threaded only! (Arc for multi-threaded)
  - Creates a reference-counting cycle risk: A owns Rc to B, B owns Rc to A — neither can be freed. Use `Weak<T>` to break cycles.
- `Arc<T>` — atomically reference-counted pointer:
  - Like `Rc<T>` but thread-safe (uses atomic operations for the reference count)
  - Required for sharing data between threads — `Rc<T>` is not `Send`
  - Slightly slower than Rc due to atomic operations
- `RefCell<T>` — interior mutability:
  - Moves borrow checking from compile time to runtime
  - `borrow()` returns a `Ref<T>` (shared), `borrow_mut()` returns a `RefMut<T>` (exclusive)
  - Panics at runtime if you violate the borrowing rules (e.g., two mutable borrows)
  - Use sparingly — prefer compile-time borrow checking. But sometimes you need it (tree structures, observer patterns).
  - Common pattern: `Rc<RefCell<T>>` — shared ownership with interior mutability
- The `Drop` trait — Rust's destructor:
  - `impl Drop for MyType { fn drop(&mut self) { ... } }` — custom cleanup code
  - Called automatically when a value goes out of scope
  - RAII (Resource Acquisition Is Initialization): acquire resources in constructors, release in Drop
  - File handles, network connections, locks — all use Drop for automatic cleanup
  - You cannot call `.drop()` explicitly — use `std::mem::drop(value)` if you need to drop early
- RAII from first principles:
  - The pattern: tie a resource's lifetime to a variable's lifetime
  - When the variable goes out of scope, the resource is released — automatically, always, even during panics
  - `File::open()` returns a `File` that closes itself when dropped
  - `Mutex::lock()` returns a `MutexGuard` that unlocks when dropped
  - C requires manual cleanup (`fclose`, `free`, `pthread_mutex_unlock`). Rust uses the type system to guarantee it.
- Concept: **smart pointers** — types that act like pointers but with extra behavior (reference counting, interior mutability, automatic deallocation)
- Concept: **the ownership hierarchy**: owned types (`String`, `Vec<T>`, `Box<T>`) vs. borrowed types (`&str`, `&[T]`, `&T`). Learn to think about which you need.
- **Katas**: Build a linked list using `Box` (preview of Module 19's challenges), implement a simple reference-counted type from scratch (counter + pointer), Vec reimplementation (push, pop, grow — manage raw memory with Box), demonstrate RAII with a custom `Timer` struct that prints elapsed time when dropped

### 09 — Structs, Enums & Pattern Matching

- Structs from first principles:
  - Group related data into a single named type
  - `struct Point { x: f64, y: f64 }` — named fields
  - `struct Color(u8, u8, u8);` — tuple struct (fields accessed by index: `color.0`)
  - `struct Unit;` — unit struct (zero-size, useful as marker types)
  - Memory layout: fields are laid out like C structs (with padding for alignment) unless you use `#[repr(C)]` or `#[repr(packed)]`
  - All fields are private by default (even within the same crate). Use `pub` per field.
- impl blocks — methods and associated functions:
  - `impl Point { fn distance(&self, other: &Point) -> f64 { ... } }` — method
  - `&self` — borrows the struct, `&mut self` — mutably borrows, `self` — takes ownership (consumes)
  - `fn new(x: f64, y: f64) -> Self { Point { x, y } }` — associated function (constructor pattern)
  - Called as `Point::new(1.0, 2.0)` (associated) or `point.distance(&other)` (method)
  - You can have multiple impl blocks for the same type
- Enums — algebraic data types (Rust's superpower):
  - C enums are just named integers. Rust enums are **sum types**: each variant can hold different data.
  - `enum Shape { Circle(f64), Rectangle(f64, f64), Triangle(f64, f64, f64) }`
  - A Shape is a Circle with a radius, OR a Rectangle with width and height, OR a Triangle with three sides
  - The size of an enum = size of its largest variant + discriminant tag
  - This replaces C's tagged unions (struct with an enum tag + union) — but the compiler enforces correctness
- Option<T> — Rust's null replacement:
  - `enum Option<T> { Some(T), None }`
  - Replaces null pointers, sentinel values, and "return -1 on error"
  - You MUST handle the None case — the compiler forces you to. No more null pointer dereferences.
  - `.unwrap()` — crash if None. `.expect("msg")` — crash with message. `.unwrap_or(default)` — provide a fallback.
  - `if let Some(value) = option { ... }` — extract value only if present
  - `.map()`, `.and_then()`, `.filter()` — functional combinators (preview)
- Result<T, E> — error handling revisited:
  - `enum Result<T, E> { Ok(T), Err(E) }`
  - We introduced this in Module 06. Now understand it as an enum.
  - `?` operator: sugar for "if Err, return the error; if Ok, unwrap the value"
  - Custom error types: define your own enum of error cases
  - `From` trait for error conversion: `impl From<io::Error> for MyError { ... }` — enables `?` to convert error types automatically
- Pattern matching — the full story:
  - `match` is exhaustive — the compiler verifies you handle every case
  - Destructuring: `match shape { Shape::Circle(r) => ..., Shape::Rectangle(w, h) => ... }`
  - Nested patterns: `match Some(42) { Some(n) if n > 0 => "positive", Some(_) => "non-positive", None => "nothing" }`
  - `if let` — match a single pattern: `if let Some(x) = maybe_value { use(x); }`
  - `while let` — loop while a pattern matches: `while let Some(item) = stack.pop() { process(item); }`
  - `let` is a pattern: `let (x, y) = (1, 2);`, `let Point { x, y } = point;`
  - `@` bindings: `match x { n @ 1..=5 => println!("small: {n}"), _ => {} }`
- The newtype pattern:
  - `struct Meters(f64);` — a new type that wraps an existing type
  - Type safety: `Meters` and `Seconds` are different types even though both contain `f64`
  - Zero-cost: the newtype wrapper vanishes at compile time
  - Use it to prevent mixing up arguments: `fn speed(distance: Meters, time: Seconds) -> MetersPerSecond`
- derive macros — automatic trait implementations:
  - `#[derive(Debug)]` — enables `{:?}` printing
  - `#[derive(Clone)]` — enables `.clone()`
  - `#[derive(PartialEq, Eq)]` — enables `==` comparison
  - `#[derive(Hash)]` — enables use as HashMap keys
  - `#[derive(Default)]` — enables `Type::default()` zero-value construction
- Concept: **algebraic data types** — product types (structs: A AND B) and sum types (enums: A OR B)
  - This is the vocabulary of type-driven design
  - Make illegal states unrepresentable: if a Shape must be one of three kinds, use an enum — not a struct with a "kind" field
- Concept: **the Option/Result philosophy** — errors and absence are part of the type, not afterthoughts
- **Katas**: Student record system (CRUD with structs), shape area calculator (enum with match), expression evaluator (enum-based AST), 2D point/vector library, error handling refactor (replace all `.unwrap()` in previous katas with proper error handling)

### 10 — Traits, Generics & Closures

- Traits from first principles:
  - A trait defines shared behavior — "any type that can do X"
  - `trait Summary { fn summarize(&self) -> String; }` — defines the interface
  - `impl Summary for Article { fn summarize(&self) -> String { ... } }` — provides the implementation
  - Traits replace C's function pointers, but with type safety and zero-cost dispatch
  - Traits can have default implementations: `trait Summary { fn summarize(&self) -> String { String::from("(read more)") } }`
  - Types can implement multiple traits (Rust's answer to multiple inheritance — without the diamond problem)
- Common standard library traits you must know:
  - `Display` — human-readable formatting (`{}`)
  - `Debug` — programmer-readable formatting (`{:?}`)
  - `Clone` — explicit deep copy
  - `Copy` — implicit bitwise copy (marker trait)
  - `PartialEq`/`Eq` — equality comparison
  - `PartialOrd`/`Ord` — ordering comparison
  - `Hash` — hashing
  - `Default` — zero/empty value
  - `From`/`Into` — type conversion
  - `Iterator` — the iteration protocol (huge — powers for loops, map, filter, etc.)
  - `Drop` — destructor
- Generics from first principles:
  - `fn largest<T: PartialOrd>(list: &[T]) -> &T` — works for any type that supports comparison
  - `T: PartialOrd` is a **trait bound** — "T must implement PartialOrd"
  - Multiple bounds: `T: Display + Clone`
  - `where` clause for readability: `fn foo<T>(x: T) -> i32 where T: Display + Clone + Hash { ... }`
  - Monomorphization: the compiler generates a separate function for each concrete type used. Generic code is as fast as hand-written specific code. Zero cost.
  - Generic structs: `struct Wrapper<T> { value: T }`
  - Generic enums: `Option<T>` and `Result<T, E>` are generic enums!
- Static dispatch vs dynamic dispatch:
  - `fn process(item: &impl Summary)` or `fn process<T: Summary>(item: &T)` — static dispatch (monomorphized, inlined, fast)
  - `fn process(item: &dyn Summary)` — dynamic dispatch (vtable lookup, like C++ virtual functions)
  - `Box<dyn Summary>` — owned trait object on the heap
  - When to use which: static dispatch for performance (default), dynamic dispatch when you need heterogeneous collections or runtime polymorphism
  - Object safety: not all traits can be used as `dyn Trait` (e.g., traits with generic methods or `Self` return types)
- Closures — the full story:
  - `|args| body` — anonymous functions that capture their environment
  - Three capture modes (determined automatically by the compiler):
    - `Fn` — captures by shared reference (can be called many times, doesn't mutate captures)
    - `FnMut` — captures by mutable reference (can be called many times, may mutate captures)
    - `FnOnce` — captures by value/move (can be called only once, may consume captures)
  - `move` keyword: `move |x| x + captured_var` — force the closure to take ownership of captures
  - Closures as function parameters: `fn apply<F: Fn(i32) -> i32>(f: F, x: i32) -> i32 { f(x) }`
  - Closures as return values: `fn make_adder(n: i32) -> impl Fn(i32) -> i32 { move |x| x + n }`
  - Closures replace C's function pointers — but they can capture state without needing a `void *context` parameter
- Iterator trait and combinators:
  - `trait Iterator { type Item; fn next(&mut self) -> Option<Self::Item>; }`
  - `.map(|x| x * 2)` — transform each element
  - `.filter(|x| x > &5)` — keep elements that pass a test
  - `.fold(0, |acc, x| acc + x)` — reduce to a single value
  - `.collect::<Vec<_>>()` — gather results into a collection
  - `.enumerate()`, `.zip()`, `.chain()`, `.take()`, `.skip()` — combinators compose
  - Lazy evaluation: nothing happens until you consume the iterator (with `.collect()`, `.for_each()`, `.count()`, etc.)
  - Zero-cost: the compiler fuses iterator chains into a single loop. Often faster than hand-written loops because the compiler can optimize better.
- Concept: **polymorphism in Rust** — traits enable "different types, same interface" without inheritance
  - Generics: compile-time polymorphism (like C++ templates but type-safe)
  - Trait objects: runtime polymorphism (like C++ virtual functions)
  - Enums: closed polymorphism (a fixed set of variants — pattern match to dispatch)
- Concept: **higher-order functions** — functions that take or return other functions
  - Iterator combinators are higher-order functions
  - This is a fundamental concept in CS, not just a Rust feature
- **Katas**: Generic sort (quicksort that works on any `Ord` type), implement `Display` for your structs from Module 09, build map/filter/reduce from scratch using trait bounds, event system (register closures as callbacks, fire events), iterator pipeline that processes a text file (read lines -> filter -> transform -> collect), implement a custom Iterator for a Fibonacci sequence

### 11 — Build: Custom Allocators

- Why custom allocators? The global allocator is general-purpose — you can beat it if you know your allocation pattern
- **Arena (bump) allocator** from first principles:
  - Idea: allocate a big block upfront. "Allocating" just bumps a pointer forward.
  - Freeing: free the entire arena at once (reset the pointer to the start)
  - Perfect for: per-frame game allocations, request handling, parsing
  - Tradeoff: can't free individual items
  - Implementation in Rust: this requires `unsafe` — your first real encounter
- **Pool allocator** from first principles:
  - Idea: pre-allocate N blocks of the same size. Keep a free list.
  - Allocating: pop from free list. Freeing: push to free list. Both O(1).
  - The free list is embedded *inside* the free blocks themselves (pointer reuse)
  - Perfect for: particles, entities, network connections — many objects of the same type
- **Stack allocator**: LIFO — fast, but must free in reverse allocation order
- Unsafe Rust introduction — the rules:
  - `unsafe { ... }` — a block where you promise the compiler "I know what I'm doing"
  - Five things you can do in unsafe that you can't do in safe Rust:
    1. Dereference raw pointers (`*const T`, `*mut T`)
    2. Call unsafe functions
    3. Access mutable static variables
    4. Implement unsafe traits
    5. Access union fields
  - The key insight: `unsafe` doesn't turn off the borrow checker. It just gives you access to raw pointers. All other Rust rules still apply.
  - The contract: the programmer must uphold Rust's safety invariants manually inside `unsafe`
  - `unsafe` is an audit marker — in code review, these blocks get extra scrutiny
- The `GlobalAlloc` trait:
  - `unsafe trait GlobalAlloc { unsafe fn alloc(&self, layout: Layout) -> *mut u8; unsafe fn dealloc(&self, ptr: *mut u8, layout: Layout); }`
  - `Layout` describes size and alignment requirements
  - `#[global_allocator] static ALLOC: MyAllocator = MyAllocator;` — replace the default allocator
  - You can benchmark your allocator against the system allocator
- Raw pointers (`*const T`, `*mut T`):
  - Like C pointers: no borrow checker, no lifetime tracking
  - Can be null, can be dangling, can alias — all the things safe Rust prevents
  - Creating a raw pointer is safe. Dereferencing one requires `unsafe`.
  - `std::ptr` module: `null()`, `null_mut()`, `write()`, `read()`, `copy()`
- Concept: **fragmentation**:
  - External: enough total free memory, but it's scattered in small pieces
  - Internal: allocated block is bigger than needed (padding/alignment waste)
- Concept: **safe abstractions over unsafe code** — the Rust philosophy:
  - Write `unsafe` code in a small, well-tested core
  - Wrap it in a safe API that upholds the invariants
  - Users of your API never need `unsafe`
  - This is how `Vec`, `HashMap`, `String`, and most of the standard library work
- **Katas**: Build three allocators from scratch:
  - Arena allocator (create, alloc, reset, destroy — with alignment)
  - Pool allocator (create, alloc, free, destroy — with embedded free list)
  - Stack allocator (create, push, pop, reset, destroy)
  - Write tests that verify correctness, use Miri to check for undefined behavior
  - Benchmark your allocators against the system allocator with `criterion`

---

## Phase 3: Data Structures & Systems (Modules 12-23)

*Build real systems. Theory enters through pain — you learn algorithms because the project demands them.*

### 12 — Build: Bytecode VM

- What is a virtual machine? A program that pretends to be a computer
- Connecting to Module 00: the fetch-decode-execute cycle **is** a VM — every CPU is this loop
- Stack-based vs. register-based VMs:
  - Stack-based: simpler, operands on a stack (JVM, Python, WebAssembly)
  - Register-based: faster, operands in virtual registers (Lua 5, Dalvik)
  - We build stack-based (simpler to implement)
- The VM architecture in Rust:
  - Bytecode: a `Vec<u8>` of instruction bytes (the "program")
  - Instruction pointer (IP): `usize` — which instruction we're on
  - Operand stack: `Vec<i64>` — where values live during computation
  - Using Rust enums for opcodes: `enum OpCode { Push(i64), Pop, Add, Sub, ... }`
  - The dispatch loop: `loop { match self.fetch() { OpCode::Push(n) => self.push(n), ... } }`
- Instruction set (~20 instructions):
  - Stack: PUSH, POP, DUP, SWAP
  - Arithmetic: ADD, SUB, MUL, DIV, MOD, NEG
  - Comparison: EQ, LT, GT
  - Logic: NOT, AND, OR
  - Control flow: JMP, JZ (jump if zero), JNZ (jump if not zero)
  - I/O: PRINT
  - Halt: HALT
- Rust-specific design choices:
  - Use enums with data for typed instructions (vs. raw bytes)
  - Use `Result` for VM errors (stack underflow, division by zero, invalid opcode)
  - The VM struct owns its memory — ownership model is clean
- How real VMs work: JVM, CPython, Lua — all follow this same pattern
- Why VMs matter: portability, safety (sandboxing), language implementation
- **Katas**: Build a complete stack-based bytecode VM, then build a disassembler:
  - VM: initialize, load bytecode, execute with full dispatch loop
  - Test with real programs: arithmetic, conditionals, loops (factorial, fibonacci, sum 1..N)
  - Disassembler: read bytecode, print human-readable assembly
  - Use Rust's type system to make invalid states unrepresentable

### 13 — File I/O & the Unix Philosophy

- Files from first principles:
  - A file is a named sequence of bytes on persistent storage
  - The OS provides an interface to read/write files
  - File descriptor: a small integer the OS gives you as a "handle" to an open file
- Rust's file I/O:
  - `std::fs::File` — the file handle type (implements `Drop` — auto-closes!)
  - `File::open(path)` — open for reading, returns `Result<File>`
  - `File::create(path)` — create/truncate for writing
  - `OpenOptions::new().append(true).open(path)` — fine-grained control
  - `Read` trait: `.read(&mut buf)` — low-level, returns bytes read
  - `Write` trait: `.write(buf)`, `.write_all(buf)` — low-level writing
  - `BufReader` / `BufWriter` — buffered I/O wrappers
  - Why buffering matters: each system call has overhead. Buffering batches many small reads/writes into fewer system calls.
- `std::io::Read`, `std::io::Write`, `std::io::BufRead` — the trait hierarchy:
  - `Read`: raw byte reading
  - `BufRead`: line-by-line reading, `read_until`
  - `Write`: raw byte writing
  - These traits mean your code works with files, stdin, network sockets, in-memory buffers — all the same interface
- Binary vs. text:
  - Rust files are always binary. There's no "text mode" translation (unlike C on Windows).
  - For text: read bytes, then decode as UTF-8 (`.lines()` does this for you)
- Seeking: `Seek` trait — `seek(SeekFrom::Start(n))`, `SeekFrom::Current(offset)`, `SeekFrom::End(offset)`
- Reading different file types from first principles:
  - Text files: `.lines()` iterator
  - Binary files: `read_exact(&mut [u8])` for headers, structs via byte parsing
  - Image file anatomy: BMP header (magic bytes, width, height, pixel data offset), PPM format
  - The common pattern: magic bytes -> header -> metadata -> payload
- Memory-mapped files:
  - The `memmap2` crate: map a file directly into your address space
  - Accessing the file = accessing memory (the OS handles reading from disk)
  - Returns a `&[u8]` slice — integrates naturally with Rust's borrowing model
  - Fast for large files, but requires `unsafe` under the hood (the crate handles it)
- The `std::path` module:
  - `Path` and `PathBuf` — like `&str` and `String` but for file paths
  - Cross-platform: handles `/` vs `\` automatically
  - `.join()`, `.extension()`, `.parent()`, `.exists()`
- Concept: **everything is a file** (Unix philosophy):
  - Files, directories, devices, pipes, sockets — all accessed through similar interfaces
  - In Rust: the `Read`/`Write` traits unify all byte streams
- Concept: **RAII for file handles** — no `fclose()` needed, ever. The file closes when the `File` value is dropped.
- **Katas**: File copy utility (both raw and buffered, compare performance), hex dump tool, CSV parser (read, parse, query), BMP/WAV header reader (parse binary headers, display metadata), todo app with random-access file storage (fixed-size records, CRUD using `Seek`)

### 14 — Concurrency: Threads, Channels & Shared State

- What is concurrency? From first principles:
  - Multiple tasks making progress (may be interleaved on one CPU)
  - Parallelism: multiple tasks running simultaneously on multiple CPUs
  - Rust makes concurrency **safe** — data races are compile errors, not runtime nightmares
- Threads in Rust:
  - `std::thread::spawn(|| { ... })` — spawn a new OS thread
  - Returns a `JoinHandle<T>` — call `.join()` to wait for the thread and get its result
  - Move closures: `thread::spawn(move || { ... })` — the thread takes ownership of captured variables
  - Why `move`? The spawned thread might outlive the calling function. It must own its data.
- The `Send` and `Sync` traits — Rust's concurrency safety:
  - `Send`: a type can be safely transferred to another thread (most types are `Send`)
  - `Sync`: a type can be safely shared between threads via references (most types are `Sync`)
  - `Rc<T>` is NOT `Send` — you can't send it across threads (use `Arc<T>` instead)
  - `RefCell<T>` is NOT `Sync` — you can't share it between threads (use `Mutex<T>` instead)
  - These are marker traits — the compiler derives them automatically. If you try to send a non-Send type across threads, you get a compile error. Not a data race. A compile error.
- Message passing with channels:
  - `std::sync::mpsc::channel()` — returns `(Sender<T>, Receiver<T>)`
  - `mpsc` = multiple producer, single consumer
  - `tx.send(value)` — send a value (moves ownership to the receiver!)
  - `rx.recv()` — block until a message arrives
  - `rx.try_recv()` — non-blocking check
  - `Sender` can be cloned for multiple producers: `let tx2 = tx.clone();`
  - The ownership transfer through channels is beautiful: the sender gives up the value, the receiver gets it. No shared state. No locks.
- Shared state with Mutex:
  - `Mutex<T>` — mutual exclusion lock wrapping data
  - `let data = Mutex::new(0);` — the data is inside the lock
  - `let mut guard = data.lock().unwrap();` — acquire lock, get mutable access
  - When `guard` is dropped, the lock is released. RAII again!
  - `Arc<Mutex<T>>` — the common pattern for shared mutable state across threads
    - `Arc` for shared ownership (thread-safe reference counting)
    - `Mutex` for mutual exclusion (only one thread can access data at a time)
    - `let shared = Arc::new(Mutex::new(vec![])); let shared_clone = Arc::clone(&shared);`
- `RwLock<T>` — reader-writer lock:
  - Multiple readers OR one writer (like Rust's borrow rules, but enforced at runtime for thread safety)
  - `.read()` for shared access, `.write()` for exclusive access
  - Better than Mutex when reads vastly outnumber writes
- Concept: **race conditions, deadlock, starvation**:
  - Race: outcome depends on unpredictable timing — Rust prevents data races at compile time, but logical races are still possible
  - Deadlock: thread A holds lock X and waits for Y, thread B holds Y and waits for X — both stuck forever. Rust can't prevent this at compile time.
  - Starvation: a thread never gets the lock because others keep grabbing it
- Concept: **message passing vs. shared state**:
  - Message passing (channels): simpler to reason about, no locks, natural for producer-consumer
  - Shared state (Mutex/RwLock): necessary sometimes, requires careful design
  - Rust's philosophy: "Do not communicate by sharing memory; share memory by communicating" (borrowed from Go, enforced by the type system)
- **Katas**: Multi-threaded word counter (parallel file processing), producer-consumer queue (bounded channel), parallel merge sort, shared counter with Arc<Mutex<T>>, dining philosophers (demonstrate and solve deadlock), compare channel-based vs mutex-based solutions for the same problem

### 15 — Build: Mini Shell

- How a shell works from first principles:
  - The REPL loop: print prompt -> read line -> tokenize -> execute -> repeat
  - This is the same event loop pattern as the text editor (Module 27) and the VM (Module 12)
- Tokenizing user input:
  - Split by whitespace, handle quoted strings
  - Recognize special tokens: pipe `|`, redirects `>`, `<`, `>>`
  - Use Rust's `String` splitting and pattern matching
- Builtins vs. external commands:
  - Builtins (`cd`, `exit`, `pwd`): must run in the shell process itself
  - Why `cd` can't be a child process: the child's directory change doesn't affect the parent
  - External commands: spawn a child process
- Process spawning in Rust:
  - `std::process::Command` — the builder for child processes
  - `Command::new("ls").arg("-la").spawn()` — spawn and get a `Child` handle
  - `Command::new("ls").output()` — spawn, wait, capture stdout/stderr
  - `.stdin(Stdio::piped())`, `.stdout(Stdio::piped())` — redirect I/O
  - No `fork()`/`exec()` needed (though available via `nix` crate) — `Command` wraps it safely
- Pipes:
  - `ls | grep .rs` = ls writes to pipe, grep reads from pipe
  - Implementation: chain `Command` instances with piped stdin/stdout
  - Or use raw `nix::unistd::pipe()` for lower-level control
- I/O redirection:
  - `>` stdout to file, `<` stdin from file, `>>` append
  - Implementation: open file, pass as `Stdio::from(file)` to `Command`
- Signal handling: `ctrlc` crate or `signal-hook` crate — Ctrl+C kills the foreground child, not the shell
- **Katas**: Build a working mini shell from scratch:
  - Command-line tokenizer (handle quotes, pipes, redirects)
  - Shell REPL with builtins (cd, pwd, exit)
  - External command execution using `std::process::Command`
  - Pipe support and I/O redirection
  - Graceful Ctrl+C handling

### 16 — Network & Socket Programming

- How the internet works from first principles:
  - Physical layer: electrical signals on wires / radio waves
  - Link layer: Ethernet, WiFi — direct device communication
  - Network layer (IP): addressing and routing
    - IP address: IPv4 (32 bits: 192.168.1.1), IPv6 (128 bits)
    - Routing: each router forwards packets closer to the destination
  - Transport layer (TCP/UDP): reliable/unreliable delivery between programs
  - Application layer (HTTP, DNS, etc.): what the data means
- TCP from first principles:
  - Reliable: guarantees delivery (retransmits lost packets)
  - Ordered: data arrives in the order it was sent
  - Connection-oriented: three-way handshake (SYN, SYN-ACK, ACK)
  - Stream-based: no message boundaries
- UDP from first principles:
  - Unreliable: packets may be lost, duplicated, reordered
  - Connectionless: just send and hope
  - Message-based: each send is a discrete datagram
  - Used for: video streaming, gaming, DNS
- Rust's networking in `std::net`:
  - `TcpListener::bind("127.0.0.1:8080")` — listen for connections
  - `listener.incoming()` — iterator of incoming connections
  - `TcpStream` — a connected TCP socket (implements `Read` + `Write`!)
  - `UdpSocket::bind("127.0.0.1:0")` — UDP socket
  - `SocketAddr`, `IpAddr` — address types
  - Everything returns `Result` — no unchecked errors
- The server pattern in Rust:
  ```
  let listener = TcpListener::bind(addr)?;
  for stream in listener.incoming() {
      let stream = stream?;
      handle_connection(stream);  // or spawn a thread
  }
  ```
- Multi-client strategies:
  - Thread per connection: `thread::spawn(move || handle(stream))` — simple, doesn't scale to thousands
  - Thread pool: reuse a fixed set of threads — better resource control
  - Async I/O (preview): `tokio`/`async-std` — handle thousands of connections in a few threads. Full treatment is beyond this curriculum, but know it exists.
- Concept: **protocols** — agreed-upon formats for communication
- Concept: **client-server model** — one side listens, the other connects
- Concept: **blocking vs. non-blocking I/O**:
  - `TcpStream::set_nonblocking(true)` — returns immediately if no data
  - `mio` crate for event-driven I/O (epoll/kqueue wrapper)
- **Katas**: Echo server/client (TCP), chat application (multi-client with threads), simple DNS resolver, custom binary protocol design and implementation (define message format, serialize/deserialize)

### 17 — Build: HTTP Server

- HTTP from first principles:
  - A text-based request/response protocol running over TCP
  - Request anatomy: method (GET/POST), path, version, headers, blank line, optional body
  - Response anatomy: status line, headers, blank line, body
  - Common status codes: 200 OK, 404 Not Found, 400 Bad Request, 500 Internal Server Error
- Parsing HTTP requests in Rust:
  - Read lines from `BufReader<TcpStream>` until empty line
  - Parse the request line: split by whitespace -> method, path, version
  - Parse headers: split each line by ": " -> key, value -> collect into `HashMap`
  - Rust's string handling makes this clean: `.lines()`, `.split_whitespace()`, `.trim()`
- Content types (MIME):
  - Mapping file extensions to MIME types: `.html` -> `text/html`, `.css` -> `text/css`, etc.
  - Use a match expression or HashMap for the lookup
- Serving static files:
  - Map URL path to filesystem path: `format!("www{}", request_path)`
  - Read file, send with correct Content-Type and Content-Length
  - Security: reject paths containing ".." (path traversal attack)
  - Use `Path::canonicalize()` to resolve symlinks and verify the resolved path is within the www directory
- Building the response:
  - `format!("HTTP/1.0 200 OK\r\nContent-Type: {}\r\nContent-Length: {}\r\n\r\n", mime, len)`
  - Write header bytes, then write body bytes
- Concurrency:
  - Thread per connection: `thread::spawn(move || handle(stream))`
  - Thread pool: use `threadpool` crate or build your own (bounded queue of work items)
- **Katas**: Build a complete HTTP/1.0 server from scratch:
  - HTTP request parser (method, path, headers)
  - Response builder (status line, headers, body)
  - Static file server (serve files from a www/ directory)
  - Thread-per-connection concurrency
  - Path traversal prevention
  - 404 handling for missing files

### 18 — Recursion & Algorithmic Thinking

- What is recursion? A function that calls itself
- Two requirements: base case (when to stop) + recursive case (how to get smaller)
- How it works on the call stack — draw it!
  - factorial(4) -> pushes frame, calls factorial(3) -> pushes frame, calls factorial(2) -> ...
  - Base case reached -> start returning and popping frames
  - Each frame remembers where it was
- Stack overflow: if you never reach the base case, frames pile up until memory runs out
  - Rust's default stack size is 8 MB (configurable)
  - No tail call optimization in Rust (unlike some functional languages) — deep recursion can blow the stack
  - Convert to iteration when depth is unbounded
- Recursion vs. iteration: every recursive function *can* be written iteratively (and vice versa)
  - Recursion is elegant for problems that are naturally self-similar (trees, divide-and-conquer)
  - Iteration is usually faster and safer (no frame overhead, no stack overflow risk)
- Concept: **Big-O notation** from first principles:
  - The question: "how does the work grow as the input grows?"
  - O(1): constant — array index lookup
  - O(n): linear — scanning an array
  - O(n^2): quadratic — nested loops over same data
  - O(log n): logarithmic — binary search, halving
  - O(2^n): exponential — naive fibonacci
  - Why we ignore constants: O(3n) = O(n), because we care about the *shape* of growth
- Why naive recursive fibonacci is O(2^n): draw the call tree — massive duplication
  - Memoization: `HashMap<u64, u64>` to cache results — turns O(2^n) into O(n)
  - Dynamic programming preview: solve subproblems bottom-up instead of top-down
- Concept: **divide and conquer** — break a big problem into smaller identical subproblems, solve each, combine results
- **Katas**: Factorial, fibonacci (recursive -> draw the call tree -> memoized -> iterative -> compare), power function (x^n in O(log n) using squaring), Tower of Hanoi, recursive string reverse, sum of array recursively, benchmark recursive vs iterative vs memoized fibonacci

### 19 — Linked Lists (Why They're Hard in Rust)

**This module is famous. Linked lists are the "Hello, World" of fighting the borrow checker.**

- The problem with arrays (Vec): inserting/deleting in the middle requires shifting all elements — O(n)
- Linked list from first principles:
  - Each element (node) contains: data + a pointer to the next node
  - No contiguous memory needed — nodes can be anywhere in the heap
  - Trade-off: O(1) insert/delete (if you have the pointer), but O(n) to find an element
- Why linked lists are hard in Rust:
  - Each node must own or borrow the next node
  - `Box<Node>` for singly-linked: a node owns its next node. But now you can't have a mutable reference to a node AND traverse past it (aliasing XOR mutability).
  - Doubly-linked lists need each node to point both forward and backward — who owns whom? This is the fundamental tension.
  - The "Learn Rust With Entirely Too Many Linked Lists" book exists for a reason
- Singly linked list with `Box` (the one that works):
  - `struct Node { data: i32, next: Option<Box<Node>> }`
  - `type List = Option<Box<Node>>;`
  - Push at head: O(1) — create node, set next to current head, update head
  - Pop from head: O(1) — take the head, set new head to next
  - This works because ownership flows in one direction
- Doubly linked list approaches:
  - `Rc<RefCell<Node>>` — reference-counted nodes with interior mutability. Works but has runtime overhead and cycle risk.
  - `unsafe` raw pointers — C-style approach wrapped in a safe API. How the standard library's `LinkedList` actually works.
  - `Vec`-based linked list — store nodes in a Vec, use indices instead of pointers. Surprisingly practical.
  - Each approach teaches different Rust concepts
- When to actually use linked lists:
  - Almost never! `Vec<T>` is faster in practice due to cache locality
  - The CPU's cache prefetcher loves contiguous memory (Vec). It hates pointer chasing (linked list).
  - `VecDeque<T>` — a ring buffer that supports O(1) push/pop on both ends. Usually what you want instead.
  - Real use cases: intrusive lists in OS kernels, LRU caches (with hash map), allocation-free queues
- Concept: **the borrow checker teaches you about data structure design**:
  - If the borrow checker rejects your design, it might be telling you the design has a real problem
  - Linked lists with cycles have ambiguous ownership — this is genuinely hard, not a Rust limitation
- Comparing Vec vs. linked list — the honest comparison:
  - Access by index: Vec O(1), linked list O(n)
  - Insert at front: Vec O(n), linked list O(1)
  - Cache performance: Vec wins by a landslide
  - Memory overhead: linked list has a pointer per node
- **Katas**: Implement a singly linked list (push, pop, peek, iter, reverse), attempt a doubly linked list (try Box first, understand why it fails, then use Rc<RefCell<>>), index-based linked list in a Vec, LRU cache, benchmark Vec vs linked list for various operations

### 20 — Stacks & Queues

- Stack from first principles:
  - LIFO: Last In, First Out (like a stack of plates)
  - Operations: push, pop, peek — all O(1)
  - In Rust: `Vec<T>` is already a stack! `.push()`, `.pop()`, `.last()`
  - Build your own anyway to understand the internals
  - Array-based: use a `Vec` or fixed-size array with a top index
- Queue from first principles:
  - FIFO: First In, First Out (like a line at a store)
  - Operations: enqueue (add to back), dequeue (remove from front)
  - Naive Vec-based: dequeue requires shifting — O(n). Bad!
  - Circular buffer from first principles:
    - Use two indices (front, back) that wrap around — O(1)
    - How wrapping works: `index = (index + 1) % capacity`
    - Full vs. empty: track count, or waste one slot
  - `VecDeque<T>` — Rust's standard library double-ended queue (ring buffer implementation)
    - `.push_back()`, `.pop_front()` — both O(1)
    - This is what you use in practice
- When to use which:
  - Stack: undo operations, syntax parsing, DFS, expression evaluation
  - Queue: BFS, task scheduling, buffering, work distribution
- **Katas**: Balanced parentheses checker (stack), expression evaluator (infix -> postfix -> evaluate using a stack), circular buffer from scratch, task queue simulation, implement `Stack<T>` and `Queue<T>` with generic types and proper trait implementations (Display, Iterator)

### 21 — Hash Tables

- The problem: searching a sorted array is O(log n), can we do O(1)?
- Hash function from first principles:
  - A function that takes any input and produces a fixed-size number
  - Same input always gives same output (deterministic)
  - Good hash function: distributes outputs evenly, is fast to compute
  - Rust's `Hash` trait: any type that implements `Hash` can be used as a key
  - `std::collections::hash_map::DefaultHasher` — SipHash (resistant to hash flooding attacks)
- Hash table: array + hash function
  - To store: compute `hash(key) % array_size` -> that's the index
  - Average case: O(1) for insert, lookup, delete
- Collisions — when two keys hash to the same index:
  - Chaining: each slot holds a `Vec<(K, V)>` of entries
  - Open addressing: if slot is taken, probe to the next slot
  - Rust's `HashMap` uses Robin Hood hashing (a variant of open addressing) — excellent average case
- Load factor and rehashing:
  - Too many entries -> too many collisions -> performance degrades
  - Solution: allocate a bigger table, re-insert everything
  - Amortized O(1) per insert
- Rust's `HashMap<K, V>` and `HashSet<T>`:
  - `HashMap::new()`, `.insert(key, value)`, `.get(&key)`, `.remove(&key)`
  - `.entry(key).or_insert(default)` — the entry API for conditional insertion
  - Requires `K: Eq + Hash` — the trait bound for keys
  - `HashSet<T>` — like `HashMap<T, ()>`, for membership testing
- `BTreeMap<K, V>` and `BTreeSet<T>`:
  - Sorted keys, O(log n) operations
  - Requires `K: Ord` instead of `K: Hash + Eq`
  - Use when you need sorted iteration or range queries
- Concept: **amortized complexity** — rehashing is O(n), but happens rarely. Average cost per insert is still O(1).
- Concept: **space-time tradeoff** — hash tables use more memory for faster lookup
- **Katas**: Hash table implementation from scratch (chaining), spell checker (dictionary lookup), word frequency counter, hash table with open addressing (linear probing), benchmark your hash table vs std::collections::HashMap

### 22 — Sorting & Searching

- Searching from first principles:
  - Linear search: check every element — O(n)
  - Binary search: requires sorted data, O(log n)
    - `[T]::binary_search(&target)` — returns `Result<usize, usize>` (found index or insertion point)
    - Implementation: maintain `low` and `high`, check middle, narrow
    - Why log? Halving n repeatedly: n -> n/2 -> n/4 -> ... -> 1 takes log2(n) steps
- Sorting in Rust's standard library:
  - `slice.sort()` — stable sort, requires `T: Ord`
  - `slice.sort_unstable()` — faster, may reorder equal elements
  - `slice.sort_by(|a, b| a.cmp(b))` — custom comparator
  - `slice.sort_by_key(|item| item.field)` — sort by a derived key
  - All use patterns of merge sort (stable) or quicksort (unstable) internally
- Simple sorts — build intuition:
  - Bubble sort: repeatedly swap adjacent elements — O(n^2)
  - Selection sort: find minimum, place first, repeat — O(n^2)
  - Insertion sort: insert each element into sorted position — O(n^2), but fast on nearly-sorted data
- Divide and conquer sorts:
  - Merge sort from first principles:
    - Split, sort halves, merge — O(n log n), stable, O(n) extra space
    - Merging two sorted slices: compare fronts, take smaller
  - Quicksort from first principles:
    - Pick pivot, partition, recurse — O(n log n) average, O(n^2) worst
    - In practice: fastest general-purpose sort
    - Rust's `sort_unstable()` is a hybrid using quicksort patterns
- Implementing generic sorts in Rust:
  - `fn quicksort<T: Ord>(slice: &mut [T])` — works for any orderable type
  - Use trait bounds, not function pointers — zero-cost polymorphism
  - Slice splitting: `let (left, right) = slice.split_at_mut(mid);` — borrow checker friendly
- Concept: **stability in sorting** — preserves order of equal elements
- Concept: **comparison sort lower bound** — O(n log n) is optimal for comparison-based sorts
  - Why: n! possible orderings, each comparison eliminates half -> log2(n!) approx n log n
- **Katas**: Implement all sorts with generic types, benchmark and compare them (count comparisons/swaps), binary search variations (first occurrence, closest value, insert position), visualize sorting in terminal (print array state after each step)

### 23 — Trees & Heaps

- What is a tree? From first principles:
  - A node with zero or more children — no cycles
  - Root, leaf, depth, height — vocabulary
  - Trees are naturally recursive: each subtree is itself a tree
- Tree representation in Rust:
  - `struct Node { value: T, children: Vec<Node> }` — general tree (N-ary)
  - Binary tree: `struct Node { value: T, left: Option<Box<Node>>, right: Option<Box<Node>> }`
  - `Option<Box<Node>>` is the Rust idiom for "maybe a child node"
- Traversals — different ways to visit every node:
  - In-order (left, root, right): visits BST nodes in sorted order
  - Pre-order (root, left, right): serializing/copying
  - Post-order (left, right, root): deleting (children before parent)
  - Level-order (BFS): visit level by level, using a `VecDeque`
  - In Rust: recursive traversal is natural, or use an explicit stack/queue
- Binary Search Tree (BST):
  - Rule: left < parent < right
  - Search, insert, delete — O(log n) if balanced, O(n) if degenerate
  - Rust implementation challenges: mutable tree traversal requires careful borrowing
  - Use `Option<Box<Node>>` and `as_mut()` / `take()` for clean implementations
- AVL Trees from first principles:
  - Balance factor: height(left) - height(right), must be -1, 0, or 1
  - Rotations: LL, RR, LR, RL — the mechanical fix for imbalance
  - Result: guaranteed O(log n) for all operations
- Red-Black Trees (conceptual):
  - Used in `BTreeMap` variants, Linux kernel, Java TreeMap
  - Less strict balancing than AVL -> fewer rotations on insert
  - Rust's `BTreeMap` uses B-Trees instead (better for cache performance)
- Heap from first principles:
  - Complete binary tree stored as an array: parent at `i`, children at `2i+1` and `2i+2`
  - Min-heap: parent <= children. Max-heap: parent >= children.
  - Insert: add at end, bubble up — O(log n)
  - Extract: remove root, move last to root, bubble down — O(log n)
  - `std::collections::BinaryHeap<T>` — max-heap in the standard library
  - For min-heap: use `Reverse(value)` or `BinaryHeap<Reverse<T>>`
- Priority Queue: abstract data type backed by a heap
  - Insert with priority, extract highest/lowest
  - Used in: Dijkstra, scheduling, event-driven simulation
- Tries (prefix trees):
  - Each node = one character, path from root spells a prefix
  - O(m) lookup where m = string length
  - Use `HashMap<char, TrieNode>` for children
  - Autocomplete: walk to prefix node, enumerate descendants
- Concept: **balanced vs. unbalanced** — the difference between O(log n) and O(n)
- **Katas**: BST implementation (insert, search, delete, all traversals), AVL tree with rotations, min-heap priority queue, heap sort, autocomplete with trie, expression tree evaluator, print tree as ASCII art

---

## Phase 4: Systems Building (Modules 24-31)

*Deep systems work. Now go deeper — revisit and master the layers you've been building on.*

### 24 — Build: Database (Key-Value Store)

- What is a database? From first principles:
  - A program that stores data reliably and retrieves it efficiently
  - Key requirements: persistence (survives restarts), durability (survives crashes)
- Page-based storage:
  - Read/write in fixed-size blocks ("pages", typically 4KB)
  - All data structures operate on pages, not individual bytes
  - Page layout: header (page type, free space) + data
  - In Rust: `[u8; 4096]` or `Vec<u8>` for a page, with helper methods for reading/writing fields
- B-Tree from first principles:
  - Problem: BSTs need one disk read per level. BST height = log2(n) — too many reads.
  - Solution: each node holds many keys and many children
  - Height = log_m(n) — with m=1000, a billion records = 3 disk reads
  - Insert: find leaf, insert key. If full, split and push middle key up.
  - Delete: remove key. If underflow, merge or redistribute with sibling.
  - Rust's `BTreeMap` uses this algorithm in memory — we put it on disk
- Write-Ahead Logging (WAL):
  - Before changing the data file, write the change to a log file
  - On crash: replay the log to complete or undo partial changes
  - The log is append-only (sequential writes = fast)
  - In Rust: serialize operations to bytes, write to log file, `fsync()` for durability
- Serialization in Rust:
  - Manual: read/write bytes with known offsets (fastest, most control)
  - `bincode` crate: serialize Rust structs to bytes automatically
  - `serde` crate: the serialization framework (preview — essential for real systems)
- Concept: **ACID properties**: Atomicity, Consistency, Isolation, Durability
- **Katas**: Build a persistent key-value store:
  - Page manager: read/write/allocate pages on disk
  - B-Tree on pages: insert, search, delete with node splitting/merging
  - WAL: log every change, replay on startup
  - CLI: GET, SET, DELETE commands
  - Write tests that simulate crashes (drop the process mid-write, verify recovery)

### 25 — Build: SQL Engine

- Parsing from first principles:
  - Problem: SQL is a string. How does a program understand it?
- Step 1 — Tokenizer (Lexer):
  - Break input into tokens: keywords, identifiers, literals, operators, punctuation
  - In Rust: define a `Token` enum — `enum Token { Select, From, Where, Identifier(String), Number(i64), ... }`
  - Use pattern matching on characters to build tokens
- Step 2 — Parser:
  - Check syntax, build structured representation
  - Recursive descent parsing: a function per grammar rule
  - In Rust: the parser produces an AST using enums
  - `enum Expr { Column(String), Literal(Value), BinOp(Box<Expr>, Op, Box<Expr>) }`
  - `enum Statement { Select { columns: Vec<Expr>, from: String, where_clause: Option<Expr> }, ... }`
  - Rust enums are perfect for ASTs — each variant is a different node type
- Step 3 — Executor:
  - Walk the AST, perform the operations
  - Table scan: iterate all rows, filter by WHERE condition
  - In Rust: implement execution with pattern matching on the AST enum
- The relational model:
  - Tables, rows, columns, primary keys, foreign keys
  - SQL: CREATE TABLE, INSERT, SELECT, UPDATE, DELETE
  - Joins: nested loop, sort-merge, hash join
- Concept: **parsing** — the foundation of language processing: tokenize -> parse -> AST -> execute
- Concept: **relational algebra** — selection, projection, join
- **Katas**: Build a mini SQL engine:
  - Tokenizer for SQL
  - Parser that builds an AST (recursive descent)
  - Executor: CREATE TABLE, INSERT, SELECT with WHERE, simple JOIN
  - Integrate with the key-value store from Module 24 for persistence

### 26 — Text, Unicode & Encoding

- ASCII from first principles:
  - 7 bits -> 128 characters. 'A' = 65, 'a' = 97, '0' = 48.
  - Works for English. Terrible for everyone else.
- Unicode from first principles:
  - One giant table: every character from every writing system gets a unique code point
  - U+0041 = 'A', U+4E16 = '世', U+1F600 = a smiley face
  - Currently ~150,000 characters across 161 scripts
  - A "character" is more complex than you think: combining marks, emoji sequences, grapheme clusters
- UTF-8 from first principles:
  - Variable-length encoding: 1-4 bytes per code point
  - 0xxxxxxx -> 1 byte (ASCII-compatible)
  - 110xxxxx 10xxxxxx -> 2 bytes
  - 1110xxxx 10xxxxxx 10xxxxxx -> 3 bytes
  - 11110xxx 10xxxxxx 10xxxxxx 10xxxxxx -> 4 bytes
  - Why it's brilliant: ASCII is valid UTF-8, self-synchronizing, no byte-order issues
- Rust and UTF-8 — a love story:
  - `String` and `&str` are ALWAYS valid UTF-8. The type system guarantees it.
  - You cannot create a `String` with invalid UTF-8 (in safe code)
  - `String::from_utf8(bytes)` returns `Result` — validates the bytes
  - `str::len()` returns bytes, NOT characters! `"世界".len()` is 6, not 2.
  - `.chars()` iterates over Unicode scalar values (code points)
  - `.bytes()` iterates over raw bytes
  - `.char_indices()` gives `(byte_offset, char)` pairs
  - Indexing a `String` by byte position is a compile error: `s[0]` fails. Why? Slicing in the middle of a multi-byte character would produce invalid UTF-8. Rust prevents this.
  - `&s[0..3]` works but panics if the range doesn't fall on character boundaries
- Grapheme clusters:
  - "e\u{0301}" (e + combining accent) looks like one character but is two code points
  - The `unicode-segmentation` crate for grapheme-aware iteration
  - This is why "how long is this string?" has no simple answer
- UTF-16, UTF-32:
  - UTF-32: fixed 4 bytes per code point — simple but wasteful
  - UTF-16: 2 or 4 bytes — used by Windows and Java
  - Rust's `char` is a Unicode scalar value (4 bytes) — effectively UTF-32 for individual characters
- `OsStr` and `OsString`:
  - File paths on some OSes are not valid UTF-8
  - Rust has separate types for OS strings: `OsStr`/`OsString`, `Path`/`PathBuf`
  - Conversion: `.to_str()` returns `Option<&str>` — might fail on non-UTF-8 paths
- Concept: **abstraction layers** — character -> code point -> encoding -> bytes
- **Katas**: UTF-8 encoder/decoder from scratch, character counter vs byte counter, detect encoding (is this ASCII? UTF-8? invalid?), string reversal that respects grapheme clusters, simple transliterator

### 27 — Build: Text Editor

- Terminal raw mode from first principles:
  - Normally the terminal buffers input until Enter (canonical/cooked mode)
  - Raw mode: get each keypress immediately, disable echo
  - `termios` crate or `crossterm` crate for cross-platform terminal control
  - Why you must restore settings on exit (use `Drop` trait!)
- ANSI escape codes from first principles:
  - `\x1b[` — the escape sequence prefix
  - Move cursor: `\x1b[row;colH`. Clear screen: `\x1b[2J`. Set color: `\x1b[31m` (red).
  - Terminal = a character-based display. You "draw" by printing characters at positions.
- Screen buffer and rendering:
  - Build a buffer of what the screen should look like, then write it all at once (avoid flicker)
  - In Rust: `String` buffer, write escape sequences + content, flush to stdout
- Gap buffer from first principles:
  - Problem: inserting in the middle of a Vec<u8> requires shifting — O(n)
  - Idea: keep a "gap" at the cursor position
  - Insert: put byte in gap — O(1). Move cursor: shift bytes across gap — O(distance).
  - Most edits happen near the cursor -> usually O(1)
  - In Rust: `Vec<u8>` with gap tracked by two indices
  - Alternative: rope (tree of strings), piece table (used in VS Code)
- Building the editor step by step:
  - Step 1: raw mode + read keypresses (use `crossterm` for key events)
  - Step 2: screen rendering with escape codes
  - Step 3: cursor movement (arrow keys, home, end, page up/down)
  - Step 4: text editing (insert, delete, backspace, enter/newline)
  - Step 5: file open and save
  - Step 6: incremental search
  - Step 7: syntax highlighting (keyword matching, string/number detection)
- Rust-specific considerations:
  - All text is UTF-8 — cursor movement must respect character boundaries
  - Use `crossterm` for cross-platform terminal I/O
  - The editor struct owns all state — clean ownership model
  - `Drop` implementation to restore terminal mode on exit (even on panic!)
- Concept: **event loop** — the architecture of interactive programs:
  - Loop: read input -> process -> update state -> render -> repeat
  - Every interactive program uses this: editors, GUIs, games, servers
- **Katas**: Build a minimal text editor step-by-step (inspired by antirez's kilo, ~1000 lines)

### 28 — Build: Git Internals

- Content-addressable storage:
  - Name files by their content (hash the content -> use hash as filename)
  - Same content = same name. Different content = different name.
  - Deduplication for free
- SHA-1 hashing:
  - 20-byte fingerprint of any data
  - Use the `sha1` crate (or implement a simplified version)
  - In Rust: `let hash = Sha1::digest(data);`
- Compression:
  - `flate2` crate for zlib compression/decompression
  - `let compressed = flate2::write::ZlibEncoder::new(Vec::new(), Compression::default());`
- Git objects:
  - Blob: file content
  - Tree: directory listing (filenames -> blob/tree hashes)
  - Commit: snapshot (tree hash + parent(s) + author + message)
  - Each object: `"{type} {size}\0{content}"`, compressed, stored at `.git/objects/{first 2 chars}/{rest}`
- Refs, branches, HEAD:
  - A branch = a file containing a commit hash
  - HEAD = which branch you're on
  - In Rust: all just file reading/writing with `std::fs`
- Concept: **DAGs** — commits form a directed acyclic graph
- Concept: **Merkle trees** — integrity through hash chains
- **Katas**: Build mini-git:
  - `init`: create .git directory structure
  - `hash-object`: compute SHA-1, compress, store as blob
  - `cat-file`: retrieve and decompress an object
  - `write-tree`: create a tree object from current directory
  - `commit-tree`: create a commit
  - Use Rust's strong typing: `struct BlobHash([u8; 20])` newtype for safety

### 29 — Graphs

- What is a graph? Vertices connected by edges
  - Directed, undirected, weighted
- Representations in Rust:
  - Adjacency matrix: `Vec<Vec<bool>>` or `Vec<Vec<f64>>` for weighted
  - Adjacency list: `Vec<Vec<usize>>` or `HashMap<usize, Vec<(usize, f64)>>`
  - The `petgraph` crate for production use (but build your own first)
- BFS from first principles:
  - Queue-based: visit neighbors first, then their neighbors
  - Shortest path in unweighted graphs
  - In Rust: `VecDeque<usize>` as the queue, `HashSet<usize>` for visited
- DFS from first principles:
  - Stack-based (or recursive): go as deep as possible, backtrack
  - Cycle detection, topological sort, connected components
- Dijkstra's shortest path:
  - Always process the unvisited node with smallest known distance
  - Uses a priority queue — `BinaryHeap<Reverse<(Distance, Node)>>`
  - In Rust: `BinaryHeap` is max-heap, so wrap in `Reverse` for min-heap behavior
- Concept: **graph modeling** — social networks, maps, dependencies, web pages
- **Katas**: Maze solver (BFS shortest path, DFS any path), Dijkstra on a road map, topological sort (build system dependencies), six degrees of separation

### 30 — Memory Model & Unsafe Rust (Deep Dive)

- Virtual memory from first principles:
  - Each program gets its own virtual address space
  - Page table: virtual addresses -> physical addresses
  - Pages: 4KB fixed-size chunks
  - Why this matters: your pointer values are virtual, not physical
- The memory hierarchy:
  - Registers (1 cycle) -> L1/L2/L3 cache (3-40 cycles) -> RAM (100+ cycles) -> Disk (millions of cycles)
  - Locality: programs that access nearby memory run faster (cache lines = 64 bytes)
  - Cache-friendly = iterate Vec (contiguous). Cache-unfriendly = chase linked list pointers (scattered).
- Alignment from first principles:
  - CPUs access memory most efficiently at aligned addresses
  - `std::mem::align_of::<T>()` — what alignment does T need?
  - `#[repr(C)]` — C-compatible layout (predictable padding)
  - `#[repr(packed)]` — no padding (may cause slow/invalid unaligned access)
  - `#[repr(align(N))]` — force minimum alignment
- Unsafe Rust — the complete guide:
  - The five unsafe superpowers (from Module 11, now in depth):
    1. Dereference raw pointers
    2. Call unsafe functions
    3. Access/modify mutable statics
    4. Implement unsafe traits
    5. Access union fields
  - Raw pointers deep dive:
    - `*const T` (immutable) and `*mut T` (mutable)
    - `ptr::null()`, `ptr::null_mut()`
    - `ptr::read()`, `ptr::write()`, `ptr::copy()`, `ptr::copy_nonoverlapping()`
    - Pointer arithmetic: `ptr.add(n)`, `ptr.offset(n)`, `ptr.sub(n)`
    - Cast between pointer types: `ptr as *const u8`
  - `std::mem` module:
    - `size_of::<T>()`, `align_of::<T>()`, `size_of_val(&x)`
    - `transmute::<T, U>(value)` — reinterpret bits as a different type (extremely dangerous)
    - `forget(value)` — leak a value (don't run its Drop)
    - `ManuallyDrop<T>` — wrapper that prevents automatic dropping
    - `MaybeUninit<T>` — for working with potentially uninitialized memory
  - FFI (Foreign Function Interface):
    - `extern "C" fn` — declare a function with C calling convention
    - `#[link(name = "c_library")] extern "C" { fn c_function(arg: c_int) -> c_int; }`
    - `std::ffi::CStr`, `CString` — C-compatible strings (null-terminated)
    - The `libc` crate for C type definitions
  - Writing safe abstractions over unsafe:
    - The encapsulation rule: unsafe implementation, safe API
    - Document invariants: what must be true for the unsafe code to be sound?
    - Test with Miri: `cargo +nightly miri test`
- Concept: **soundness** — a safe API built on unsafe code is "sound" if no sequence of safe calls can cause undefined behavior
- **Katas**: Free-list allocator (with coalescing), implement a simple `Vec<T>` from raw memory (alloc, grow, push, pop, drop), FFI wrapper around a C library (e.g., libc's `qsort`), cache-friendly vs cache-unfriendly benchmark

### 31 — Macros & Build System

- Rust macros — NOT C preprocessor text substitution:
  - C macros: dumb text replacement. Rust macros: structured code generation on the AST.
  - Macros operate on token trees, not text — they respect Rust's syntax
- Declarative macros (`macro_rules!`):
  - Pattern matching on syntax: `macro_rules! vec { ($($x:expr),*) => { ... }; }`
  - Fragment specifiers: `$x:expr` (expression), `$x:ident` (identifier), `$x:ty` (type), `$x:pat` (pattern), `$x:tt` (token tree)
  - Repetition: `$($x:expr),*` — zero or more expressions separated by commas
  - How `println!` works: it's a macro that generates format code at compile time
  - How `vec!` works: `vec![1, 2, 3]` expands to code that creates a Vec and pushes elements
  - Hygiene: macro variables don't leak into or capture surrounding scope (unlike C macros!)
- Procedural macros (overview — advanced):
  - Derive macros: `#[derive(Debug, Clone, Serialize)]` — generate implementations based on struct/enum shape
  - Attribute macros: `#[route("/api/users")]` — transform the annotated item
  - Function-like macros: `sql!(SELECT * FROM users)` — custom syntax
  - These are compiled Rust programs that run at compile time and generate code
  - The `syn` and `quote` crates for parsing and generating Rust code
- Cargo features and configuration:
  - `[features]` in Cargo.toml: conditional compilation
  - `#[cfg(feature = "json")]` — compile this code only if the "json" feature is enabled
  - `#[cfg(target_os = "linux")]` — platform-specific code
  - `#[cfg(test)]` — test-only code
  - Feature flags vs. C's `#ifdef`: structured, namespaced, integrated with the build system
- Cargo workspaces:
  - Multiple crates in one repository
  - Shared Cargo.lock, shared target directory
  - `[workspace] members = ["crate-a", "crate-b"]`
- Build scripts (`build.rs`):
  - A Rust program that runs before your crate is compiled
  - Use cases: generate code, link C libraries, compile protobuf schemas
  - `println!("cargo:rerun-if-changed=src/schema.proto")` — tell Cargo when to re-run
- Concept: **metaprogramming** — code that generates code
  - C: preprocessor (text). Rust: macros (AST). Both generate code at compile time, but Rust's approach is type-safe.
- Concept: **conditional compilation** — include/exclude code based on features, target, or configuration
- **Katas**: Write a `hashmap!` macro (like `vec!` but for HashMaps), debug logging macro with file/line info, a derive macro for a simple trait (using `syn`/`quote`), multi-crate workspace with shared library and two binaries, build script that generates Rust code from a config file

---

## Phase 5: Applications (Modules 32-38)

*Pick your track. Build something that fascinates you.*

### 32 — Encryption & Security

- Why encryption? Transform data so only authorized parties can read it
- Classical ciphers:
  - Caesar cipher: shift each letter by N positions
  - XOR cipher: `plaintext ^ key = ciphertext`, `ciphertext ^ key = plaintext`
  - One-time pad: XOR with a truly random key the same length as the message (unbreakable)
- Symmetric encryption (AES concept):
  - Same key for encryption and decryption
  - AES: 16-byte blocks, 128/192/256-bit keys
  - Block cipher modes: ECB (bad), CBC (better)
  - In Rust: `aes` and `block-modes` crates for real AES
- Hash functions:
  - SHA-256: any input -> 256-bit output
  - Properties: deterministic, one-way, collision-resistant, avalanche effect
  - In Rust: `sha2` crate — `Sha256::digest(data)`
  - Uses: password storage (hash + salt), integrity checking, git
- Modular arithmetic (needed for RSA):
  - Clock analogy: `(a + b) mod n`
  - Modular exponentiation: `a^b mod n` — computable even for huge numbers
- RSA from first principles:
  - Two large primes p, q. n = p * q.
  - Public key (n, e), private key (n, d)
  - Encrypt: `c = m^e mod n`. Decrypt: `m = c^d mod n`.
  - In Rust: use `num-bigint` crate for big integer arithmetic
- Diffie-Hellman key exchange:
  - Two strangers agree on a shared secret over a public channel
  - Based on the discrete logarithm problem
- Concept: **key exchange**, **digital signatures**, **certificates & chain of trust**, **TLS**
- **Katas**: Caesar cipher breaker (brute force + frequency analysis), XOR encryption, SHA-256 implementation from the spec, RSA key generation and encrypt/decrypt, Diffie-Hellman simulation

### 33 — Graphics Programming

- Pixels and color from first principles:
  - Screen = 2D grid of (R, G, B) values, 0-255 each
  - Color spaces: RGB (additive), HSV/HSL (more intuitive for manipulation)
- Image formats:
  - PPM: simplest format — `P6\n640 480\n255\n` + raw RGB bytes
  - BMP: real-world format with headers
  - In Rust: write pixels as bytes to a file — no library needed for PPM
  - The `image` crate for real image I/O (many formats)
- Drawing primitives:
  - Bresenham's line algorithm: integer-only line drawing
  - Midpoint circle algorithm
  - Flood fill
  - In Rust: operate on a `Vec<u8>` or `Vec<[u8; 3]>` pixel buffer
- 2D transformations:
  - Translation, scaling, rotation (the rotation matrix)
  - Matrix representation: all transformations as matrix multiplication
  - In Rust: `nalgebra` crate for serious linear algebra, or roll your own for learning
- Concept: **rasterization** — converting math to pixels
- Concept: **linear algebra basics** — vectors, matrices, dot product
- **Katas**: PPM image generator (gradients, shapes), Bresenham line drawer, Mandelbrot set renderer, Conway's Game of Life with terminal visualization

### 34 — Image Processing

- Pixel operations: brightness, contrast, gamma correction, grayscale, sepia, inversion
  - Grayscale: `0.299*R + 0.587*G + 0.114*B` (luminance-weighted)
- Convolution from first principles:
  - Slide a kernel over the image, multiply and sum
  - Different kernels = different effects:
    - Box blur, Gaussian blur, sharpen, edge detection (Sobel)
  - In Rust: iterate over pixel buffer with kernel offsets, handle edges
- Resizing:
  - Nearest-neighbor: fast but blocky
  - Bilinear interpolation: smoother
- Compositing:
  - Alpha blending: `result = fg * alpha + bg * (1 - alpha)`
- Instagram-style filters:
  - Chain multiple effects into presets (warm, cool, vintage, dramatic)
  - In Rust: compose functions — `fn apply_filter(img: &mut Image, filter: &[Box<dyn Effect>])`
- Histogram equalization: automatic contrast enhancement
- Concept: **convolution** — one operation that powers blur, sharpen, edge detect, and neural networks
- **Katas**: Image effects library (brightness, contrast, blur, sharpen, edge detect), 5 named filter presets, image resizer, histogram equalizer, green-screen compositing

### 35 — Ray Tracing

- Vectors in 3D: add, subtract, dot product, cross product, normalize
- Rays: `origin + t * direction`
- Ray-sphere intersection: solve the quadratic equation
  - Discriminant: negative = miss, zero = tangent, positive = two hits
- Lighting:
  - Ambient: constant everywhere
  - Diffuse (Lambertian): `brightness = dot(normal, light_direction)`
  - Specular (Phong): shiny highlights based on reflection angle
- Shadows: cast ray toward light, check for intersection
- Reflection: recursive ray tracing
- Refraction: Snell's law, total internal reflection
- Camera model: cast one ray per pixel through a virtual screen
- Anti-aliasing: multiple rays per pixel, average the colors
- Rust advantages:
  - Structs for `Vec3`, `Ray`, `Sphere`, `Material` — clean type-driven design
  - `impl` blocks for operations: `ray.at(t)`, `sphere.intersect(&ray)`
  - Easy parallelism: `rayon` crate — `pixels.par_iter_mut().for_each(|pixel| trace(pixel))` for free multi-core rendering
- Concept: **ray tracing** — simulate light, one ray per pixel
- **Katas**: Build a ray tracer step by step:
  - Vector library
  - Ray-sphere intersection (render silhouette)
  - Diffuse lighting (3D-looking spheres)
  - Specular highlights
  - Shadows
  - Reflection (recursive)
  - Multiple objects and lights
  - Parallel rendering with `rayon`

### 36 — Date & Time

- Unix timestamps: seconds since January 1, 1970 00:00:00 UTC
  - A single integer represents any moment
  - Easy to compare, subtract, add
- Rust's time types:
  - `std::time::SystemTime` — wall clock time (can go backwards!)
  - `std::time::Instant` — monotonic clock (only goes forward, for measuring durations)
  - `std::time::Duration` — a span of time (seconds + nanoseconds)
  - `Instant::now()`, `instant.elapsed()` — benchmarking pattern
  - The `chrono` crate for full calendar/timezone support:
    - `Utc::now()`, `Local::now()`
    - `NaiveDate`, `NaiveDateTime` — without timezone
    - `DateTime<Utc>`, `DateTime<Local>` — with timezone
    - `.format("%Y-%m-%d %H:%M:%S")` — strftime formatting
- Time zones from first principles:
  - UTC as the reference
  - Daylight saving: offset changes (politics, not physics)
  - Rule: store UTC, display local. Always.
  - `chrono-tz` crate for the tz database
- Calendar math:
  - Leap years, days per month, day-of-week algorithms
- Concept: **monotonic vs. wall clock** — use Instant for durations, SystemTime for "what time is it"
- Concept: **epoch-based time** — reduce calendars to a counter
- **Katas**: Date formatter, time zone converter, countdown timer, day-of-week calculator, duration calculator, stopwatch using `Instant`

### 37 — Machine Learning from Scratch

- What is ML? Function approximation from data
- Math prerequisites built from first principles:
  - Derivative: slope at a point. `f'(x) = lim(h->0) [f(x+h) - f(x)] / h`
  - Partial derivatives: derivative with respect to one variable
  - Chain rule: `d/dx f(g(x)) = f'(g(x)) * g'(x)` — the key to backpropagation
  - Matrix multiplication: row-times-column dot products
  - In Rust: build a simple matrix library (`Vec<Vec<f64>>` or flat `Vec<f64>` with row-major indexing)
- Linear regression:
  - Find the best line `y = wx + b` for given data points
  - Loss function: Mean Squared Error
  - Gradient descent: `w = w - learning_rate * dL/dw`
  - Implement: initialize, predict, compute loss, compute gradient, update, repeat
- Logistic regression:
  - Sigmoid function: `1 / (1 + e^(-x))` — squashes to (0, 1)
  - Binary classification
- Neural networks:
  - Neuron: `output = activation(w1*x1 + w2*x2 + ... + b)`
  - Activation functions: sigmoid, ReLU (`max(0, x)`)
  - Layers: input -> hidden -> output
  - Forward pass: compute layer by layer
  - Backpropagation: chain rule applied backwards through layers
  - Training loop: forward -> loss -> backprop -> update weights
- Rust advantages:
  - Strong typing prevents shape mismatches (matrix dimensions)
  - No garbage collector pauses during training
  - `ndarray` crate for n-dimensional arrays (like NumPy)
  - `rayon` for parallel data processing
- Concept: **gradient descent** — walk downhill on the loss landscape
- Concept: **overfitting** — memorizing vs generalizing
- **Katas**: Matrix library, linear regression from scratch (plot loss curve), logistic regression classifier, 2-layer neural network trained on XOR, simple digit classifier on MNIST subset

### 38 — Capstone Project

Pick one (or combine). The goal: demonstrate mastery by building something substantial with minimal guidance.

- **Unix Shell**: pipes, redirection, job control, command history, scripting
- **HTTP Server**: thread pool, routing, static files, JSON API, basic auth
- **Database**: extend the mini-DB — transactions, multi-table joins, secondary indexes, query optimizer
- **Game**: terminal-based (crossterm) or graphical (macroquad/bevy) — game loop, collision detection, simple AI
- **Compiler**: design a tiny language -> lexer -> parser -> AST -> bytecode -> VM interpreter
- **Image Processing Pipeline**: load images, chain effects, batch process, CLI interface
- **Emulator**: CHIP-8 or GameBoy — instruction decoding, timing, display, input
- **Async Web Scraper**: tokio + reqwest + scraper — concurrent HTTP requests, HTML parsing, data extraction
- **Distributed Key-Value Store**: TCP protocol, replication, consistency model

---

## CS Concepts Map (where each concept is first introduced)

| Concept | Module | Why here |
|---------|--------|----------|
| Binary & number systems | 00 | Foundation for everything |
| Fetch-decode-execute | 00 | What a CPU actually does |
| Compilation pipeline (LLVM) | 01 | Understand your tools |
| Data representation | 02 | Everything is bits + interpretation |
| Two's complement | 02 | How negative numbers work |
| IEEE 754 floating point | 02 | Why 0.1 + 0.2 != 0.3 |
| Expressions vs statements | 03 | Rust's expression-oriented design |
| Boolean logic | 03 | Control flow depends on it |
| Exhaustive pattern matching | 03 | The compiler forces completeness |
| Abstraction | 04 | Functions hide details |
| Modules as namespaces | 04 | Rust's answer to header files |
| Debugging as curriculum | 05 | Tools are a force multiplier |
| Unix philosophy | 06 | Small composable tools |
| Error handling (Result/?) | 06 | Errors are values, not exceptions |
| Ownership | 07 | THE Rust concept |
| Borrowing & references | 07 | Aliasing XOR mutability |
| Lifetimes | 07 | How long references live |
| String vs &str | 07 | Owned vs borrowed data |
| Smart pointers (Box/Rc/Arc) | 08 | Heap management without GC |
| RAII | 08 | Resources tied to lifetimes |
| Interior mutability | 08 | RefCell moves checks to runtime |
| Algebraic data types | 09 | Enums as sum types |
| Option/Result philosophy | 09 | Make illegal states unrepresentable |
| Traits (polymorphism) | 10 | Shared behavior without inheritance |
| Generics (monomorphization) | 10 | Zero-cost abstractions |
| Closures (Fn/FnMut/FnOnce) | 10 | Functions that capture state |
| Iterator combinators | 10 | Lazy, composable data processing |
| Unsafe Rust | 11 | The escape hatch, used responsibly |
| Custom allocators | 11 | Control memory layout |
| Fragmentation | 11 | Allocator tradeoffs |
| Virtual machine / fetch-decode-execute | 12 | Build what Module 00 described |
| RAII for I/O | 13 | Files close themselves |
| Send/Sync traits | 14 | Compile-time thread safety |
| Channels (message passing) | 14 | Share by communicating |
| Mutex/RwLock | 14 | Shared state concurrency |
| Race conditions / deadlock | 14 | Concurrency hazards |
| Process spawning | 15 | Command::new replaces fork/exec |
| Protocols | 16 | Agreed-upon communication formats |
| Client-server model | 16 | Network architecture |
| HTTP as structured text | 17 | Internet demystified |
| Big-O notation | 18 | How work scales with input |
| Divide and conquer | 18 | Recursion's power pattern |
| Borrow checker vs data structures | 19 | Why linked lists are hard in Rust |
| Amortized complexity | 21 | Hash tables, dynamic arrays |
| Hashing (Hash trait) | 21 | Map any data to a fixed-size number |
| Stability in sorting | 22 | sort() vs sort_unstable() |
| Comparison sort lower bound | 22 | Why O(n log n) is optimal |
| Tree recursion | 23 | Trees are recursive by nature |
| Balanced vs unbalanced | 23 | O(log n) vs O(n) |
| ACID properties | 24 | Database reliability |
| B-Trees for disk | 24 | Optimize for I/O, not CPU |
| Parsing (lexer/parser/AST) | 25 | How programs understand text |
| Relational algebra | 25 | The math behind SQL |
| Character encoding (UTF-8) | 26 | Strings are not arrays of bytes |
| Content-addressable storage | 28 | Name things by their content |
| DAGs / Merkle trees | 28 | Integrity through hash chains |
| Graph modeling | 29 | Many problems are graphs |
| Virtual memory | 30 | How the OS manages memory |
| Locality & caching | 30 | Why Vec beats LinkedList |
| Raw pointers & FFI | 30 | Interop with C, unsafe deep dive |
| Soundness | 30 | Safe APIs over unsafe code |
| Metaprogramming (macros) | 31 | Code that generates code |
| Conditional compilation | 31 | cfg attributes and features |
| Modular arithmetic | 32 | Foundation of encryption math |
| Key exchange | 32 | How strangers share secrets |
| Rasterization | 33 | Math to pixels |
| Convolution | 34 | The universal image operation |
| Epoch-based time | 36 | Reduce calendars to a counter |
| Gradient descent | 37 | Walk downhill to find the best answer |
| Backpropagation | 37 | Chain rule applied to neural networks |

---

## Build Artifacts Map (when you produce something real)

| Module | What You Build | What It Teaches |
|--------|---------------|-----------------|
| 06 | Unix CLI tools (wc, grep, head, uniq) | Result/?, BufRead, args, stdin/stdout |
| 11 | Arena, pool, stack allocators | unsafe Rust, GlobalAlloc, raw pointers |
| 12 | Stack-based bytecode VM | Enums, dispatch loop, VM architecture |
| 15 | Mini Unix shell | std::process::Command, pipes, signals |
| 17 | HTTP server from scratch | TcpListener, threads, string parsing |
| 24 | Persistent key-value database | B-Trees, pages, WAL, file I/O |
| 25 | SQL tokenizer + parser + executor | Enums as ASTs, recursive descent |
| 27 | Terminal text editor | Raw mode, gap buffer, event loop |
| 28 | Mini git (hash-object, cat-file, commit) | Content addressing, SHA-1, compression |
| 33-35 | Graphics + ray tracer | Linear algebra, parallelism with rayon |
| 38 | Capstone (student's choice) | Everything |

---

## Progression Notes

- **Spiral, not linear**: each phase builds on the previous, but concepts are revisited at deeper levels
- Every phase contains a **build** — you never go more than ~4 weeks without producing a working artifact
- Theory arrives **on demand**: you learn Big-O when sorting matters, recursion when trees need it, not before
- Modules within a phase are sequential; phases can sometimes overlap based on interest
- **Tool mastery is continuous**: clippy, cargo test, rust-gdb, miri are used from Module 05 onward
- **The compiler IS the curriculum**: Rust's error messages teach ownership, lifetimes, and type safety. Read them carefully. Every error is a lesson.
- **Debugging IS the curriculum**: systems programming is feedback loops — learning to read compiler errors, use debuggers, run miri, trace execution, and reduce bugs to tiny repros is the hidden curriculum behind every "I built X" story
- Estimated pace: ~1 module/week, build modules may take 2-3 weeks
- Total: ~39 modules over 1-2 years
- The builder loop never stops: Build -> Break -> Debug -> Read -> Fix -> Repeat

## Rust-Specific Learning Notes

- **The borrow checker is your teacher, not your enemy.** Every error it gives you corresponds to a real bug that C would let through silently. When you fight it, ask "what bug is it preventing?"
- **Ownership before algorithms.** Modules 07-11 are the heart of this curriculum. Don't rush past them. Ownership intuition makes everything else easier.
- **Read the standard library source.** Rust's stdlib is written in Rust — you can read `Vec`, `HashMap`, `String` implementations. They're excellent learning material.
- **Embrace the type system.** Use enums to make illegal states unrepresentable. Use newtypes to prevent argument mixups. Use traits for shared behavior. The compiler becomes your ally.
- **Unsafe is not failure.** Sometimes you need it (allocators, FFI, data structures). The goal is: small unsafe core, large safe API. Document your invariants. Test with Miri.

## Why This Curriculum Works (Research-Backed)

This structure is grounded in computing-education research and real-world observation:

- **Self-directed learners who succeed** use intrinsic motivation, routines, progress tracking, peer discussion, and structured self-management — not just "talent"
- **Debugging skill separates novices from competent programmers**: novices make more syntax errors and spend more time on bugs; competent programmers revise more effectively — the difference is feedback loop quality
- **Tool fluency is a force multiplier**: MIT's Missing Semester argues this is absent from many formal curricula — students are hundreds of hours faster once they control the terminal, editor, version control, and debugging environment
- **Community apprenticeship matters**: young builders advance by hovering near strong communities (Rust forums, r/rust, the Rust Discord, This Week in Rust) where they copy expert habits
- **Rust's compiler is uniquely suited for learning**: unlike C where mistakes silently compile, Rust catches errors early with helpful messages. The compiler is a patient, tireless tutor.
- **AI accelerates lookup, not understanding**: modern learners can ask "explain the borrow checker" or "why can't I have two mutable references?" much faster — but systems work punishes shallow understanding quickly, so the human still has to truly get it
