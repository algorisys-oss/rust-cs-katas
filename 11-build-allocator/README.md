# Module 11: Build Your Own Memory Allocator

## Why Custom Allocators?

Every time you call `Box::new()` or `Vec::push()`, Rust asks the **global allocator** (usually
`malloc` from the C library) for memory. `malloc` is a general-purpose allocator -- it handles
allocations of any size, in any order, from any thread. That generality has a cost: bookkeeping
overhead, potential fragmentation, and lock contention.

If you *know your allocation pattern*, you can beat `malloc`. That's what custom allocators are for.

| Pattern | Best allocator | Why it wins |
|---------|---------------|-------------|
| Many small allocations freed all at once | Arena (bump) | Zero per-object overhead, O(1) alloc |
| Many same-sized objects | Pool | O(1) alloc and free, no fragmentation |
| Temporary scratch space, LIFO usage | Stack | O(1) alloc, bulk free to marker |

Games, web servers, compilers, and databases all use custom allocators for their hot paths.

---

## Introducing `unsafe` Rust

A production allocator works with raw memory -- raw pointers, manual layout calculations, and no
compiler-checked lifetimes. This is the domain of `unsafe` Rust. Before we touch raw pointers,
let's understand what `unsafe` actually means.

We follow Ralf Jung's guidance here (creator of Miri and the Stacked Borrows model for Rust's
memory model). His core insight:

> `unsafe` does not mean "danger" or "turn off the rules." It means:
> **"I, the programmer, am guaranteeing invariants the compiler cannot check."**

### What `unsafe` unlocks (and nothing more)

An `unsafe` block lets you do exactly five things you can't do in safe Rust:

1. **Dereference raw pointers** (`*const T`, `*mut T`)
2. **Call `unsafe` functions** (including FFI / `extern "C"` functions)
3. **Implement `unsafe` traits** (like `Send`, `Sync`, `GlobalAlloc`)
4. **Access mutable static variables**
5. **Access fields of `union`s**

That's it. `unsafe` does NOT:

- Turn off the borrow checker
- Turn off the type system
- Let you cast between arbitrary types
- Make data races "allowed"

The rest of Rust's rules still apply inside `unsafe` blocks.

### The unsafe contract

Ralf Jung's key principle: **the safety of `unsafe` code must be provable by local reasoning**.
This means:

- An `unsafe` block should be **as small as possible** -- just the one operation that needs it
- The surrounding safe code provides the *proof* that the unsafe operation is valid
- Anyone reading the code should be able to verify correctness by looking at the module alone

```
Good:                                   Bad:
                                        
fn get(&self, i: usize) -> &T {        unsafe fn do_everything() {
    assert!(i < self.len);                  // 200 lines of code
    // SAFETY: we just bounds-checked i     // who knows what's safe?
    unsafe { &*self.ptr.add(i) }        }
}
```

### Raw pointers: `*const T` and `*mut T`

Raw pointers are like C pointers. You can create them in safe code, but you need `unsafe` to
*dereference* them (read/write through them):

```rust
let x: i32 = 42;
let ptr: *const i32 = &x;       // creating a raw pointer: safe
let val = unsafe { *ptr };       // dereferencing: unsafe (you promise ptr is valid)
```

### Our approach in this module

For this module, we build allocators using `Vec<u8>` as backing storage and return **offsets**
(indices) instead of raw pointers. This keeps everything in safe Rust while teaching the core
allocator algorithms. A production allocator would replace `Vec<u8>` with a raw memory block
(from `std::alloc::alloc`) and return `*mut u8` pointers -- that's Module 30 (Unsafe Rust).

---

## Allocator 1: Arena (Bump) Allocator

The simplest possible allocator. Idea: grab a big block of memory. "Allocating" just moves a
pointer forward. "Freeing" means resetting the entire arena at once.

```
Arena memory (capacity = 32 bytes):

  alloc(4, align=4):
  +----+----------------------------+
  |AAAA|         (free)             |
  +----+----------------------------+
  ^    ^
  0    offset=4

  alloc(8, align=8):
  +----+----+--------+---------------+
  |AAAA|pad |BBBBBBBB|   (free)     |
  +----+----+--------+---------------+
  ^         ^        ^
  0         8        offset=16
            (aligned to 8)

  alloc(4, align=4):
  +----+----+--------+----+----------+
  |AAAA|pad |BBBBBBBB|CCCC| (free)  |
  +----+----+--------+----+----------+
  ^                        ^
  0                        offset=20

  reset():
  +----------------------------------+
  |            (all free)            |
  +----------------------------------+
  ^
  offset=0   (everything "freed" at once)
```

### Alignment

CPUs read memory in aligned chunks. A `u32` (4 bytes) should start at an address divisible by 4.
A `u64` (8 bytes) should start at an address divisible by 8. Reading misaligned data is either
slow (x86) or crashes (ARM).

To align an offset to alignment `a`, round up to the next multiple of `a`:

```
aligned = (offset + a - 1) & !(a - 1)
```

This bit trick works because alignment is always a power of 2.

Example: offset=5, align=4:
```
  (5 + 4 - 1) & !(4 - 1)
= 8 & !3
= 8 & 0b...11111100
= 8                          (next multiple of 4 after 5)
```

### Trade-offs

- **Pros:** O(1) allocation (just a pointer bump + alignment). No per-object bookkeeping. No
  fragmentation. Cache-friendly (allocations are contiguous).
- **Cons:** Cannot free individual objects. Must free everything or nothing.
- **Use cases:** Per-frame game allocations, HTTP request handling, compiler/parser scratch space.

---

## Allocator 2: Pool Allocator

Pre-allocate N blocks of the same size. Maintain a free list of available blocks. Allocating pops
from the free list; freeing pushes back to it. Both O(1).

```
Pool (block_size=16, num_blocks=4):

  Initial state -- all blocks free:
  +--------+--------+--------+--------+
  | blk 0  | blk 1  | blk 2  | blk 3 |
  +--------+--------+--------+--------+
  free_list: [0, 1, 2, 3]

  alloc() -> 3, alloc() -> 2:
  +--------+--------+--------+--------+
  | blk 0  | blk 1  | IN USE | IN USE |
  +--------+--------+--------+--------+
  free_list: [0, 1]

  free(3):
  +--------+--------+--------+--------+
  | blk 0  | blk 1  | IN USE | blk 3 |
  +--------+--------+--------+--------+
  free_list: [0, 1, 3]
```

In a production pool allocator, the free list is stored *inside* the free blocks themselves.
Since free blocks aren't being used for anything, you can stash a "next free" pointer right in
the block's memory. This means the free list costs zero extra memory.

### Trade-offs

- **Pros:** O(1) alloc and free. Zero fragmentation (all blocks same size). Excellent cache
  locality.
- **Cons:** All allocations must be the same size. Must decide max count upfront.
- **Use cases:** Particles in a game engine, network connection objects, ECS entities,
  database page buffers.

---

## Allocator 3: Stack Allocator

Like the arena but supports partial freeing -- in LIFO (last-in, first-out) order. You can
save a "marker" (snapshot of the current offset), then later free everything allocated after
that marker.

```
Stack allocator (capacity = 64):

  alloc(8) -> 0:
  +--------+-------------------------------------------------------+
  |AAAAAAAA|                    (free)                              |
  +--------+-------------------------------------------------------+
  ^        ^
  0        offset=8

  save_marker() -> 8:
  (marker saved: we can roll back to offset=8 later)

  alloc(16) -> 8, alloc(4) -> 24:
  +--------+----------------+----+---------------------------------+
  |AAAAAAAA|BBBBBBBBBBBBBBBB|CCCC|           (free)                |
  +--------+----------------+----+---------------------------------+
  ^        ^                     ^
  0        marker=8              offset=28

  free_to_marker(8):
  +--------+-------------------------------------------------------+
  |AAAAAAAA|                    (free)                              |
  +--------+-------------------------------------------------------+
  ^        ^
  0        offset=8   (B and C are freed, A survives)
```

### Trade-offs

- **Pros:** O(1) alloc and free. Can partially free (unlike arena). No per-object overhead.
- **Cons:** Must free in LIFO order (can't free B without also freeing C).
- **Use cases:** Function-scoped scratch memory, recursive algorithms, scene graph traversal,
  temporary computation buffers.

---

## `std::alloc::Layout`

Rust represents memory requirements with `std::alloc::Layout`, which bundles a **size** and
an **alignment**:

```rust
use std::alloc::Layout;

let layout = Layout::new::<u64>();
// layout.size()  == 8
// layout.align() == 8

let layout = Layout::from_size_align(24, 8).unwrap();
// 24 bytes, aligned to 8-byte boundary
```

Our exercises use separate `size` and `align` parameters to make alignment handling explicit.
In production code, you'd use `Layout` directly.

---

## Key Takeaways

1. **Know your pattern, beat malloc.** General-purpose allocators sacrifice speed for flexibility.
   If your usage pattern is constrained, a specialized allocator wins.

2. **`unsafe` is a contract, not a free pass.** It means "I guarantee correctness here."
   Keep unsafe blocks tiny, document invariants, and prove safety by local reasoning (Ralf Jung).

3. **Alignment matters.** CPUs want data at addresses that are multiples of the data's size.
   Every allocator must handle alignment.

4. **These allocators compose.** Real systems layer them: a pool of arenas, a stack allocator
   backed by a pool, etc.

---

## Exercises

| Exercise | What you build | Key concept |
|----------|---------------|-------------|
| `arena.rs` | Bump allocator with alignment | O(1) alloc, bulk free, alignment math |
| `pool.rs` | Fixed-size block pool | Free list, O(1) alloc/free |
| `stack_alloc.rs` | LIFO stack allocator | Markers, partial rollback |

Run exercises:
```bash
cargo run --bin ex-arena -p kata-11-build-allocator
cargo run --bin ex-pool -p kata-11-build-allocator
cargo run --bin ex-stack-alloc -p kata-11-build-allocator
```

Check against solutions:
```bash
cargo run --bin sol-arena -p kata-11-build-allocator
cargo run --bin sol-pool -p kata-11-build-allocator
cargo run --bin sol-stack-alloc -p kata-11-build-allocator
```
