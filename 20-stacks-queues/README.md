# Module 20: Stacks and Queues

## Why This Module Matters

Stacks and queues are two of the most important abstract data types in computer
science. They appear everywhere: undo/redo, browser history, task scheduling,
expression evaluation, BFS/DFS graph traversal, and the call stack itself.

The key insight is that both stacks and queues are **restricted-access**
containers. Unlike an array where you can access any element, a stack only lets
you touch the top, and a queue only lets you touch the front and back. These
restrictions make them simple, fast, and safe.

> **Reference**: This module follows the pedagogical approach of Steve Klabnik
> and Carol Nichols in *The Rust Programming Language*. The expression evaluator
> draws on classic algorithms by Edsger Dijkstra (Shunting-yard algorithm).

---

## Stack -- Last In, First Out (LIFO)

A **stack** is like a stack of plates: you can only add to the top (push) and
remove from the top (pop). The last item pushed is the first item popped.

```
    push(10)    push(20)    push(30)    pop() -> 30   pop() -> 20
    +----+      +----+      +----+      +----+        +----+
    | 10 |      | 20 |      | 30 |      | 20 |        | 10 |
    +----+      +----+      +----+      +----+        +----+
                | 10 |      | 20 |      | 10 |
                +----+      +----+      +----+
                            | 10 |
                            +----+
```

### Operations (all O(1)):
- `push(item)` -- add item to top
- `pop() -> item` -- remove and return top item
- `peek() -> &item` -- look at top item without removing
- `is_empty() -> bool` -- check if stack is empty

### In Rust: Vec as Stack

Rust's `Vec` already behaves as a stack:
- `vec.push(item)` -- O(1) amortized
- `vec.pop() -> Option<T>` -- O(1)
- `vec.last() -> Option<&T>` -- peek

We wrap `Vec` in a `Stack<T>` struct to give it a clean interface.

---

## Queue -- First In, First Out (FIFO)

A **queue** is like a line at a store: people join at the back and leave from
the front. The first item enqueued is the first item dequeued.

```
    Front                          Back
    +----+----+----+----+----+
    | 10 | 20 | 30 | 40 | 50 |   <-- enqueue adds here
    +----+----+----+----+----+
      ^
      dequeue removes here
```

### Operations (all O(1)):
- `enqueue(item)` -- add item to back
- `dequeue() -> item` -- remove and return front item
- `peek() -> &item` -- look at front item without removing
- `is_empty() -> bool` -- check if queue is empty

### In Rust: VecDeque as Queue

A `Vec` is bad for queues because removing from the front is O(n) (shift all
elements). Rust provides `VecDeque` (double-ended queue) which uses a
**circular buffer** internally:

```
    Circular buffer (VecDeque internals):
    +----+----+----+----+----+----+----+----+
    | 40 | 50 |    |    |    | 10 | 20 | 30 |
    +----+----+----+----+----+----+----+----+
       ^                       ^
       tail (back)             head (front)

    Logically: [10, 20, 30, 40, 50]
    Dequeue removes from head, enqueue adds at tail.
    Both are O(1) because we just move the head/tail pointers!
```

---

## Use Cases

### Stack use cases:
- **Undo/Redo**: push actions onto a stack, pop to undo
- **Browser back button**: push visited URLs, pop to go back
- **Function call stack**: each function call pushes a frame
- **Expression evaluation**: evaluate postfix expressions, check balanced brackets
- **DFS (Depth-First Search)**: use a stack to track which nodes to visit next

### Queue use cases:
- **Print queue**: jobs processed in order received
- **Task scheduling**: OS scheduler queues processes
- **BFS (Breadth-First Search)**: use a queue to track which nodes to visit next
- **Message passing**: channels between threads (Module 14!)
- **Buffering**: keyboard input buffer, network packet queue

---

## Expression Evaluation with Stacks

One of the classic uses of stacks is evaluating mathematical expressions.

### Postfix (Reverse Polish Notation)
Instead of `3 + 4`, write `3 4 +`. No parentheses needed!

```
    Evaluate: 3 4 + 2 *

    Read 3  -> push 3          Stack: [3]
    Read 4  -> push 4          Stack: [3, 4]
    Read +  -> pop 4, pop 3    Stack: []
              push 3+4=7       Stack: [7]
    Read 2  -> push 2          Stack: [7, 2]
    Read *  -> pop 2, pop 7    Stack: []
              push 7*2=14      Stack: [14]

    Result: 14
```

### Shunting-yard Algorithm (Infix to Postfix)
Dijkstra's algorithm converts infix (`3 + 4 * 2`) to postfix (`3 4 2 * +`)
using an operator stack and respecting precedence.

---

## Exercises

| Exercise             | What you will build                                   |
|----------------------|-------------------------------------------------------|
| `stack.rs`           | Generic stack + balanced brackets checker              |
| `queue.rs`           | Generic queue wrapping VecDeque                        |
| `expression_eval.rs` | Postfix evaluator, infix-to-postfix, infix evaluator   |

Run an exercise:
```bash
cargo run --bin ex-stack -p kata-20-stacks-queues
```

Run the solution:
```bash
cargo run --bin sol-stack -p kata-20-stacks-queues
```
