# Module 30: Memory Model and Unsafe Rust

## Why Unsafe Exists

Rust's borrow checker guarantees memory safety at compile time. But some valid
programs cannot be expressed within its rules. The `unsafe` keyword lets you
tell the compiler: "I've verified this is correct -- trust me."

As Ralf Jung (creator of Miri and the Stacked Borrows model) explains:
**unsafe does not turn off the borrow checker.** It unlocks five specific
superpowers, and everything else is still checked normally.

## The Five Unsafe Superpowers

```
+-------------------------------------------+
| Safe Rust (default)                       |
|                                           |
|  Everything checked by the compiler.      |
|  Memory safety guaranteed.                |
|                                           |
|  +--------------------------------------+ |
|  | unsafe { ... }                       | |
|  |                                      | |
|  |  1. Dereference raw pointers         | |
|  |  2. Call unsafe functions             | |
|  |  3. Implement unsafe traits           | |
|  |  4. Access mutable static variables   | |
|  |  5. Access fields of unions           | |
|  +--------------------------------------+ |
|                                           |
|  Everything OUTSIDE the unsafe block      |
|  is still fully checked.                  |
+-------------------------------------------+
```

That's it. Five things. Unsafe does not let you:
- Ignore the borrow checker on references
- Create dangling references
- Have data races (those are still UB)

## Raw Pointers: `*const T` and `*mut T`

References (`&T`, `&mut T`) are guaranteed valid by the compiler. Raw pointers
have no such guarantee -- they're like C pointers.

```
let x = 42;
let r: &i32 = &x;           // safe reference (compiler checks validity)
let p: *const i32 = &x;     // raw pointer (creating is SAFE)

// Dereferencing a raw pointer requires unsafe:
unsafe {
    let val = *p;            // reading through raw pointer
}
```

**Creating** a raw pointer is always safe. **Dereferencing** it requires unsafe
because the compiler can't guarantee it points to valid memory.

```
Memory layout:

Stack:
  x: [42]  <-- address 0x1000
  r: [0x1000]  (reference -- compiler guarantees valid)
  p: [0x1000]  (raw pointer -- no compiler guarantee)

Both point to the same place, but the compiler trusts r and not p.
```

## Building Safe Abstractions on Unsafe Foundations

The key pattern in Rust: **use unsafe internally, expose a safe API.**

```
+---------------------------+
|  Safe API (public)        |  <-- users call this
|  fn push(&mut self, val)  |
|  fn pop(&mut self) -> T   |
|                           |
|  +----------------------+ |
|  | unsafe internals     | |  <-- hidden from users
|  | raw pointer math     | |
|  | manual memory mgmt   | |
|  +----------------------+ |
+---------------------------+
```

`Vec<T>`, `Box<T>`, `String`, `HashMap` -- all use unsafe internally but
expose safe APIs. The unsafe code is audited carefully, and the safe API
ensures no user can trigger undefined behavior.

## The Stacked Borrows Model (Conceptual)

Ralf Jung's Stacked Borrows model explains what makes unsafe code valid or
invalid. The key idea: every memory location has a **borrow stack** that
tracks which pointers are allowed to access it.

```
let mut x = 42;
let p1 = &mut x as *mut i32;  // p1 on the stack
let r = &mut x;                // r pushes on top, invalidates p1
*r = 10;                       // OK: r is on top
// unsafe { *p1 = 20; }       // UB! p1 was invalidated when r was created
```

The borrow stack (simplified):
```
  After p1 created:     After r created:
  +--------+            +--------+
  |   p1   |            |   r    |  <-- top (active)
  +--------+            +--------+
  |  (own) |            |   p1   |  <-- invalidated
  +--------+            +--------+
                        |  (own) |
                        +--------+
```

Miri (the Rust interpreter) implements Stacked Borrows to detect UB in unsafe
code at runtime. Always test unsafe code with `cargo miri`.

## FFI: Calling Between Rust and C

Foreign Function Interface lets Rust call C functions and vice versa.

```rust
// Rust function with C calling convention:
extern "C" fn add(a: i32, b: i32) -> i32 {
    a + b
}

// C-compatible struct layout:
#[repr(C)]
struct Point {
    x: f64,
    y: f64,
}
```

`#[repr(C)]` guarantees the struct has the same memory layout as C would use.
Without it, Rust is free to reorder fields for efficiency.

## Pin and Unpin

`Pin<P>` is a wrapper that prevents moving the value that `P` points to.
This is needed for:
- **Self-referential structs**: a struct with a field pointing to another field
- **Async/await**: futures often contain self-references

```
Without Pin:
  struct SelfRef {
      data: String,
      ptr: *const String,  // points to data field
  }

  If SelfRef is moved, ptr still points to the OLD location!

  Before move:                After move:
  +----------+               +----------+
  | data: "x"|               | data: "x"|  <-- NEW location
  | ptr: ----+--+            | ptr: ----+--+
  +----------+  |            +----------+  |
                |                          |
                v                          v
           old location               old location (DANGLING!)
```

`Pin<Box<SelfRef>>` guarantees the SelfRef won't be moved, so internal
pointers stay valid.

Most types implement `Unpin`, which means they're safe to move even when
pinned. Only types with self-references need to be `!Unpin`.

## Testing Unsafe Code

Always use these tools:
- `cargo miri` -- interprets your code and detects UB (use of invalid pointers,
  data races, Stacked Borrows violations)
- `cargo test` -- regular tests still catch logic bugs
- Keep unsafe blocks as small as possible
- Document why each unsafe block is correct

## References

- Ralf Jung: "Stacked Borrows" paper and blog posts
- Jon Gjengset: *Rust for Rustaceans*, Chapter 9 (Unsafe Rust)
- The Rustonomicon: https://doc.rust-lang.org/nomicon/

## Exercises

| Exercise | Binary | What you'll build |
|----------|--------|-------------------|
| `raw_pointers.rs` | `ex-raw-pointers` | Safe wrappers around raw pointer operations |
| `unsafe_abstractions.rs` | `ex-unsafe-abstractions` | A simple Box reimplementation |
| `ffi_basics.rs` | `ex-ffi-basics` | C calling conventions and #[repr(C)] |
| `pin_basics.rs` | `ex-pin-basics` | Pin concepts and basic usage |

Run an exercise:
```bash
cargo run --bin ex-raw-pointers -p kata-30-memory-model-unsafe-rust
```

Run the solution:
```bash
cargo run --bin sol-raw-pointers -p kata-30-memory-model-unsafe-rust
```
