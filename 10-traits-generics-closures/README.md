# Module 10: Traits, Generics, and Closures

## Why This Module Matters

Up to now, every function you have written works with *specific* types: `i32`,
`String`, a particular struct. But real programs need **polymorphism** -- the
ability to write code that works with many types. Rust gives you three powerful
tools for this:

- **Traits** define shared behavior across types (Rust's answer to interfaces)
- **Generics** let you write functions and structs that work with any type
- **Closures** are anonymous functions that capture their environment

Together, these form the backbone of Rust's zero-cost abstraction philosophy:
you get the flexibility of dynamic languages with the speed of hand-written
specialized code.

> **Reference**: This module draws on Aleksey Kladov's (matklad) blog posts on
> trait design patterns and API design, and Jon Gjengset's *Crust of Rust*
> deep dives on traits, iterators, and closures. The Iterator section follows
> the pedagogical approach of Steve Klabnik and Carol Nichols in *The Rust
> Programming Language* (Chapters 10, 13).

---

## Traits -- Shared Behavior

A **trait** defines a set of methods that a type must implement. Think of it as
a contract: "if you implement this trait, you promise to provide these methods."

### Defining a trait

```rust
trait Summary {
    fn summarize(&self) -> String;
}
```

This says: any type that implements `Summary` must have a `summarize` method
that takes `&self` and returns a `String`.

### Implementing a trait

```rust
struct Article {
    title: String,
    content: String,
}

impl Summary for Article {
    fn summarize(&self) -> String {
        format!("{}: {}...", self.title, &self.content[..20])
    }
}
```

Now you can call `article.summarize()` on any `Article`.

### Default implementations

A trait can provide a default method body. Types that implement the trait get
this method for free, but can override it:

```rust
trait Summary {
    fn summarize_author(&self) -> String;

    // Default implementation -- calls summarize_author()
    fn summarize(&self) -> String {
        format!("(Read more from {}...)", self.summarize_author())
    }
}
```

### Trait bounds -- using traits in function signatures

How do you write a function that accepts "any type with Summary"? Four
equivalent syntaxes, from simple to explicit:

```rust
// 1. impl Trait syntax (sugar)
fn notify(item: &impl Summary) {
    println!("Breaking: {}", item.summarize());
}

// 2. Trait bound syntax (explicit)
fn notify<T: Summary>(item: &T) {
    println!("Breaking: {}", item.summarize());
}

// 3. Multiple bounds
fn notify<T: Summary + std::fmt::Display>(item: &T) {
    println!("{}: {}", item, item.summarize());
}

// 4. Where clause (when bounds get long)
fn notify<T>(item: &T)
where
    T: Summary + std::fmt::Display + Clone,
{
    println!("{}: {}", item, item.summarize());
}
```

### Supertraits

A trait can require another trait as a prerequisite:

```rust
trait Printable: std::fmt::Display {
    fn print(&self) {
        println!("{}", self);
    }
}
```

Any type implementing `Printable` must also implement `Display`.

### Common standard library traits

These are traits you will use constantly. Learn them like vocabulary:

```
Trait           What it does                         When to derive/implement
-----           ------------                         -----------------------
Display         Human-readable formatting ({})       Custom output
Debug           Programmer-readable formatting ({:?})Almost always (#[derive(Debug)])
Clone           Explicit deep copy (.clone())        When you need copies
Copy            Implicit bitwise copy (assignment)   Small, stack-only types
PartialEq       Equality comparison (==, !=)         Almost always
Eq              Total equality (all values compare)  When no NaN-like values
PartialOrd      Ordering (<, >, <=, >=)              Sortable types
Ord             Total ordering                       When PartialOrd is total
Hash            Compute hash (for HashMap keys)      When using as hash key
Default         Provide a default value               Sensible zero/empty state
From/Into       Type conversion                      Infallible conversions
Iterator        Produce a sequence of values         Custom iteration
```

---

## Static vs Dynamic Dispatch

When you call a trait method, the compiler needs to figure out *which*
implementation to call. There are two strategies:

### Static dispatch (monomorphization)

```rust
fn print_summary(item: &impl Summary) { ... }
```

The compiler generates a **separate copy** of this function for each concrete
type that calls it. If you call it with `Article` and `Tweet`, you get two
functions in the binary: `print_summary_article` and `print_summary_tweet`.

- **Pro**: Zero runtime cost. The compiler can inline the method call.
- **Con**: Larger binary (one copy per type). Cannot store mixed types in a collection.

### Dynamic dispatch (trait objects)

```rust
fn print_summary(item: &dyn Summary) { ... }
```

The compiler generates **one copy** of the function. At runtime, it looks up
the correct method in a **vtable** (virtual method table).

```
   &dyn Summary (fat pointer, 16 bytes on 64-bit)
   +-------------------+
   | data_ptr  --------|-----> [ actual Article data on heap or stack ]
   +-------------------+
   | vtable_ptr -------|-----> +---------------------------+
   +-------------------+       | drop_fn                   |
                               | size                      |
                               | align                     |
                               | summarize  -> Article::summarize |
                               +---------------------------+

   If you had a Tweet instead, vtable_ptr would point to:
                               +---------------------------+
                               | drop_fn                   |
                               | size                      |
                               | align                     |
                               | summarize  -> Tweet::summarize  |
                               +---------------------------+
```

A trait object (`&dyn Trait` or `Box<dyn Trait>`) is a **fat pointer**: two
pointers (16 bytes on 64-bit). One points to the data, the other to the vtable.

- **Pro**: One function copy. Can store mixed types: `Vec<Box<dyn Summary>>`.
- **Con**: One pointer indirection per method call. No inlining.

### When to use which

| Use case | Dispatch | Why |
|----------|----------|-----|
| Performance-critical inner loop | Static (`impl Trait`) | Zero overhead |
| Collection of mixed types | Dynamic (`dyn Trait`) | Different sizes |
| Public API, hide implementation | Static (`impl Trait` return) | Flexible |
| Plugin systems, runtime selection | Dynamic (`Box<dyn Trait>`) | Extensible |

---

## Generics -- Write Once, Use for Any Type

Generics let you write code that is **parameterized by type**. Instead of
writing `largest_i32` and `largest_f64`, you write one `largest<T>`.

### Generic functions

```rust
fn largest<T: PartialOrd>(list: &[T]) -> &T {
    let mut largest = &list[0];
    for item in &list[1..] {
        if item > largest {
            largest = item;
        }
    }
    largest
}
```

The `<T: PartialOrd>` says: "T can be any type, as long as it supports
comparison." The compiler generates specialized code for each type used.

### Generic structs

```rust
struct Point<T> {
    x: T,
    y: T,
}

impl<T> Point<T> {
    fn new(x: T, y: T) -> Self {
        Point { x, y }
    }
}

// Add methods only for types that support addition
impl<T: std::ops::Add<Output = T> + Copy> Point<T> {
    fn add(self, other: Self) -> Self {
        Point {
            x: self.x + other.x,
            y: self.y + other.y,
        }
    }
}
```

### Generic enums

You already know two generic enums from the standard library:

```rust
enum Option<T> {
    Some(T),
    None,
}

enum Result<T, E> {
    Ok(T),
    Err(E),
}
```

### Monomorphization: the zero-cost secret

When you write `largest::<i32>` and `largest::<f64>`, the compiler generates
two separate functions at compile time. At runtime, there is no generics
machinery at all -- just plain, specialized machine code. This is why Rust
generics have **zero runtime cost**.

```
Source code:           Compiler output:
largest::<i32>(...)    largest_i32(...)   -- specialized for i32
largest::<f64>(...)    largest_f64(...)   -- specialized for f64
```

---

## Closures -- Anonymous Functions That Capture

A **closure** is an anonymous function that can capture variables from its
surrounding scope. This is something regular `fn` functions cannot do.

```rust
let factor = 3;
let multiply = |x| x * factor;  // captures `factor` by reference
assert_eq!(multiply(5), 15);
```

### Closure syntax

```rust
|x|       x + 1         // inferred parameter and return types
|x: i32|  -> i32 { x + 1 }  // explicit types
||        42             // no parameters
|a, b|    a + b          // multiple parameters
```

### Three closure traits: Fn, FnMut, FnOnce

Every closure implements one or more of these traits, depending on *how* it
uses captured variables:

```
Trait     Captures by...      Can be called...     Example
-----     ---------------      ----------------     -------
Fn        Shared reference     Multiple times       |x| x + captured
FnMut     Mutable reference    Multiple times       |x| { count += 1; x }
FnOnce    Ownership (move)     Once                 |x| drop(captured)
```

The hierarchy is: `Fn` is a subtrait of `FnMut`, which is a subtrait of
`FnOnce`. So any `Fn` closure also satisfies `FnMut` and `FnOnce`.

```
FnOnce  (most permissive -- all closures implement this)
  |
FnMut   (closures that don't consume captures)
  |
Fn      (closures that only read captures)
```

### The `move` keyword

By default, closures capture by the least restrictive borrowing mode. Use
`move` to force taking ownership:

```rust
let name = String::from("Alice");
let greet = move || println!("Hello, {}!", name);
// name is no longer valid here -- ownership moved into the closure
greet();
```

This is essential when passing closures to threads or returning them from
functions, because the closure must outlive the current scope.

### Returning closures

```rust
// Return type known at compile time (static dispatch)
fn make_adder(n: i32) -> impl Fn(i32) -> i32 {
    move |x| x + n
}

// Return type erased (dynamic dispatch) -- needed when returning
// different closure types from different branches
fn make_op(add: bool) -> Box<dyn Fn(i32) -> i32> {
    if add {
        Box::new(|x| x + 1)
    } else {
        Box::new(|x| x - 1)
    }
}
```

---

## Iterators -- Lazy, Composable, Zero-Cost

The **Iterator** trait is one of Rust's most powerful abstractions. It lets you
process sequences of values in a composable, lazy, and zero-cost way.

### The Iterator trait

```rust
trait Iterator {
    type Item;
    fn next(&mut self) -> Option<Self::Item>;
}
```

That is it. One method: `next()`. It returns `Some(value)` for each element
and `None` when the sequence is exhausted.

### Adapters (lazy transforms)

Adapters transform an iterator into another iterator. They are **lazy** --
they do no work until you consume the result:

```
Adapter         What it does                     Example
-------         ------------                     -------
.map(f)         Transform each element           (1..4).map(|x| x * 2) -> 2,4,6
.filter(p)      Keep elements where p is true    (1..6).filter(|x| x % 2 == 0) -> 2,4
.enumerate()    Add index: (i, value)            "abc".chars().enumerate() -> (0,'a'),(1,'b'),...
.zip(other)     Pair elements from two iters     [1,2].iter().zip([3,4].iter()) -> (1,3),(2,4)
.chain(other)   Concatenate two iterators        [1,2].iter().chain([3,4].iter()) -> 1,2,3,4
.take(n)        First n elements only            (0..).take(3) -> 0,1,2
.skip(n)        Skip first n elements            (0..5).skip(2) -> 2,3,4
.flatten()      Flatten nested iterators         vec![vec![1,2],vec![3]].into_iter().flatten() -> 1,2,3
```

### Consumers (trigger computation)

Consumers drive the iterator and produce a final value:

```
Consumer        What it does                     Example
--------        ------------                     -------
.collect()      Gather into a collection         (1..4).collect::<Vec<_>>() -> [1,2,3]
.sum()          Sum all elements                 (1..=5).sum::<i32>() -> 15
.fold(init, f)  Accumulate with function         (1..=3).fold(0, |acc, x| acc + x) -> 6
.any(p)         True if any element matches      [1,2,3].iter().any(|x| *x > 2) -> true
.all(p)         True if all elements match       [1,2,3].iter().all(|x| *x > 0) -> true
.find(p)        First matching element           [1,2,3].iter().find(|x| **x > 1) -> Some(&2)
.count()        Number of elements               (0..10).count() -> 10
```

### Lazy evaluation

This is critical to understand. Adapters do **no work** until a consumer
calls `next()`:

```rust
let result = (1..1_000_000)
    .map(|x| x * x)         // no work yet
    .filter(|x| x % 2 == 0) // no work yet
    .take(5)                 // no work yet
    .collect::<Vec<_>>();    // NOW all the work happens

// Only 9 elements were actually processed (not 1 million!)
// The iterator stops as soon as take(5) has collected 5 items.
```

### Zero-cost abstraction

Iterator chains compile to the **same machine code** as a hand-written loop.
The compiler fuses all the adapter calls into a single pass:

```rust
// This iterator chain...
let sum: i32 = (1..=100).filter(|x| x % 2 == 0).map(|x| x * x).sum();

// ...compiles to essentially the same code as:
let mut sum = 0i32;
for x in 1..=100 {
    if x % 2 == 0 {
        sum += x * x;
    }
}
```

This is what "zero-cost abstraction" means: the high-level, readable version
is just as fast as the low-level, manual version. The Rust compiler (via LLVM)
is remarkably good at this optimization.

---

## Exercises

| Exercise | Focus | Tests |
|----------|-------|-------|
| `traits.rs` | Define and implement traits, static vs dynamic dispatch, supertraits | 12 |
| `generics.rs` | Generic functions, structs, enums (rebuild Option from scratch) | 10 |
| `closures_iterators.rs` | Closures, higher-order functions, iterator chains | 12 |

Run exercises:
```bash
cargo run --bin ex-traits -p kata-10-traits-generics-closures
cargo run --bin ex-generics -p kata-10-traits-generics-closures
cargo run --bin ex-closures-iterators -p kata-10-traits-generics-closures
```

Check solutions:
```bash
cargo run --bin sol-traits -p kata-10-traits-generics-closures
cargo run --bin sol-generics -p kata-10-traits-generics-closures
cargo run --bin sol-closures-iterators -p kata-10-traits-generics-closures
```
