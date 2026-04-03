# Module 08: Heap, Box, and Smart Pointers

## Why This Module Matters

So far, every value you have created lives on the **stack** -- a fast, automatic,
fixed-size region of memory. But some data cannot live on the stack: data whose
size is not known at compile time, data that is too large to copy around, or data
that multiple parts of your program need to share. For these cases, Rust gives
you the **heap** and a family of **smart pointers** that manage heap memory safely.

This module is where Rust's ownership system truly shines. In C, you call
`malloc` and `free` and pray you got it right. In Rust, smart pointers enforce
correct memory management at compile time (or, in the case of RefCell, at
runtime). No leaks. No double frees. No dangling pointers.

> **Reference**: This module follows the pedagogical approach of Steve Klabnik
> and Carol Nichols in *The Rust Programming Language* (Chapters 15 and 4),
> and draws on Jon Gjengset's *Crust of Rust* deep dives on smart pointers
> for the more advanced mental models.

---

## Stack vs Heap Revisited

You met the stack and heap in Module 00. Here is the essential distinction:

```
STACK                               HEAP
-----                               ----
- Automatic allocation/dealloc      - Manual allocation (but Rust automates dealloc)
- Very fast (just move stack ptr)   - Slower (OS must find free block)
- Fixed size (known at compile)     - Flexible size (determined at runtime)
- LIFO order (last in, first out)   - Any order (random access via pointer)
- Local variables, function args    - Large data, dynamic data, shared data
```

**Key insight**: The stack stores *pointers to* heap data. The pointer itself
(8 bytes on 64-bit) lives on the stack. The data it points to lives on the heap.

---

## Box<T> -- The Simplest Smart Pointer

`Box<T>` is the most basic smart pointer. It does exactly one thing: allocates a
value of type `T` on the heap and gives you an owning pointer to it.

### How it works

```
Stack                    Heap
+----------+             +-------+
| Box<i32> | ---------> |  42   |
| (8 bytes |             +-------+
|  pointer)|
+----------+
```

```rust
let x: i32 = 42;          // 42 lives on the stack
let b: Box<i32> = Box::new(42);  // 42 lives on the heap, b is a pointer on the stack
```

### What makes it "smart"?

A raw pointer (like `*const T` in Rust or `int*` in C) is dumb -- it is just an
address. A smart pointer is a struct that *acts like* a pointer but also *owns*
the data and *manages its lifetime*:

1. **Owns the data**: When `b` goes out of scope, the heap memory is freed. No
   manual `free()` needed.
2. **Implements `Deref`**: You can use `*b` to get the value, and `&*b` or just
   `&b` in many contexts to get a reference. The compiler automatically
   dereferences Box for you.
3. **Implements `Drop`**: The `Drop` trait is Rust's destructor. When the Box is
   dropped, it deallocates the heap memory.

### When to use Box

1. **Recursive types**: A type that contains itself has infinite size. Box gives
   it a fixed size (one pointer).

   ```rust
   // This won't compile -- infinite size!
   // enum List { Cons(i32, List), Nil }

   // This works -- Box has a known size (8 bytes)
   enum List { Cons(i32, Box<List>), Nil }
   ```

2. **Large data**: Moving a `[u8; 1_000_000]` copies a million bytes. Moving a
   `Box<[u8; 1_000_000]>` copies 8 bytes (the pointer).

3. **Trait objects**: `Box<dyn SomeTrait>` lets you store any type that
   implements `SomeTrait`, with dynamic dispatch.

### Deref and DerefMut

Box implements the `Deref` trait, which means the compiler can automatically
convert `&Box<T>` to `&T`. This is called **deref coercion**:

```rust
let b = Box::new(String::from("hello"));
let len = b.len();  // Works! Compiler converts &Box<String> -> &String -> &str
```

---

## Vec<T> Internals

You have been using `Vec<T>` since Module 02. Now let us look under the hood.

A `Vec<T>` is three values stored on the stack that manage a buffer on the heap:

```
Stack                         Heap
+------------------+          +---+---+---+---+---+---+---+---+
| ptr: *mut T      | ------> | 1 | 2 | 3 | 4 |   |   |   |   |
| len: usize  (4)  |          +---+---+---+---+---+---+---+---+
| cap: usize  (8)  |          |<--- len --->|  |<-- unused -->|
+------------------+          |<----------- capacity -------->|
```

- **ptr**: pointer to the first element on the heap
- **len**: how many elements are currently stored
- **cap**: how many elements the buffer can hold before reallocation

### Growth strategy

When you `push` and `len == cap`, Vec:
1. Allocates a new buffer with **double** the capacity
2. Copies all elements to the new buffer
3. Frees the old buffer
4. Updates ptr and cap

This doubling gives **amortized O(1)** push performance. Most pushes are O(1)
(just write and increment len). Occasionally one is O(n) (copy everything), but
averaged over n pushes, each push costs O(1).

### Vec vs Box

| | Box<T> | Vec<T> |
|---|--------|--------|
| Stores | Single value | Dynamic array of values |
| Size on stack | 8 bytes (pointer) | 24 bytes (ptr + len + cap) |
| Heap layout | Just the value | Contiguous buffer |
| Growth | N/A (fixed) | Doubles capacity |

---

## Rc<T> -- Reference Counted

Sometimes you need **multiple owners** of the same data. Rust's ownership rules
say each value has exactly one owner. `Rc<T>` (Reference Counted) relaxes this
for single-threaded code.

### How it works

```
Stack                    Heap
+-----------+            +-------------------+
| Rc (ptr)  | ------+--> | strong_count: 2   |
+-----------+       |    | weak_count:   0   |
                    |    | value: "hello"    |
+-----------+       |    +-------------------+
| Rc (ptr)  | ------+
+-----------+
```

- `Rc::new(value)` allocates on the heap with a reference count of 1
- `Rc::clone(&rc)` increments the count and returns a new Rc pointing to the
  same data. This is **cheap** -- it does NOT clone the data, just bumps a counter.
- When an Rc is dropped, the count decrements. When it hits 0, the data is freed.

```rust
use std::rc::Rc;

let a = Rc::new(String::from("shared"));
let b = Rc::clone(&a);  // count: 2
let c = Rc::clone(&a);  // count: 3

println!("{}", Rc::strong_count(&a));  // 3
drop(c);                               // count: 2
drop(b);                               // count: 1
drop(a);                               // count: 0, memory freed
```

### Important limitations

- **Read-only**: Rc gives you shared (`&T`) access only. You cannot get `&mut T`
  from an Rc. (Use `Rc<RefCell<T>>` for that -- see below.)
- **NOT thread-safe**: The reference count is a plain integer, not an atomic.
  Incrementing from two threads would be a data race. Use `Arc<T>` for threads.

---

## Arc<T> -- Atomically Reference Counted

`Arc<T>` is identical to `Rc<T>` except the reference count uses **atomic
operations** (hardware-level thread-safe increments/decrements).

```rust
use std::sync::Arc;
use std::thread;

let data = Arc::new(vec![1, 2, 3]);

let handles: Vec<_> = (0..3).map(|_| {
    let data = Arc::clone(&data);
    thread::spawn(move || {
        println!("{:?}", data);
    })
}).collect();

for h in handles { h.join().unwrap(); }
```

### Rc vs Arc

| | Rc<T> | Arc<T> |
|---|-------|--------|
| Thread-safe | No | Yes |
| Performance | Faster (plain increment) | Slightly slower (atomic ops) |
| Use when | Single thread, shared ownership | Multi-thread, shared ownership |

**Rule of thumb**: Use `Rc` unless you need threads, then use `Arc`. The compiler
will tell you if you get it wrong -- Rc does not implement `Send`.

---

## RefCell<T> -- Interior Mutability

### The problem

Rust's borrow rules are enforced at compile time: either one `&mut T` or many
`&T`, never both. But sometimes you have a design where you *know* the borrows
are safe, but the compiler cannot prove it. `RefCell<T>` moves borrow checking
from compile time to **runtime**.

### How it works

```rust
use std::cell::RefCell;

let cell = RefCell::new(42);

{
    let r = cell.borrow();     // Like &T -- shared borrow
    println!("{}", *r);        // 42
}  // r is dropped, borrow released

{
    let mut w = cell.borrow_mut();  // Like &mut T -- exclusive borrow
    *w += 1;
}  // w is dropped, borrow released

println!("{}", cell.borrow());  // 43
```

- `.borrow()` returns `Ref<T>` (shared reference wrapper). Multiple allowed.
- `.borrow_mut()` returns `RefMut<T>` (exclusive reference wrapper). Only one allowed.
- **Panics at runtime** if you violate the rules (e.g., borrow_mut while
  borrowed). This is a tradeoff: you lose compile-time safety but gain flexibility.

### The Rc<RefCell<T>> Pattern

The most common use of RefCell is combined with Rc for **shared mutable data**:

```
Stack                     Heap
+-----------+             +-------------------+
| Rc (ptr)  | ------+---> | strong_count: 2   |
+-----------+       |     | RefCell<T>        |
                    |     |   borrow_state    |
+-----------+       |     |   value: T        |
| Rc (ptr)  | ------+     +-------------------+
+-----------+

Both Rc pointers can call .borrow_mut() on the RefCell
to mutate the shared value (one at a time, checked at runtime).
```

```rust
use std::rc::Rc;
use std::cell::RefCell;

let shared = Rc::new(RefCell::new(0));
let handle1 = Rc::clone(&shared);
let handle2 = Rc::clone(&shared);

*handle1.borrow_mut() += 10;
*handle2.borrow_mut() += 5;

assert_eq!(*shared.borrow(), 15);
```

---

## The Drop Trait -- Rust's Destructor

The `Drop` trait defines what happens when a value goes out of scope. This is
Rust's version of C++ destructors, but guaranteed to run (no exceptions to
swallow it).

```rust
struct FileHandle {
    name: String,
}

impl Drop for FileHandle {
    fn drop(&mut self) {
        println!("Closing file: {}", self.name);
        // In real code: close the file descriptor here
    }
}

{
    let f = FileHandle { name: String::from("data.txt") };
    // ... use f ...
}  // f.drop() is called automatically here
```

This is the **RAII pattern** (Resource Acquisition Is Initialization):
- Acquire a resource (file, socket, lock, memory) in the constructor
- Release it in the destructor (Drop)
- The compiler guarantees Drop runs when the owner goes out of scope

Smart pointers use Drop:
- `Box<T>`: Drop deallocates the heap memory
- `Vec<T>`: Drop deallocates the buffer (and drops each element)
- `Rc<T>`: Drop decrements the count; frees memory when count hits 0
- `Arc<T>`: Drop atomically decrements; frees when count hits 0

---

## Summary Table

| Smart Pointer | Heap? | Ownership | Mutability | Thread-safe? | Use case |
|---------------|-------|-----------|------------|-------------|----------|
| `Box<T>` | Yes | Single owner | Via `&mut Box<T>` | Yes (if T: Send) | Recursive types, large data, trait objects |
| `Vec<T>` | Yes | Single owner | Via `&mut Vec<T>` | Yes (if T: Send) | Dynamic arrays |
| `Rc<T>` | Yes | Multiple owners | Read-only | No | Shared data, graphs, trees |
| `Arc<T>` | Yes | Multiple owners | Read-only | Yes | Shared data across threads |
| `RefCell<T>` | No* | Single owner | Runtime-checked `&mut` | No | Interior mutability |
| `Rc<RefCell<T>>` | Yes | Multiple owners | Runtime-checked `&mut` | No | Shared mutable data |

*RefCell itself does not allocate on the heap, but is usually wrapped in Rc which does.

---

## Exercises

1. **box_basics** -- Create and use Box, build a recursive linked list
2. **vec_internals** -- Implement a simplified Vec wrapper to understand the API
3. **rc_arc** -- Work with Rc for shared ownership and build a shared tree
4. **refcell** -- Use Rc<RefCell<T>> for shared mutable state

Run exercises:
```bash
cargo run --bin ex-box-basics -p kata-08-heap-box-smart-pointers
cargo run --bin ex-vec-internals -p kata-08-heap-box-smart-pointers
cargo run --bin ex-rc-arc -p kata-08-heap-box-smart-pointers
cargo run --bin ex-refcell -p kata-08-heap-box-smart-pointers
```

Check solutions:
```bash
cargo run --bin sol-box-basics -p kata-08-heap-box-smart-pointers
cargo run --bin sol-vec-internals -p kata-08-heap-box-smart-pointers
cargo run --bin sol-rc-arc -p kata-08-heap-box-smart-pointers
cargo run --bin sol-refcell -p kata-08-heap-box-smart-pointers
```
