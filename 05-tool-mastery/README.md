# Module 05 — Tool Mastery

## Why Tools Matter

A craftsperson is only as good as their tools — and their ability to use them.

In C, you learn GDB for debugging, valgrind for memory checking, and make for
building. Rust replaces all of these with a unified, modern toolchain built
around **cargo**. The philosophy is the same: *understand your tools deeply, and
they will save you hours of debugging.*

Rust's tooling is arguably the best in any systems language. The compiler itself
is your first and most powerful tool — its error messages are famously helpful.
On top of that, cargo integrates building, testing, linting, formatting,
documentation, and even memory safety checking into a single workflow.

```
                        The Cargo Workflow
    ┌─────────────────────────────────────────────────┐
    │                                                 │
    │   cargo check ──> Fast type-check (no binary)   │
    │        │                                        │
    │        v                                        │
    │   cargo clippy ──> Lint for idioms + bugs       │
    │        │                                        │
    │        v                                        │
    │   cargo fmt ──> Auto-format code                │
    │        │                                        │
    │        v                                        │
    │   cargo build ──> Compile (debug by default)    │
    │        │                                        │
    │        v                                        │
    │   cargo test ──> Run all tests                  │
    │        │                                        │
    │        v                                        │
    │   cargo miri test ──> Check for UB              │
    │        │                                        │
    │        v                                        │
    │   cargo build --release ──> Optimized binary    │
    │                                                 │
    └─────────────────────────────────────────────────┘
```

---

## Cargo Beyond Basics

You already know `cargo new` and `cargo run`. Here is the full toolkit.

### `cargo check` — Fast Type Checking

```bash
cargo check
```

This runs the compiler's front-end (parsing, type checking, borrow checking)
**without** generating a binary. It is 2-5x faster than a full build. Use it
when you just want to see if your code compiles.

**When to use it:** After every change. It is your tightest feedback loop.

### `cargo build --release` — Optimized Builds

```bash
cargo build --release    # Output in target/release/
```

Debug builds (`cargo build`) include:
- Debug symbols (for GDB/LLDB)
- Integer overflow checks (panics on overflow)
- No optimizations

Release builds (`cargo build --release`) include:
- Full optimizations (LTO, inlining, dead code elimination)
- Integer overflow **wraps** instead of panicking!
- No debug symbols by default

**Important:** Code that works in debug mode can behave differently in release
mode if it relies on overflow panicking. Always test in both modes.

### `cargo test` — Built-in Test Runner

```bash
cargo test                  # Run all tests
cargo test test_name        # Run tests matching "test_name"
cargo test -- --ignored     # Run only #[ignore] tests
cargo test -- --nocapture   # Show println! output
```

Tests are first-class citizens in Rust. You write them right next to your code.

### `cargo doc --open` — Documentation Generation

```bash
cargo doc --open
```

Generates HTML documentation from `///` doc comments and opens it in your
browser. Every public function, struct, and module gets a page. Code examples
in doc comments are **compiled and run as tests**.

### `cargo bench` — Benchmarking

```bash
cargo bench
```

Runs benchmarks defined with the `criterion` crate (or the nightly-only
built-in benchmarking). Measures execution time with statistical rigor.

---

## Cargo Clippy — The Super-Linter

```bash
cargo clippy
cargo clippy -- -D warnings    # Treat warnings as errors (CI mode)
```

Clippy is like having a Rust expert review your code. It catches hundreds of
patterns:

### Common Lints

| Lint | What It Catches | Fix |
|------|----------------|-----|
| `needless_return` | `return x;` at end of function | Just write `x` |
| `redundant_clone` | `.clone()` on a value about to be dropped | Remove the clone |
| `manual_map` | `match opt { Some(x) => Some(f(x)), None => None }` | Use `.map(f)` |
| `useless_conversion` | `.into()` when types already match | Remove the conversion |
| `iter_find` on slices | `.iter().find(\|&&x\| x == val).is_some()` | Use `.contains(&val)` |

### Suppressing Lints

Sometimes clippy is wrong for your specific case:

```rust
#[allow(clippy::needless_return)]
fn explicit_for_clarity() -> i32 {
    return 42;  // clippy won't complain
}
```

But **always understand why** before suppressing. Clippy is right 95% of the time.

---

## Cargo Fmt — Automated Formatting

```bash
cargo fmt           # Format all code
cargo fmt -- --check   # Check without modifying (for CI)
```

No more style debates. `rustfmt` enforces a standard style. Everyone's code
looks the same. You can customize via `rustfmt.toml`:

```toml
# rustfmt.toml
max_width = 100
tab_spaces = 4
use_small_heuristics = "Max"
```

---

## Cargo Miri — The Memory Safety Checker

Miri replaces valgrind. It interprets Rust's MIR (Mid-level Intermediate
Representation) and detects undefined behavior at runtime.

```bash
rustup +nightly component add miri
cargo +nightly miri test
cargo +nightly miri run
```

### What Miri Catches

- Out-of-bounds memory access
- Use-after-free
- Invalid pointer arithmetic
- Data races in concurrent code
- Reading uninitialized memory
- Violations of Stacked Borrows rules

```
              Miri Execution Model
    ┌──────────────────────────────────────┐
    │         Your Rust Code               │
    │              │                        │
    │              v                        │
    │     Compiler Front-End               │
    │     (parsing, type checking)         │
    │              │                        │
    │              v                        │
    │          MIR Generation              │
    │     (Mid-level IR — simplified)      │
    │              │                        │
    │       ┌──────┴──────┐                │
    │       v             v                │
    │   Normal Build    Miri               │
    │   (LLVM → asm)   (interprets MIR)   │
    │                     │                │
    │                     v                │
    │              Checks every            │
    │              memory access           │
    │              for validity            │
    └──────────────────────────────────────┘
```

**Limitation:** Miri cannot check FFI (calls to C code). It only works on pure
Rust code (both safe and unsafe).

---

## rust-gdb / rust-lldb — Debugging Rust

Rust compiles to native code, so you can use GDB or LLDB. The `rust-gdb` and
`rust-lldb` wrappers add pretty-printing for Rust types.

```bash
cargo build                  # Debug info included by default
rust-gdb target/debug/my_program
```

### Essential Commands

```
(gdb) break main             # Breakpoint at main
(gdb) break src/main.rs:42   # Breakpoint at line 42
(gdb) run                    # Start the program
(gdb) next                   # Step over (execute line)
(gdb) step                   # Step into (enter function)
(gdb) print my_var           # Inspect a variable
(gdb) print my_vec           # Pretty-prints Vec contents
(gdb) backtrace              # Show call stack
(gdb) continue               # Resume execution
(gdb) watch my_var           # Break when my_var changes
(gdb) break foo if x > 10   # Conditional breakpoint
```

### Pretty-Printing Rust Types

`rust-gdb` knows how to display:
- `String` as `"hello"` (not raw pointer + length + capacity)
- `Vec<i32>` as `[1, 2, 3]` (not a heap pointer)
- `HashMap` with key-value pairs
- `Option<T>` as `Some(42)` or `None`
- `Result<T, E>` as `Ok(value)` or `Err(error)`

---

## Compiler Error Messages — Rust's Best Debugging Tool

Rust's compiler errors are legendarily good. They tell you:
1. **What** went wrong
2. **Where** it went wrong (with underlined code)
3. **Why** it is wrong (with an explanation)
4. **How to fix it** (with a suggestion)

### Reading Error Messages

```
error[E0382]: borrow of moved value: `s`
 --> src/main.rs:4:20
  |
2 |     let s = String::from("hello");
  |         - move occurs because `s` has type `String`
3 |     let s2 = s;
  |              - value moved here
4 |     println!("{}", s);
  |                    ^ value borrowed here after move
  |
  = note: this error can be fixed by cloning `s` before moving
help: consider cloning the value
  |
3 |     let s2 = s.clone();
  |               ++++++++
```

### Getting More Detail

```bash
rustc --explain E0382
```

This prints a full essay explaining the error, with examples. Every error code
(`E0XXX`) has one of these explanations.

### The Borrow Checker Error Format

Borrow checker errors always follow this pattern:

```
1. What happened:    "cannot borrow `x` as mutable"
2. First borrow:     "immutable borrow occurs here"
3. Second borrow:    "mutable borrow occurs here"
4. Conflict:         "immutable borrow later used here"
```

Read them top-to-bottom. The last line is usually the key — it shows where the
conflict actually materializes.

---

## Cargo Test In Depth

```
              The Rust Test Pyramid
    ┌─────────────────────────────────────┐
    │                                     │
    │           Doc Tests                 │
    │        (in /// comments)            │
    │     Ensure examples compile         │
    │                                     │
    │   ─ ─ ─ ─ ─ ─ ─ ─ ─ ─ ─ ─ ─ ─    │
    │                                     │
    │       Integration Tests             │
    │      (in tests/ directory)          │
    │    Test public API end-to-end       │
    │                                     │
    │   ─ ─ ─ ─ ─ ─ ─ ─ ─ ─ ─ ─ ─ ─    │
    │                                     │
    │         Unit Tests                  │
    │     (in #[cfg(test)] mod)           │
    │   Test individual functions         │
    │   Can access private items          │
    │                                     │
    └─────────────────────────────────────┘
```

### Unit Tests — Same File

```rust
fn add(a: i32, b: i32) -> i32 {
    a + b
}

#[cfg(test)]        // Only compiled when testing
mod tests {
    use super::*;   // Import from parent module

    #[test]
    fn test_add() {
        assert_eq!(add(2, 3), 5);
    }

    #[test]
    #[should_panic(expected = "overflow")]
    fn test_overflow() {
        add(i32::MAX, 1);  // Should panic
    }

    #[test]
    #[ignore]  // Skipped unless --ignored flag
    fn test_slow_operation() {
        // expensive test here
    }
}
```

### Integration Tests — tests/ Directory

```
my_crate/
├── src/
│   └── lib.rs
└── tests/
    └── integration_test.rs   // Each file is a separate test crate
```

Integration tests can only use the public API. They are compiled as separate
crates.

### Doc Tests — In Comments

```rust
/// Adds two numbers.
///
/// # Examples
///
/// ```
/// let result = my_crate::add(2, 3);
/// assert_eq!(result, 5);
/// ```
pub fn add(a: i32, b: i32) -> i32 {
    a + b
}
```

The code block in the doc comment is **compiled and executed** as a test when
you run `cargo test`. If it fails, the test fails.

### Test Assertions

```rust
assert!(condition);                    // Panic if false
assert_eq!(left, right);              // Panic if not equal
assert_ne!(left, right);              // Panic if equal
assert!(val > 0, "val was {}", val);  // Custom message
```

### Test Filtering

```bash
cargo test              # All tests
cargo test add          # Tests containing "add"
cargo test -- --ignored # Only #[ignore] tests
cargo test -- --test-threads=1  # Run sequentially
```

---

## Exercises

1. **clippy_fixes** — Rewrite non-idiomatic code so clippy is happy
2. **error_handling** — Implement proper Result/Option patterns
3. **debug_detective** — Find and fix bugs using debugging skills

Run exercises:
```bash
cargo run --bin ex-clippy-fixes -p kata-05-tool-mastery
cargo run --bin ex-error-handling -p kata-05-tool-mastery
cargo run --bin ex-debug-detective -p kata-05-tool-mastery
```

Check solutions:
```bash
cargo run --bin sol-clippy-fixes -p kata-05-tool-mastery
cargo run --bin sol-error-handling -p kata-05-tool-mastery
cargo run --bin sol-debug-detective -p kata-05-tool-mastery
```
