# Module 24: Build a Database

## Why Build a Database?

Databases are the backbone of nearly every application. By building one from
scratch, you learn how data is stored, retrieved, and organized efficiently.
We start simple -- an in-memory key-value store -- then explore the data
structure that powers real databases: the **B-tree**.

## Key-Value Stores

A key-value store is the simplest possible database: you store a value under a
key, and later retrieve it by that key. Think of it as a dictionary or phone
book.

```
Architecture of a Key-Value Store:

  Client                    KV Store
  ------                    --------
  SET "name" "Alice"  --->  | "name"  -> "Alice" |
  SET "age"  "30"     --->  | "age"   -> "30"    |
  GET "name"          --->  returns "Alice"
  DEL "age"           --->  | "name"  -> "Alice" |
  GET "age"           --->  returns None
```

Real key-value stores (Redis, LevelDB, RocksDB) add persistence, networking,
and concurrency. Our version uses Rust's `BTreeMap` internally, which keeps
keys sorted and supports efficient range scans.

### Range Scans

Because a `BTreeMap` keeps keys in sorted order, we can efficiently scan a
range of keys:

```
Keys: ["apple", "banana", "cherry", "date", "elderberry", "fig"]

range_scan("banana", "elderberry"):
  -> [("banana", ...), ("cherry", ...), ("date", ...), ("elderberry", ...)]
```

This is what makes B-tree-based stores powerful for databases -- you can
efficiently answer queries like "give me all users with names between A and M".

## B-Trees from First Principles

A **B-tree** is a self-balancing tree designed for systems that read and write
large blocks of data (like disk pages). Unlike a binary search tree (2 children
per node), a B-tree node can have many keys and many children.

### Why Not Binary Search Trees?

BSTs have one key per node. To find a value in a tree with 1 million entries,
you might traverse 20 levels (log2(1,000,000) ~ 20). Each level could mean a
disk read. 20 disk reads is slow.

A B-tree with order 1000 stores ~1000 keys per node. The same 1 million
entries fit in just 2-3 levels. That means 2-3 disk reads instead of 20.

### B-Tree Properties (Order m)

- Every node has at most `m` children
- Every non-root internal node has at least `ceil(m/2)` children
- The root has at least 2 children (unless it's a leaf)
- All leaves are at the same depth
- A node with `k` children has `k-1` keys

### B-Tree of Order 3 (2-3 Tree)

For our kata, we use order 3 (the simplest B-tree):
- Each node holds 1 or 2 keys
- Each internal node has 2 or 3 children
- All leaves at the same depth

```
Insert sequence: 10, 20, 5, 15, 25, 30

Step 1: Insert 10          Step 2: Insert 20
  [10]                       [10, 20]

Step 3: Insert 5           Step 4: Insert 15
  [5, 10, 20]  -- SPLIT!     Node is full (3 keys), split:
                              Promote middle key (10) to parent

       [10]                       [10]
      /    \                     /    \
   [5]     [20]              [5]    [15, 20]

Step 5: Insert 25                Step 6: Insert 30
       [10]                            [10]
      /    \                          /    \
   [5]    [15, 20, 25] -- SPLIT!   [5]   [20]
                                         /    \
   Promote 20:                        [15]   [25, 30]

         [10, 20]
        /   |    \
     [5]  [15]  [25, 30]
```

### Node Splitting

When a node overflows (has too many keys), it splits:

```
Before split (order 3, max 2 keys):

  [... | ptr] -> [5, 10, 15] <- overflow! 3 keys in order-3 node

After split -- promote middle key to parent:

  [... 10 ...]       <- middle key promoted
      /    \
   [5]    [15]       <- node split into two
```

## Disk Pages and Persistence (Concept)

Real databases store B-tree nodes in fixed-size **pages** (typically 4KB or
16KB). Each page holds one node. The page size is chosen to match the OS
memory page size for efficient I/O.

```
Disk Layout:

  Page 0: [Header | root_page=1 | num_pages=4 ]
  Page 1: [Node | keys=[10,20] | children=[2,3,4] ]   <- root
  Page 2: [Node | keys=[5]     | children=[]      ]   <- leaf
  Page 3: [Node | keys=[15]    | children=[]      ]   <- leaf
  Page 4: [Node | keys=[25,30] | children=[]      ]   <- leaf
```

## ACID Properties (Concept)

Real databases guarantee ACID:

- **Atomicity**: A transaction either fully completes or fully rolls back
- **Consistency**: The database moves from one valid state to another
- **Isolation**: Concurrent transactions don't interfere with each other
- **Durability**: Once committed, data survives crashes

Our in-memory implementation doesn't provide these guarantees, but
understanding them is essential for working with real databases.

## Exercises

| Exercise | Binary | What you'll build |
|----------|--------|-------------------|
| `kvstore.rs` | `ex-kvstore` | In-memory key-value store with range scans |
| `btree.rs` | `ex-btree` | B-tree (order 3) with insert and search |

Run an exercise:
```bash
cargo run --bin ex-kvstore -p kata-24-build-database
```

Run the solution:
```bash
cargo run --bin sol-kvstore -p kata-24-build-database
```
