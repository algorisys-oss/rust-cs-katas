# Module 18: Recursion and Algorithmic Thinking

## Why This Module Matters

Recursion is one of the most powerful ideas in computer science. A function that
calls *itself* might sound like a paradox, but it turns out to be a natural way
to solve problems that have **self-similar structure** -- problems where the
solution involves solving a smaller version of the same problem.

Before we dive in, this module also introduces **Big-O notation** -- the
language computer scientists use to talk about how fast algorithms are. You will
need this vocabulary for every data structures module that follows.

> **Reference**: This module follows the pedagogical approach of Steve Klabnik
> and Carol Nichols in *The Rust Programming Language*, and draws on Jon
> Gjengset's *Crust of Rust* discussions of performance and algorithmic
> thinking.

---

## The Two Rules of Recursion

Every recursive function needs exactly two things:

1. **Base case**: a condition where the function returns *without* calling itself
2. **Recursive case**: the function calls itself with a *smaller* input

If you forget the base case, the function calls itself forever (until the stack
overflows). If the input does not get smaller, you also loop forever.

```
factorial(4)
= 4 * factorial(3)         -- recursive case
= 4 * 3 * factorial(2)     -- recursive case
= 4 * 3 * 2 * factorial(1) -- recursive case
= 4 * 3 * 2 * 1            -- base case! factorial(1) = 1
= 24
```

---

## The Call Stack -- What Actually Happens

When a function calls itself, each call gets its own **stack frame** with its
own local variables. The frames pile up until we hit the base case, then they
unwind as each call returns.

```
                Call Stack (growing downward)
                ============================
    main()
    +----------------------------+
    | calls factorial(4)         |
    +----------------------------+
        | n = 4                  |
        | calls factorial(3)     |
        +------------------------+
            | n = 3              |
            | calls factorial(2) |
            +--------------------+
                | n = 2              |
                | calls factorial(1) |
                +--------------------+
                    | n = 1          |
                    | BASE CASE!     |
                    | returns 1      |
                    +----------------+
                | returns 2 * 1 = 2  |
                +--------------------+
            | returns 3 * 2 = 6  |
            +--------------------+
        | returns 4 * 6 = 24|
        +--------------------+
    | result = 24            |
    +----------------------------+
```

Each stack frame takes memory. If `n` is very large (say, 1 million), you get
**a million stack frames** and the program crashes with a **stack overflow**.

---

## Stack Overflow and Rust's Lack of Guaranteed TCO

Some languages (Scheme, Haskell, Erlang) guarantee **tail-call optimization**
(TCO): if the last thing a function does is call itself, the compiler reuses
the current stack frame instead of creating a new one. This turns recursion
into a loop behind the scenes.

**Rust does NOT guarantee TCO.** The LLVM backend *sometimes* optimizes tail
calls in release mode, but you cannot rely on it. This means:

- Deep recursion can overflow the stack in Rust
- For performance-critical code, prefer **iterative** solutions
- Recursion is still excellent for problems with *natural recursive structure*
  (trees, divide-and-conquer) where depth is bounded

The exercises in this module ask you to write both recursive and iterative
versions so you can compare.

---

## Big-O Notation -- How Fast Is Your Algorithm?

Big-O describes how an algorithm's running time grows as the input size `n`
grows. We drop constants and lower-order terms because we care about the
*shape* of the growth, not the exact number of steps.

| Notation   | Name         | Example                          | Growth      |
|------------|--------------|----------------------------------|-------------|
| O(1)       | Constant     | Array index lookup               | Flat        |
| O(log n)   | Logarithmic  | Binary search                    | Very slow   |
| O(n)       | Linear       | Loop through array               | Proportional|
| O(n log n) | Linearithmic | Good sorting (merge sort)        | Slightly > n|
| O(n^2)     | Quadratic    | Nested loops (bubble sort)       | Fast growth |
| O(2^n)     | Exponential  | Naive fibonacci, power set       | Explosive   |

```
    Time
    ^
    |                                          * 2^n
    |                                    *
    |                              *
    |                        *             * n^2
    |                  *           *
    |            *         *
    |      *       *                       * n log n
    |  *     *                             * n
    | *  *                                 * log n
    |*___________________________________> * O(1)
    +-------------------------------------> n
```

### Why it matters

- `factorial(n)` recursive: O(n) time, O(n) stack space
- `factorial(n)` iterative: O(n) time, O(1) space
- `fib(n)` naive recursive: O(2^n) -- catastrophically slow!
- `fib(n)` memoized: O(n) time, O(n) space
- `power(base, n)` by repeated squaring: O(log n)

---

## Fibonacci Call Tree -- Why Naive Recursion Explodes

```
                          fib(5)
                        /        \
                    fib(4)        fib(3)
                   /     \        /     \
               fib(3)   fib(2)  fib(2)  fib(1)
              /    \     /   \   /   \     |
          fib(2) fib(1) f(1) f(0) f(1) f(0)  1
          /   \    |     |    |    |    |
        f(1) f(0)  1     1    0    1    0
         |    |
         1    0
```

Notice how `fib(3)` is computed **twice**, `fib(2)` is computed **three times**.
For `fib(50)`, there would be over a billion redundant calls. This is why
memoization matters -- cache results you have already computed.

---

## Divide and Conquer

Many important algorithms use recursion to **divide** a problem into smaller
subproblems, **conquer** each subproblem recursively, then **combine** results:

1. **Divide**: Split the problem into smaller pieces
2. **Conquer**: Solve each piece recursively (base case for tiny pieces)
3. **Combine**: Merge the sub-solutions into the final answer

The `power` exercise uses this pattern: instead of multiplying `base` by itself
`n` times (O(n)), we compute `power(base, n/2)` and square it (O(log n)).

---

## Memoization Preview

**Memoization** means caching the results of expensive function calls. When
called with the same arguments again, return the cached result instead of
recomputing.

In Rust, a `HashMap` works well for this:

```rust
use std::collections::HashMap;

fn fib_memo(n: u32, cache: &mut HashMap<u32, u64>) -> u64 {
    if let Some(&result) = cache.get(&n) {
        return result;
    }
    let result = if n <= 1 { n as u64 }
                 else { fib_memo(n - 1, cache) + fib_memo(n - 2, cache) };
    cache.insert(n, result);
    result
}
```

This transforms O(2^n) into O(n) -- a massive improvement. We will use
memoization extensively in the sorting and dynamic programming modules.

---

## Exercises

| Exercise            | What you will build                                  |
|---------------------|------------------------------------------------------|
| `factorial.rs`      | Recursive and iterative factorial                    |
| `fibonacci.rs`      | Recursive, iterative, and memoized Fibonacci         |
| `power.rs`          | Fast exponentiation by squaring (O(log n))           |
| `hanoi.rs`          | Tower of Hanoi -- classic recursive problem          |
| `recursive_strings.rs` | String reversal, palindrome check, digit sum     |

Run an exercise:
```bash
cargo run --bin ex-factorial -p kata-18-recursion-algorithmic-thinking
```

Run the solution:
```bash
cargo run --bin sol-factorial -p kata-18-recursion-algorithmic-thinking
```
