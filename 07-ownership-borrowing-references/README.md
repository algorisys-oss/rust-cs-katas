# Module 07: Ownership, Borrowing & References

> *"Ownership is Rust's most unique feature, and it enables Rust to make memory
> safety guarantees without needing a garbage collector."*
> -- Steve Klabnik & Carol Nichols, *The Rust Programming Language*

This is the **single most important module** in the entire curriculum.
Everything that makes Rust *Rust* flows from the ideas in this module.
Every module after this one builds on ownership. Take your time here.

---

## Table of Contents

1. [The Problem Ownership Solves](#the-problem-ownership-solves)
2. [Ownership from First Principles](#ownership-from-first-principles)
3. [The Copy Trait vs Move](#the-copy-trait-vs-move)
4. [Clone: Explicit Deep Copy](#clone-explicit-deep-copy)
5. [Borrowing from First Principles](#borrowing-from-first-principles)
6. [The Borrowing Rules](#the-borrowing-rules)
7. [Slices: Borrowed Views](#slices-borrowed-views)
8. [String vs &str](#string-vs-str)
9. [Lifetimes Introduction](#lifetimes-introduction)
10. [Exercises](#exercises)

---

## The Problem Ownership Solves

In C, you manage memory yourself:

```c
char *s = malloc(64);       // YOU allocate
strcpy(s, "hello");
char *t = s;                // Two pointers to same memory!
free(s);                    // YOU free
printf("%s", t);            // BUG: use-after-free! t is now dangling
```

In garbage-collected languages (Python, Java, Go), a runtime tracks references
and frees memory for you. This is safe but costs performance (GC pauses,
unpredictable latency).

Rust takes a **third path**: the compiler enforces memory safety rules at
compile time. No runtime cost. No GC. No use-after-free. No double-free. No
data races. The mechanism that makes this possible is **ownership**.

---

## Ownership from First Principles

Three rules. Memorize them.

```
 RULE 1: Every value in Rust has exactly ONE owner.
 RULE 2: When the owner goes out of scope, the value is dropped (freed).
 RULE 3: Assignment MOVES ownership (for heap types) -- the old variable
         becomes invalid.
```

### What "ownership" means in memory

A `String` in Rust is a struct that lives on the **stack**. It contains three
fields: a pointer to heap-allocated bytes, a length, and a capacity. The actual
character data lives on the **heap**.

```
  Stack                          Heap
  +-----------+                  +---+---+---+---+---+
  | s1        |                  | h | e | l | l | o |
  +-----------+                  +---+---+---+---+---+
  | ptr  -----+---------------->  (5 bytes of UTF-8)
  | len  = 5  |
  | cap  = 5  |
  +-----------+
```

`s1` *owns* the heap data. There is exactly one owner.

### What happens on MOVE

```rust
let s1 = String::from("hello");
let s2 = s1;  // MOVE: ownership transfers from s1 to s2
// println!("{}", s1);  // COMPILE ERROR: s1 is no longer valid!
```

After the move:

```
  Stack                          Heap
  +-----------+                  +---+---+---+---+---+
  | s1        |                  | h | e | l | l | o |
  +-----------+                  +---+---+---+---+---+
  | ptr  --X  |    (invalid)     ^
  | len  = 5  |                  |
  | cap  = 5  |                  |
  +-----------+                  |
                                 |
  +-----------+                  |
  | s2        |                  |
  +-----------+                  |
  | ptr  -----+-----------------+
  | len  = 5  |
  | cap  = 5  |
  +-----------+
```

The stack data is copied (ptr, len, cap), but the **heap data is NOT copied**.
`s1` is *invalidated* -- the compiler will refuse to let you use it. This is
**not** like C, where both pointers would be valid (and dangerous). This is
**not** like Java, where both references would share the object (with GC
tracking them). Rust's move is a compile-time transfer of responsibility.

**Why?** Because if both `s1` and `s2` were valid, when they go out of scope
Rust would try to free the same heap memory twice -- a **double free** bug.
Move semantics prevent this entirely.

### What happens when the owner goes out of scope

```rust
{
    let s = String::from("hello");  // s owns the heap data
    // ... use s ...
}   // s goes out of scope here. Rust calls `drop(s)`, which frees the heap.
```

This is deterministic -- you know *exactly* when memory is freed. No GC pauses.
No manual `free()` calls. The compiler inserts the cleanup for you. This is
similar to C++'s RAII pattern, but enforced by the type system.

---

## The Copy Trait vs Move

Not all types are moved. Types that live **entirely on the stack** and have a
known, fixed size implement the `Copy` trait. For these types, assignment makes
a bitwise copy -- the original remains valid.

```rust
let x: i32 = 42;
let y = x;      // COPY (not move) -- x is still valid!
println!("x = {}, y = {}", x, y);  // Both work fine
```

Types that implement `Copy`:
- All integer types: `i8`, `i16`, `i32`, `i64`, `i128`, `isize`
- All unsigned types: `u8`, `u16`, `u32`, `u64`, `u128`, `usize`
- Floating point: `f32`, `f64`
- `bool`, `char`
- Tuples of Copy types: `(i32, f64)` is Copy, but `(i32, String)` is NOT
- References `&T` are Copy (they are just a pointer on the stack)

Types that are **NOT** Copy (they are moved):
- `String` (owns heap data)
- `Vec<T>` (owns heap data)
- `Box<T>` (owns heap data)
- Any struct containing a non-Copy field

**The rule of thumb**: if dropping the value would free resources (heap memory,
file handles, network sockets), it CANNOT be Copy. Copying it would create two
owners of the same resource.

---

## Clone: Explicit Deep Copy

When you need a true independent copy of heap data, use `.clone()`:

```rust
let s1 = String::from("hello");
let s2 = s1.clone();  // Deep copy: new heap allocation with same bytes
println!("s1 = {}, s2 = {}", s1, s2);  // Both valid!
```

After clone:

```
  Stack                          Heap
  +-----------+                  +---+---+---+---+---+
  | s1        |                  | h | e | l | l | o |   (allocation 1)
  +-----------+                  +---+---+---+---+---+
  | ptr  -----+---------------->
  | len  = 5  |
  | cap  = 5  |
  +-----------+

  +-----------+                  +---+---+---+---+---+
  | s2        |                  | h | e | l | l | o |   (allocation 2)
  +-----------+                  +---+---+---+---+---+
  | ptr  -----+---------------->
  | len  = 5  |
  | cap  = 5  |
  +-----------+
```

Two completely independent Strings. Two heap allocations. Modifying one does
not affect the other. This is an explicit, visible cost -- Rust never does deep
copies implicitly.

---

## Borrowing from First Principles

Ownership is powerful but inconvenient if every function call moves the value:

```rust
fn calculate_length(s: String) -> usize {
    s.len()
}  // s is dropped here!

let s = String::from("hello");
let len = calculate_length(s);
// println!("{}", s);  // ERROR: s was moved into calculate_length!
```

We had to give up `s` just to measure its length. That is annoying. The
solution is **borrowing**: creating a **reference** to a value without taking
ownership.

```rust
fn calculate_length(s: &String) -> usize {  // s is a reference
    s.len()
}  // s (the reference) goes out of scope, but it doesn't own the data,
   // so nothing is dropped.

let s = String::from("hello");
let len = calculate_length(&s);  // &s creates a reference -- we LEND s
println!("{} has length {}", s, len);  // s is still valid!
```

A reference is like a pointer, but with compile-time guarantees:
- It is always valid (no dangling references)
- It follows borrowing rules (see below)

```
  Stack                           Heap
  +-----------+                   +---+---+---+---+---+
  | s         |                   | h | e | l | l | o |
  +-----------+                   +---+---+---+---+---+
  | ptr  -----+----------------->
  | len  = 5  |        ^
  | cap  = 5  |        |
  +-----------+        |
                       |
  +-----------+        |
  | &s        |        |
  +-----------+        |
  | ptr  -----+--------+  (points to s, not to the heap data directly)
  +-----------+
```

### Shared references: `&T`

A shared reference (`&T`) lets you **read** the value but **not modify** it.
You can have **many** shared references at the same time:

```rust
let s = String::from("hello");
let r1 = &s;  // OK
let r2 = &s;  // OK -- multiple shared references are fine
let r3 = &s;  // OK
println!("{}, {}, {}", r1, r2, r3);
```

```
  +------+
  | r1 --+--->+
  +------+    |
  +------+    |    +-----------+     +---+---+---+---+---+
  | r2 --+--->+--->| s (owner) |---->| h | e | l | l | o |
  +------+    |    +-----------+     +---+---+---+---+---+
  +------+    |
  | r3 --+--->+
  +------+
```

### Mutable references: `&mut T`

A mutable reference (`&mut T`) lets you **read and modify** the value. But you
can have **only one** at a time, and **no shared references** can exist
simultaneously:

```rust
let mut s = String::from("hello");
let r = &mut s;       // OK: one mutable reference
r.push_str(" world"); // Can modify through r
println!("{}", r);    // "hello world"
// Note: cannot use `s` directly while r is active
```

```
  +--------+         +-----------+     +---+---+---+---+---+---+
  | r -----+-------->| s (owner) |---->| h | e | l | l | o |...|
  +--------+         +-----------+     +---+---+---+---+---+---+
  (exclusive access)
```

---

## The Borrowing Rules

These two rules are enforced by the **borrow checker** at compile time:

```
 RULE 1: At any given time, you can have EITHER:
           - ONE mutable reference (&mut T)
           OR
           - Any number of shared references (&T)
         ...but NOT both.

 RULE 2: References must always be valid (no dangling references).
```

### Why these rules?

**Rule 1 prevents data races.** A data race occurs when:
1. Two or more pointers access the same data at the same time
2. At least one of them is writing
3. There is no synchronization

If you have many `&T`, everyone is reading -- no conflict. If you have one
`&mut T`, only one entity can read or write -- no conflict. The problematic
case (multiple accessors with at least one writer) is impossible.

**Rule 2 prevents use-after-free.** The compiler tracks how long each value
lives and ensures no reference outlives the value it points to.

### Borrow scoping (Non-Lexical Lifetimes)

The borrow checker is smart about when references are *actually used*, not just
when they go out of scope:

```rust
let mut s = String::from("hello");

let r1 = &s;          // -- shared borrow of s starts here
let r2 = &s;          // -- another shared borrow, fine
println!("{}, {}", r1, r2);
                       // -- r1 and r2 are NOT used after this point
                       //    (Non-Lexical Lifetime: their borrow ends here)

let r3 = &mut s;      // -- mutable borrow starts here (OK! r1, r2 done)
r3.push_str(" world");
println!("{}", r3);   // -- r3 is last used here, mutable borrow ends
```

This is called **Non-Lexical Lifetimes (NLL)** -- a reference's borrow ends at
its last use, not at the closing `}`. This was a major ergonomic improvement
added in Rust 2018.

### Dangling references: impossible in Rust

In C, you can return a pointer to a local variable:

```c
char* dangle() {
    char s[] = "hello";
    return s;  // BUG: s is on the stack, freed when function returns
}
```

Rust prevents this at compile time:

```rust
fn dangle() -> &String {      // ERROR: missing lifetime specifier
    let s = String::from("hello");
    &s                         // s is dropped at end of function
}                              // &s would be dangling -- compiler rejects this
```

The fix: return the owned value (move it out):

```rust
fn no_dangle() -> String {
    let s = String::from("hello");
    s  // ownership is moved to the caller -- no dangling reference
}
```

---

## Slices: Borrowed Views

A **slice** is a reference to a contiguous sequence of elements. It does not
own the data -- it borrows it.

### `&[T]` -- array/vector slices

A slice is a **fat pointer**: it stores both a pointer to the data and the
length.

```rust
let v = vec![10, 20, 30, 40, 50];
let slice: &[i32] = &v[1..4];  // borrows elements at index 1, 2, 3
// slice is [20, 30, 40]
```

```
  v (Vec<i32>):
  +-----------+         Heap:  +----+----+----+----+----+
  | ptr  -----+--------------->| 10 | 20 | 30 | 40 | 50 |
  | len  = 5  |                +----+----+----+----+----+
  | cap  = 5  |                       ^
  +-----------+                       |
                                      |
  slice (&[i32]):                     |
  +-----------+                       |
  | ptr  -----+-----------------------+  (points to index 1)
  | len  = 3  |
  +-----------+
```

Because the slice borrows from `v`, you cannot modify `v` while the slice
exists (borrow checker enforces this).

### `&str` -- string slices

A `&str` is a slice of UTF-8 bytes. It works the same way:

```rust
let s = String::from("hello world");
let hello: &str = &s[0..5];   // "hello"
let world: &str = &s[6..11];  // "world"
```

String literals (`"hello"`) are `&'static str` -- they point to bytes baked
into the compiled binary that live for the entire program.

---

## String vs &str

This is one of the most common sources of confusion for Rust beginners. Here is
the complete mental model:

```
 String                              &str
 ------                              ----
 Owned, heap-allocated               Borrowed, immutable view
 Growable (push, push_str, +)        Fixed-size window into existing data
 Like C's malloc'd char*             Like C's const char*
 Has ptr + len + capacity            Has ptr + len (fat pointer)
 Dropped when owner goes out         Does not drop anything (it's a borrow)
   of scope (heap freed)
```

```
  String:                            &str:
  +-----------+     Heap             +-----------+
  | ptr  -----+---->+---+---+---+   | ptr  -----+---> (somewhere: heap,
  | len  = 5  |     | h | e | l |   | len  = 5  |      binary, or stack)
  | cap  = 8  |     | l | o |   |   +-----------+
  +-----------+     +---+---+---+
                    (can grow into
                     unused capacity)
```

### When to use which

```
 Use &str when:                      Use String when:
 - Function parameters (input)       - You need to own the data
 - You only need to read             - You need to modify the string
 - You want maximum flexibility      - You need to return a new string
   (accepts both String and &str)    - Storing in a struct that owns its data
```

**Key pattern**: write functions that take `&str` parameters. Callers with a
`String` can pass `&my_string` (which auto-derefs to `&str`). Callers with a
`&str` can pass it directly. Maximum flexibility.

```rust
// Good: accepts both String (via &) and &str
fn greet(name: &str) -> String {
    format!("Hello, {}!", name)
}

let owned = String::from("Alice");
let borrowed: &str = "Bob";

greet(&owned);    // &String coerces to &str
greet(borrowed);  // &str passed directly
```

---

## Lifetimes Introduction

Every reference in Rust has a **lifetime** -- the scope for which that
reference is valid. Most of the time, lifetimes are inferred by the compiler,
just like types. But sometimes the compiler needs your help.

### When the compiler can infer lifetimes

```rust
fn first_char(s: &str) -> char {
    s.chars().next().unwrap()
}
```

The compiler knows the input `&str` and the output `char` are unrelated (char
is owned, not a reference), so no lifetime annotation is needed.

### When you must annotate

When a function returns a reference, the compiler needs to know: *which input
does this reference borrow from?*

```rust
// This won't compile without lifetime annotations:
fn longer(a: &str, b: &str) -> &str {  // ERROR: which input is it from?
    if a.len() >= b.len() { a } else { b }
}
```

The compiler cannot determine if the returned `&str` comes from `a` or `b`
(it depends on runtime values). You must tell it:

```rust
fn longer<'a>(a: &'a str, b: &'a str) -> &'a str {
    if a.len() >= b.len() { a } else { b }
}
```

**What `'a` means**: "the returned reference will be valid for at least as long
as *both* `a` and `b` are valid." In practice, `'a` becomes the *shorter* of
the two input lifetimes.

```
  {
      let string1 = String::from("long string");     // ----+-- 'a starts
      let result;                                     //     |
      {                                               //     |
          let string2 = String::from("hi");           // -+-- 'b starts
          result = longer(&string1, &string2);        //  |
          println!("{}", result);                      //  |   OK: 'b alive
      }                                               // -+-- 'b ends
      // println!("{}", result);                       //     ERROR if uncommented:
      //   result might reference string2, which is gone     |
  }                                                   // ----+-- 'a ends
```

### Lifetime annotations do NOT change how long values live

This is critical. `'a` does not make anything live longer or shorter. It is a
**description** -- it tells the compiler about the relationship between
references so it can verify safety.

### Lifetime elision rules

The compiler applies three rules to infer lifetimes automatically (so you don't
have to write `'a` everywhere):

1. Each input reference gets its own lifetime: `fn f(a: &str, b: &str)` becomes
   `fn f<'a, 'b>(a: &'a str, b: &'b str)`
2. If there is exactly one input lifetime, it is assigned to all output
   references: `fn f(a: &str) -> &str` becomes `fn f<'a>(a: &'a str) -> &'a str`
3. If one of the inputs is `&self` or `&mut self`, the lifetime of `self` is
   assigned to all output references.

When these rules are not enough (like the `longer` example above with two input
lifetimes and a reference output), you must annotate manually.

### The `'static` lifetime

`'static` means the reference is valid for the **entire duration of the
program**. String literals have this lifetime because they are embedded in the
binary:

```rust
let s: &'static str = "I live forever";
```

Owned types can also satisfy `'static` bounds because they don't borrow from
anything (they own their data). This is important for threading later.

### Struct lifetimes

If a struct holds a reference, it needs a lifetime parameter:

```rust
struct Excerpt<'a> {
    text: &'a str,  // borrows from something that must outlive this struct
}

let novel = String::from("Call me Ishmael. Some years ago...");
let first_sentence;
{
    let excerpt = Excerpt {
        text: &novel[0..16],  // borrows from novel
    };
    first_sentence = excerpt.text;
}
// novel must live at least as long as anything borrowing from it
println!("{}", first_sentence);  // OK: novel is still alive
```

---

## Key Takeaways

1. **Ownership** = exactly one owner, dropped when out of scope, assignment moves
2. **Borrowing** = references let you use without owning; `&T` many readers OR `&mut T` one writer
3. **Slices** = borrowed views into contiguous data (`&[T]`, `&str`)
4. **String vs &str** = owned vs borrowed; use `&str` for function params
5. **Lifetimes** = compiler-tracked validity scopes for references; annotations describe relationships

These are not arbitrary rules. They are a **proof system** that guarantees
memory safety and freedom from data races at compile time, with zero runtime
cost. This is what makes Rust unique among systems languages.

---

## Exercises

| Exercise | Kata | Focus |
|----------|------|-------|
| `exercises/ownership.rs` | `cargo run --bin ex-ownership -p kata-07-ownership-borrowing-references` | Move semantics, Copy, Clone, ownership transfer |
| `exercises/borrowing.rs` | `cargo run --bin ex-borrowing -p kata-07-ownership-borrowing-references` | `&T`, `&mut T`, borrow checker rules |
| `exercises/slices.rs` | `cargo run --bin ex-slices -p kata-07-ownership-borrowing-references` | `&[T]` operations, returning sub-slices |
| `exercises/strings.rs` | `cargo run --bin ex-strings -p kata-07-ownership-borrowing-references` | `String` vs `&str`, conversion, slicing |
| `exercises/lifetimes.rs` | `cargo run --bin ex-lifetimes -p kata-07-ownership-borrowing-references` | Lifetime annotations, struct lifetimes |

Run solutions with `sol-` prefix to see expected output.

## References

- Steve Klabnik & Carol Nichols, [*The Rust Programming Language*](https://doc.rust-lang.org/book/), Chapters 4 and 10.3
- Jon Gjengset, [*Crust of Rust: Lifetime Annotations*](https://www.youtube.com/watch?v=rAl-9HwD858)
- Jon Gjengset, [*Rust for Rustaceans*](https://rust-for-rustaceans.com/), Chapter 1: Foundations
- Niko Matsakis, [*Non-Lexical Lifetimes (NLL)*](https://blog.rust-lang.org/2018/12/06/Rust-1.31-and-rust-2018.html)
