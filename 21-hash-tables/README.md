# Module 21: Hash Tables

## Why Hash Tables?

Imagine you have a phone book with millions of entries. To find someone by name,
you could scan every entry (O(n)), or you could use alphabetical ordering and
binary search (O(log n)). But what if you could jump *directly* to the right
page in O(1) time? That's the promise of hash tables.

A **hash table** is a data structure that maps **keys** to **values** using a
**hash function**. The hash function converts a key into an array index, letting
you store and retrieve values in (amortized) constant time.

Hash tables are everywhere:
- Python dictionaries, JavaScript objects, Rust's `HashMap`
- Database indexes
- Caches (web caches, DNS caches, CPU caches)
- Symbol tables in compilers
- Counting word frequencies, detecting duplicates

## Building a Hash Table from First Principles

### Step 1: The Hash Function

A hash function takes a key (like a string) and returns a number (the index into
an array). A simple hash function for strings: sum the ASCII values of all
characters, then take the remainder when divided by the array size.

```
hash("cat") = (99 + 97 + 116) % 8 = 312 % 8 = 0
hash("dog") = (100 + 111 + 103) % 8 = 314 % 8 = 2
hash("rat") = (114 + 97 + 116) % 8 = 327 % 8 = 7
```

### Step 2: The Array of Buckets

The hash table is backed by an array. Each slot in the array is called a
**bucket**. The hash function tells us which bucket to use for a given key.

```
Index:  [  0  ][  1  ][  2  ][  3  ][  4  ][  5  ][  6  ][  7  ]
         "cat"          "dog"                                "rat"
         -> v1          -> v2                                -> v3
```

### Step 3: Collisions

What happens when two different keys hash to the same index? This is called a
**collision**. For example:

```
hash("act") = (97 + 99 + 116) % 8 = 312 % 8 = 0   -- same as "cat"!
```

Collisions are inevitable (pigeonhole principle: if you have more keys than
buckets, at least two keys must share a bucket).

### Collision Resolution: Chaining

The simplest approach: each bucket holds a **linked list** (or Vec) of
key-value pairs. When a collision occurs, we just append to the list.

```
Index:  [  0  ] -> ("cat", v1) -> ("act", v4)
        [  1  ] -> (empty)
        [  2  ] -> ("dog", v2)
        [  3  ] -> (empty)
        [  4  ] -> (empty)
        [  5  ] -> (empty)
        [  6  ] -> (empty)
        [  7  ] -> ("rat", v3)
```

To look up "act": hash to index 0, then scan the chain until we find "act".

### Collision Resolution: Open Addressing

Instead of chains, store everything in the array itself. When a collision
occurs, probe for the next empty slot:

- **Linear probing**: try index+1, index+2, index+3, ...
- **Quadratic probing**: try index+1, index+4, index+9, ...
- **Double hashing**: use a second hash function for the step size

```
Insert "cat" -> index 0  (empty, place it)
Insert "act" -> index 0  (occupied! try index 1)
             -> index 1  (empty, place it)

Index:  [  0  ][  1  ][  2  ][  3  ][  4  ][  5  ][  6  ][  7  ]
         "cat"  "act"  "dog"                                "rat"
```

### Load Factor and Rehashing

The **load factor** = number of entries / number of buckets.

- Load factor 0.0: empty table, no collisions, wasted memory
- Load factor 0.5: about half full, few collisions, good balance
- Load factor 1.0: as many entries as buckets, many collisions
- Load factor > 1.0: only possible with chaining, very slow

When the load factor exceeds a threshold (typically 0.75), we **rehash**:
allocate a larger array (usually 2x) and re-insert all entries. This is O(n)
for that one operation, but happens rarely enough that insertion is still
**amortized O(1)**.

```
Before rehash (capacity 4, load factor 1.0):
[("a",1)] [("b",2)] [("c",3)] [("d",4)]

After rehash (capacity 8, load factor 0.5):
[("a",1)] [      ] [("b",2)] [("c",3)] [      ] [("d",4)] [      ] [      ]
```

## Hash Tables in Rust

Rust provides `HashMap<K, V>` and `HashSet<T>` in `std::collections`.

### The Hash and Eq Traits

For a type to be used as a HashMap key, it must implement:
- `Hash` -- how to compute the hash value
- `Eq` -- how to check if two keys are equal (needed for collision resolution)

Most standard types (String, integers, etc.) implement both. You can derive them:

```rust
#[derive(Hash, Eq, PartialEq)]
struct Point { x: i32, y: i32 }
```

**Important rule**: if `a == b`, then `hash(a) == hash(b)`. The reverse need not
be true (that's a collision). Violating this rule causes HashMap to silently
break.

### The Entry API

The Entry API lets you efficiently handle the "insert if absent, update if
present" pattern without double lookups:

```rust
use std::collections::HashMap;

let mut scores: HashMap<String, Vec<i32>> = HashMap::new();

// Without Entry API (two lookups):
if !scores.contains_key("Alice") {
    scores.insert("Alice".to_string(), vec![]);
}
scores.get_mut("Alice").unwrap().push(95);

// With Entry API (one lookup):
scores.entry("Alice".to_string()).or_insert_with(Vec::new).push(95);
```

The Entry API has two variants:
- `or_insert(default)` -- insert a default value if the key is absent
- `or_insert_with(|| ...)` -- lazily compute the default (avoids allocation if key exists)

## Time Complexity

| Operation | Average | Worst (all collisions) |
|-----------|---------|----------------------|
| Insert    | O(1)*   | O(n)                 |
| Lookup    | O(1)*   | O(n)                 |
| Delete    | O(1)*   | O(n)                 |

*Amortized O(1), accounting for occasional rehashing.

The worst case happens when every key hashes to the same bucket (the hash
function is terrible or an adversary crafts inputs). Rust uses SipHash by
default to resist hash-flooding attacks.

## Exercises

| Exercise | Binary | What you'll build |
|----------|--------|-------------------|
| `hash_table.rs` | `ex-hash-table` | Hash table from scratch with chaining |
| `word_freq.rs` | `ex-word-freq` | Word frequency counter using std HashMap |
| `debug_hashtable.rs` | `ex-debug-hashtable` | Find and fix bugs in hash table code |

Run an exercise:
```bash
cargo run --bin ex-hash-table -p kata-21-hash-tables
```

Run the solution:
```bash
cargo run --bin sol-hash-table -p kata-21-hash-tables
```
