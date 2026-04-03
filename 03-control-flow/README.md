# Module 03 — Control Flow

## Why Control Flow Matters

Every program needs to make decisions and repeat work. Control flow is how your
program chooses *which* code to run and *how many times* to run it. Without it,
programs would just be straight lines — doing the exact same thing every time.

Rust's control flow has a key difference from C/Java/Python: many constructs are
**expressions** that return values, not just statements that do things.

---

## if / else — But It's an Expression!

In most languages, `if` is a statement — it does something but doesn't produce a
value. In Rust, `if` is an **expression** — it evaluates to a value.

```rust
// Statement style (works fine):
let label;
if score >= 90 {
    label = "excellent";
} else {
    label = "keep trying";
}

// Expression style (idiomatic Rust):
let label = if score >= 90 { "excellent" } else { "keep trying" };
```

Both branches must return the **same type**. This is checked at compile time.

```
    ┌──────────────┐
    │ if condition  │
    └──────┬───────┘
           │
     ┌─────┴─────┐
     │true        │false
     ▼            ▼
  ┌──────┐   ┌──────┐
  │ expr │   │ expr │    ◄── Both must be the same type
  └──┬───┘   └──┬───┘
     │           │
     └─────┬─────┘
           ▼
     result value
```

You can chain with `else if`:

```rust
let category = if n < 0 {
    "negative"
} else if n == 0 {
    "zero"
} else if n <= 10 {
    "small"
} else {
    "large"
};
```

---

## match — Rust's Pattern Matching Powerhouse

Rust has no `switch` statement. Instead it has `match`, which is far more
powerful. Think of it as `if/else if/else` on steroids.

```rust
let day = "Tuesday";
let kind = match day {
    "Saturday" | "Sunday" => "weekend",
    _ => "weekday",
};
```

### Key Rules

1. **Exhaustive**: You must cover every possible value. The compiler enforces this.
2. **No fallthrough**: Unlike C's `switch`, each arm runs independently. No `break` needed.
3. **Expression**: `match` returns a value, just like `if`.

```
    match value {
        ┌──────────────────────────────────┐
        │ pattern1       => result1,       │  ◄── Checked top to bottom
        │ pattern2       => result2,       │
        │ pattern3 | p4  => result3,       │  ◄── | means "or"
        │ _              => default,       │  ◄── _ matches everything
        └──────────────────────────────────┘
    }
```

### Pattern Types

```rust
match value {
    // Literal patterns
    1 => "one",
    2 => "two",

    // Range patterns (inclusive)
    3..=10 => "small",
    11..=100 => "medium",

    // Variable binding (catches everything, gives it a name)
    n => { println!("got {n}"); "other" }
}
```

Tuple matching:

```rust
match (x, y) {
    (0, 0) => "origin",
    (x, 0) => "on x-axis",
    (0, y) => "on y-axis",
    (_, _) => "somewhere else",
}
```

```
    Pattern Matching Tree
    ─────────────────────
    match (x, y) {
         │
         ├── (0, 0)  ──► "origin"
         │
         ├── (x, 0)  ──► "on x-axis"     x binds to any value
         │
         ├── (0, y)  ──► "on y-axis"     y binds to any value
         │
         └── (_, _)  ──► "somewhere"     _ discards the value
    }
```

---

## Loops

Rust has three loop types. No C-style `for(i=0; i<n; i++)`.

### loop — Infinite Loop

Runs forever until you `break`. Can return a value!

```rust
let mut count = 0;
let result = loop {
    count += 1;
    if count == 10 {
        break count * 2;   // loop evaluates to 20
    }
};
```

```
    ┌──────────┐
    │  loop {  │◄─────────┐
    └────┬─────┘          │
         │                │
         ▼                │
    ┌──────────┐    ┌─────┴────┐
    │ break?   │─no─│ loop body│
    └────┬─────┘    └──────────┘
         │yes
         ▼
    continue after loop
    (with break value)
```

### while — Conditional Loop

```rust
let mut n = 1;
while n < 100 {
    n *= 2;
}
```

No do-while in Rust. Use `loop` with a check at the end:

```rust
loop {
    do_something();
    if !condition {
        break;
    }
}
```

### for — Iterate Over Collections and Ranges

```rust
// Range (0 to 4, exclusive end):
for i in 0..5 {
    println!("{i}");
}

// Range (1 to 5, inclusive):
for i in 1..=5 {
    println!("{i}");
}

// Over a vector:
let names = vec!["Alice", "Bob", "Carol"];
for name in &names {
    println!("{name}");
}

// With index:
for (i, name) in names.iter().enumerate() {
    println!("{i}: {name}");
}
```

```
    for i in 0..5
    ─────────────
    i = 0 ──► body ──► i = 1 ──► body ──► ... ──► i = 4 ──► body ──► done
```

---

## if let / while let — Pattern Matching in Control Flow

When you only care about one pattern, `if let` is cleaner than a full `match`:

```rust
let maybe_value: Option<i32> = Some(42);

// Instead of:
match maybe_value {
    Some(v) => println!("got {v}"),
    None => {}
}

// Use:
if let Some(v) = maybe_value {
    println!("got {v}");
}
```

`while let` keeps looping as long as the pattern matches:

```rust
let mut stack = vec![1, 2, 3];
while let Some(top) = stack.pop() {
    println!("{top}");
}
// Prints: 3, 2, 1
```

---

## Iterator Preview

Rust's `for` loops work through the **Iterator** trait. You'll learn iterators
deeply later, but here's a taste:

```rust
let numbers = vec![1, 2, 3, 4, 5];

// .iter()     — borrow each element
// .map()      — transform each element
// .filter()   — keep elements matching a condition
// .collect()  — gather results into a collection

let evens: Vec<i32> = numbers.iter()
    .filter(|&&n| n % 2 == 0)
    .copied()
    .collect();
// evens = [2, 4]

let doubled: Vec<i32> = numbers.iter()
    .map(|&n| n * 2)
    .collect();
// doubled = [2, 4, 6, 8, 10]
```

---

## Boolean Logic

Same operators as C/Java:

| Operator | Meaning | Example            |
|----------|---------|--------------------|
| `&&`     | AND     | `a && b`           |
| `\|\|`   | OR      | `a \|\| b`        |
| `!`      | NOT     | `!a`               |

**Short-circuit evaluation**: `&&` stops if the left side is false. `||` stops
if the left side is true. The right side is never evaluated.

```rust
// Safe because of short-circuit:
if !vec.is_empty() && vec[0] > 10 {
    // vec[0] is only accessed if vec is non-empty
}
```

**De Morgan's Laws** (useful for simplifying conditions):

```
    !(A && B)  ==  !A || !B
    !(A || B)  ==  !A && !B
```

---

## Exercises

| Exercise           | What You'll Practice                              |
|--------------------|---------------------------------------------------|
| `fizzbuzz`         | if/else chains, modulo, building strings           |
| `patterns`         | Nested loops, string building, loop control        |
| `prime_checker`    | while/for loops, break, algorithmic thinking       |
| `match_expressions`| match with ranges, literals, loop + match combos   |

Run exercises:
```bash
cargo run --bin ex-fizzbuzz -p kata-03-control-flow
cargo run --bin ex-patterns -p kata-03-control-flow
cargo run --bin ex-prime-checker -p kata-03-control-flow
cargo run --bin ex-match-expressions -p kata-03-control-flow
```

Run solutions:
```bash
cargo run --bin sol-fizzbuzz -p kata-03-control-flow
cargo run --bin sol-patterns -p kata-03-control-flow
cargo run --bin sol-prime-checker -p kata-03-control-flow
cargo run --bin sol-match-expressions -p kata-03-control-flow
```
