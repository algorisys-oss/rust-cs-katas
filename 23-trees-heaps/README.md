# Module 23: Trees and Heaps

## What Is a Tree?

A tree is a hierarchical data structure made of **nodes** connected by **edges**.
Unlike arrays and linked lists (which are linear), trees branch out, making them
natural for representing hierarchies: file systems, HTML DOM, organization
charts, decision trees.

### Tree Vocabulary

```
           [10]          <-- root (depth 0, no parent)
          /    \
       [5]     [15]      <-- depth 1
      /   \       \
    [3]   [7]     [20]   <-- depth 2 (leaves: no children)
```

- **Root**: the topmost node (no parent)
- **Leaf**: a node with no children
- **Depth**: distance from the root (root = 0)
- **Height**: longest path from a node down to a leaf
- **Binary tree**: each node has at most 2 children (left, right)

## Binary Search Trees (BSTs)

A **binary search tree** has one extra rule: for every node, all values in the
left subtree are *less than* the node, and all values in the right subtree are
*greater than* the node.

```
           [10]
          /    \
       [5]     [15]
      /   \       \
    [3]   [7]     [20]

Is 7 in the tree?
  10 -> 7 < 10, go left
   5 -> 7 > 5, go right
   7 -> found!

Is 12 in the tree?
  10 -> 12 > 10, go right
  15 -> 12 < 15, go left
  None -> not found!
```

### BST Operations

| Operation | Average | Worst (degenerate) |
|-----------|---------|-------------------|
| Search    | O(log n) | O(n)             |
| Insert    | O(log n) | O(n)             |
| Delete    | O(log n) | O(n)             |

The worst case happens when the tree degenerates into a linked list (e.g.,
inserting 1, 2, 3, 4, 5 in order creates a right-leaning chain). Self-balancing
trees (AVL, Red-Black) prevent this.

## Tree Traversals

Four ways to visit every node in a binary tree:

### In-order (Left, Root, Right)
Visits BST nodes in sorted order.
```
[10, 5, 15, 3, 7, 20] -> in-order: [3, 5, 7, 10, 15, 20]
```

### Pre-order (Root, Left, Right)
Visits the root first -- useful for copying/serializing a tree.
```
[10, 5, 15, 3, 7, 20] -> pre-order: [10, 5, 3, 7, 15, 20]
```

### Post-order (Left, Right, Root)
Visits the root last -- useful for deleting a tree.
```
[10, 5, 15, 3, 7, 20] -> post-order: [3, 7, 5, 20, 15, 10]
```

### Level-order (Breadth-First)
Visit nodes level by level, left to right.
```
[10, 5, 15, 3, 7, 20] -> level-order: [10, 5, 15, 3, 7, 20]
```

## BSTs in Rust: Ownership and Recursion

In Rust, a tree node owns its children via `Box`:

```rust
type Tree = Option<Box<TreeNode>>;

struct TreeNode {
    value: i32,
    left: Tree,
    right: Tree,
}
```

The `Option<Box<TreeNode>>` pattern is idiomatic Rust:
- `None` = empty subtree (like a null pointer, but safe)
- `Some(Box::new(node))` = a heap-allocated node

Insert uses a **functional style** -- it takes ownership of the tree and returns
the new tree:

```rust
fn insert(root: Tree, value: i32) -> Tree {
    match root {
        None => Some(Box::new(TreeNode { value, left: None, right: None })),
        Some(mut node) => {
            if value < node.value {
                node.left = insert(node.left, value);
            } else if value > node.value {
                node.right = insert(node.right, value);
            }
            Some(node)
        }
    }
}
```

## AVL Trees (Concept)

An AVL tree is a self-balancing BST where the heights of the left and right
subtrees of any node differ by at most 1. When an insertion or deletion
violates this, the tree performs **rotations** to rebalance:

```
Right rotation (left-heavy):        Left rotation (right-heavy):

      [C]            [B]               [A]            [B]
      /              / \                  \           / \
    [B]     ->     [A] [C]              [B]   ->   [A] [C]
    /                                      \
  [A]                                      [C]
```

We won't implement AVL trees in this kata, but understanding the concept
prepares you for more advanced data structures.

## Heaps

A **heap** is a complete binary tree stored as an array, where every parent is
smaller than (min-heap) or larger than (max-heap) its children.

### Heap as Array

A complete binary tree maps perfectly to an array using index arithmetic:
- Parent of node `i`: `(i - 1) / 2`
- Left child of node `i`: `2 * i + 1`
- Right child of node `i`: `2 * i + 2`

```
Min-heap as tree:          Min-heap as array:

       [1]                 index: [0] [1] [2] [3] [4] [5]
      /   \                value: [1] [3] [2] [7] [4] [5]
    [3]   [2]
   /  \   /
 [7] [4] [5]
```

### Heap Operations

**Push (insert)**: Add element at the end of the array, then **bubble up** --
swap with parent while the element is smaller than its parent.

```
Push 0 into [1, 3, 2, 7, 4, 5]:
  [1, 3, 2, 7, 4, 5, 0]    add at end
  [1, 3, 0, 7, 4, 5, 2]    bubble up: swap 0 and 2
  [0, 3, 1, 7, 4, 5, 2]    bubble up: swap 0 and 1
```

**Pop (extract min)**: Swap root with last element, remove last, then
**bubble down** -- swap with the smaller child while the element is larger
than a child.

```
Pop from [1, 3, 2, 7, 4, 5]:
  root = 1
  [5, 3, 2, 7, 4]          swap root with last, remove last
  [2, 3, 5, 7, 4]          bubble down: swap 5 and 2
  result: 1
```

### Time Complexity

| Operation | Time |
|-----------|------|
| Push      | O(log n) |
| Pop       | O(log n) |
| Peek      | O(1) |
| Heap sort | O(n log n) |

### Rust's BinaryHeap

Rust provides `std::collections::BinaryHeap`, which is a **max-heap** by
default. To get a min-heap, use `Reverse`:

```rust
use std::collections::BinaryHeap;
use std::cmp::Reverse;

let mut min_heap = BinaryHeap::new();
min_heap.push(Reverse(3));
min_heap.push(Reverse(1));
min_heap.push(Reverse(2));
assert_eq!(min_heap.pop(), Some(Reverse(1))); // smallest first
```

## Exercises

| Exercise | Binary | What you'll build |
|----------|--------|-------------------|
| `bst.rs` | `ex-bst` | Binary search tree from scratch |
| `heap.rs` | `ex-heap` | Min-heap from scratch |
| `debug_bst.rs` | `ex-debug-bst` | Find and fix bugs in BST code |

Run an exercise:
```bash
cargo run --bin ex-bst -p kata-23-trees-heaps
```

Run the solution:
```bash
cargo run --bin sol-bst -p kata-23-trees-heaps
```
