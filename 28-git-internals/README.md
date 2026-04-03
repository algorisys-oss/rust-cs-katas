# Module 28: Git Internals

## Git's Object Model from First Principles

Git is, at its core, a **content-addressable filesystem**. That means instead of
organizing files by name, git organizes data by *content*. Every piece of data
gets a unique fingerprint (a hash), and that fingerprint becomes the key used to
look it up.

This is the same idea as a hash table (Module 21), but applied to an entire
version control system.

## What Is a Hash?

A hash function takes arbitrary input data and produces a fixed-size output
(the "hash" or "digest"). Good hash functions have these properties:

1. **Deterministic**: same input always produces the same output
2. **Fast**: computing the hash is cheap
3. **Uniform**: outputs are spread evenly across the output space
4. **Avalanche**: small changes in input cause large changes in output

```
"hello"  -->  hash()  -->  0x5d41402abc4b
"Hello"  -->  hash()  -->  0x8b1a9953c461   (completely different!)
"hello"  -->  hash()  -->  0x5d41402abc4b   (same input = same output)
```

## SHA-1: Git's Fingerprint Function

Git uses SHA-1 to produce a 40-character hex string (160 bits) for every object.
SHA-1 is a cryptographic hash -- it's designed so that:
- It's practically impossible to find two different inputs with the same hash
- You can't reverse the hash to recover the original input

```
SHA-1("hello") = "aaf4c61ddcc5e8a2dabede0f3b482cd9aea9434d"
```

For our exercises, we'll use simpler hash functions (FNV-1a) to learn the
*concepts* without the complexity of real SHA-1.

## Git's Object Types

Git stores everything as **objects**, and there are four types:

### Blob (Binary Large Object)
Raw file content. No filename, no permissions -- just bytes.

```
blob <size>\0<content>

Example:
blob 5\0hello   -->  SHA-1  -->  "aaf4c61d..."
```

### Tree
A directory listing. Maps names to blob hashes (and other trees).

```
tree <size>\0
  100644 blob aaf4c61d... hello.txt
  100644 blob 8b1a9953... world.txt
  040000 tree 4b825dc6... src/
```

### Commit
A snapshot that points to a tree, plus metadata.

```
commit <size>\0
  tree 4b825dc6...
  parent a1b2c3d4...    (previous commit, if any)
  author Alice <alice@example.com> 1234567890
  committer Alice <alice@example.com> 1234567890

  Initial commit
```

### Tag
A named pointer to a commit (we won't implement this).

## How Git Stores Objects

```
Working Directory          Git Object Store
=================          ================

hello.txt ----hash---->   blob: aaf4c61d...
world.txt ----hash---->   blob: 8b1a9953...
                                |
                                v
src/ ----------hash---->   tree: 4b825dc6...
  main.rs --hash--->         blob: 12345678...
                                |
                                v
                           commit: deadbeef...
                              tree: 4b825dc6...
                              parent: (none)
                              author: Alice
                              message: "Initial commit"
```

The key insight: **everything is identified by its content hash**. If you change
a single byte in a file, it gets a completely different hash, which means a
different tree hash, which means a different commit hash. This makes it trivial
to detect changes and verify integrity.

## Content-Addressable Storage

```
                    +------------------+
  store("hello") ->| key: "5d41..."   |-> "hello"
                    | key: "8b1a..."   |-> "Hello"
  get("5d41...")  ->| key: "7c21..."   |-> "goodbye"
                    +------------------+

  The content IS the address. No naming conflicts possible.
  Identical content is automatically deduplicated.
```

## FNV-1a: A Simple Hash Function

For our exercises, we use FNV-1a (Fowler-Noll-Vo). It's not cryptographic
like SHA-1, but it demonstrates the same principles:

```
FNV-1a algorithm:
  hash = FNV_OFFSET_BASIS (a large prime)
  for each byte in data:
      hash = hash XOR byte
      hash = hash * FNV_PRIME
  return hash
```

The XOR mixes the byte into the hash. The multiply spreads the effect across
all bits (the avalanche effect). Simple, fast, and produces well-distributed
hashes.

## Exercises

| Exercise | Binary | What you'll build |
|----------|--------|-------------------|
| `sha1.rs` | `ex-sha1` | Simple hash functions (FNV-1a), hex formatting |
| `objects.rs` | `ex-objects` | Git-like content-addressable object store |

Run an exercise:
```bash
cargo run --bin ex-sha1 -p kata-28-git-internals
```

Run the solution:
```bash
cargo run --bin sol-sha1 -p kata-28-git-internals
```
