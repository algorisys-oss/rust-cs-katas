# Module 19: Linked Lists

## Why This Module Matters

Linked lists are one of the most fundamental data structures in computer
science. They are also **famously difficult to implement in Rust** -- so much
so that there is an entire book about it: *Learning Rust With Entirely Too
Many Linked Lists* by Alexis Beingessner (https://rust-unofficial.github.io/too-many-lists/).

This module teaches you why linked lists exist, how they work, why Rust's
ownership model makes them challenging, and when to use them (spoiler: rarely
in Rust -- `Vec` is almost always better).

> **Reference**: This module draws heavily on Alexis Beingessner's *Too Many
> Lists*, and Jon Gjengset's *Crust of Rust* episode on linked lists. The
> ownership analysis follows Steve Klabnik and Carol Nichols' approach in
> *The Rust Programming Language*.

---

## The Problem with Arrays

Arrays (and `Vec` in Rust) store elements contiguously in memory:

```
    Vec: [10][20][30][40][50]
          0   1   2   3   4
```

This is great for:
- **Random access**: `vec[3]` is O(1) -- just pointer + offset
- **Cache locality**: elements are adjacent, so CPU cache loves them
- **Iteration**: blazingly fast sequential access

But inserting or deleting in the middle is **O(n)**:

```
    Insert 25 at index 2:
    [10][20][30][40][50]
              ^-- everything from here must shift right!
    [10][20][25][30][40][50]
              ^  shifted-->
```

Every element after the insertion point must be copied. For a million-element
array, inserting at the front means copying a million elements.

---

## Singly Linked List

A linked list solves this by storing each element in a separate **node** that
points to the next node:

```
    head
     |
     v
    +------+---+    +------+---+    +------+---+    +------+------+
    | data | ------>| data | ------>| data | ------>| data | None |
    |  10  |   |    |  20  |   |    |  30  |   |    |  40  |      |
    +------+---+    +------+---+    +------+---+    +------+------+
```

Each node contains:
- `data`: the stored value
- `next`: a pointer/reference to the next node (or None/null for the last)

Insertion at the front is O(1) -- just create a new node pointing to the old head:

```
    new_node --> [5|*] --> [10|*] --> [20|*] --> [30|*] --> [40|None]
                  ^
                  new head
```

---

## Linked Lists in Rust: The Ownership Challenge

In C, a linked list node is straightforward:

```c
struct Node {
    int data;
    struct Node *next;  // raw pointer, easy!
};
```

In Rust, we need to decide: **who owns each node?** Rust requires every value
to have exactly one owner. The natural answer is: each node owns the next node.

```rust
struct Node {
    data: i32,
    next: Option<Box<Node>>,
}
```

Here `Box<Node>` means "an owned, heap-allocated Node". `Option` means "might
be None (end of list)". The ownership chain looks like:

```
    Ownership chain:
    LinkedList owns head
         |
         v
    Box<Node> owns data + next
                           |
                           v
                      Box<Node> owns data + next
                                             |
                                             v
                                        Box<Node> owns data + next = None
```

This works for a singly linked list! But there are limitations:
- You can only traverse forward (no back-pointers)
- You cannot have multiple references to the same node
- Removing from the middle requires careful ownership transfer

---

## Why Self-Referential Structures Fight the Borrow Checker

Consider trying to make a doubly linked list:

```rust
struct DNode {
    data: i32,
    next: Option<Box<DNode>>,
    prev: ???  // What type goes here?
}
```

If `next` owns the next node, the next node cannot also own this node (that
would be a cycle). And `&DNode` does not work because the reference would
outlive the node when nodes are removed. This is why doubly linked lists in
Rust typically require `Rc<RefCell<Node>>` -- reference counting with interior
mutability. It works but sacrifices Rust's compile-time safety guarantees.

**This is by design.** Rust's ownership model prevents the dangling pointer
bugs that plague C linked list implementations. The trade-off is that some
data structures are harder to express.

---

## When to Use Vec Instead (Almost Always)

In practice, Rust programmers prefer `Vec` over linked lists because:

| Operation         | Vec        | Linked List |
|-------------------|------------|-------------|
| Index access      | O(1)       | O(n)        |
| Push back         | O(1) amort | O(n)*       |
| Push front        | O(n)       | O(1)        |
| Insert middle     | O(n)       | O(1)**      |
| Cache performance | Excellent  | Terrible    |
| Memory overhead   | Low        | High (ptr/node) |

*O(n) because you need to walk to the end without a tail pointer.
**O(1) only if you already have a reference to the insertion point.

The key insight: modern CPUs are so good at sequential memory access that
`Vec`'s O(n) insert is often *faster in practice* than linked list's O(1)
insert, because the linked list has terrible cache locality.

Use a linked list when:
- You need O(1) insert/remove at both ends (use `VecDeque` instead!)
- You need to splice lists together
- You are implementing a specific algorithm that requires one (LRU cache, etc.)

For everything else, use `Vec`.

---

## Exercises

| Exercise          | What you will build                                      |
|-------------------|----------------------------------------------------------|
| `linked_list.rs`  | Singly linked list with push, pop, contains, reverse     |
| `lru_cache.rs`    | Simplified LRU cache using Vec (practical data structure) |
| `debug_list.rs`   | Fix intentionally buggy linked list functions             |

Run an exercise:
```bash
cargo run --bin ex-linked-list -p kata-19-linked-lists
```

Run the solution:
```bash
cargo run --bin sol-linked-list -p kata-19-linked-lists
```
