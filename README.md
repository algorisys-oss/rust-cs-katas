# Rust CS Katas — Systems Programming from First Principles

**39 modules. From "what is a computer" to building a database, ray tracer, and neural network — all in Rust.**

A ground-up Rust systems programming curriculum designed for absolute beginners who want deep, intuitive understanding of how computers actually work. No prior programming experience required.

## Why Rust?

Rust gives you the same power as C — direct control over memory, zero-cost abstractions, systems-level performance — but with a compiler that catches entire categories of bugs *before* your code runs. When you write Rust, the borrow checker forces you to think clearly about ownership, lifetimes, and data flow. These aren't just Rust concepts — they're systems programming concepts that C leaves implicit and dangerous.

This tutorial doesn't just teach Rust syntax. It teaches **systems thinking** — the ability to reason about memory layouts, data flow, and performance — with a compiler that guides you every step of the way.

## What You'll Build

| Project | Module | What You'll Learn |
|---------|--------|-------------------|
| Binary converter | 00 | How computers represent numbers |
| CLI tools (wc, grep) | 06 | Command-line args, file I/O, error handling |
| Memory allocator | 11 | Arena and pool allocators, `unsafe` Rust |
| Bytecode VM | 12 | Fetch-decode-execute, enum dispatch |
| Hash table | 21 | The world's most useful data structure |
| Text editor | 27 | Gap buffers, terminal raw mode |
| Git internals | 28 | SHA-1 hashing, content-addressable storage |
| Key-value database | 24 | B-trees, persistence, crash recovery |
| SQL engine | 25 | Tokenizer, recursive descent parser |
| HTTP server | 17 | TCP sockets, protocol parsing, thread pools |
| Ray tracer | 35 | 3D vector math, Phong lighting, reflections |
| Neural network | 37 | Matrix math, backpropagation, gradient descent |

## Prerequisites

- A Linux machine (or WSL on Windows, or macOS)
- Basic computer literacy (using a terminal, editing text files)
- **No programming experience required** — Module 00 starts from binary

## Quick Start

```bash
# Install Rust
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh

# Clone and start
git clone <repo-url>
cd rust-cs-katas

# Start with Module 00
cd 00-how-computers-work
cat README.md                                              # Read the lesson
cargo run --bin ex-binary-printer                          # Run the exercise
# Edit exercises/binary_printer.rs — fill in the TODOs
cargo run --bin ex-binary-printer                          # See your tests pass
cargo test                                                 # Run all tests
```

## How Each Module Works

```
Every module:
┌─────────────────────────────────────────────────┐
│  README.md     — Concept notes, diagrams,       │
│                  first-principles explanations   │
│  exercises/    — Rust files with todo!() stubs   │
│                  (your job: fill them in)        │
│  solutions/    — Reference implementations       │
│  Cargo.toml    — Build targets for exercises     │
└─────────────────────────────────────────────────┘

Workflow:
  1. Read the README (understand the concept)
  2. Edit the exercise file (fill in TODOs)
  3. cargo run --bin ex-<name>  (run your code, see pass/fail)
  4. cargo test  (run all tests for the module)
  5. Compare with solutions/ when stuck
```

## Curriculum (39 Modules, 6 Phases)

### Phase 1: Foundations (Modules 00–05)
| # | Module | Key Concepts | Exercises |
|---|--------|-------------|-----------|
| 00 | How Computers Work | Binary, CPU, fetch-decode-execute | 2 |
| 01 | Setup & First Program | rustup, cargo, println!, compilation via LLVM | 2 |
| 02 | Types, Variables & Operators | i32/f64/bool/char, no implicit casts, overflow behavior | 3 |
| 03 | Control Flow | if-as-expression, match, for-in iterators, pattern matching | 4 |
| 04 | Functions & Program Structure | Modules, pub/use, expression returns, closures preview | 3 |
| 05 | Tool Mastery | cargo clippy/miri/fmt/doc, rust-gdb, benchmarking | 3 |

### Phase 2: Ownership & Memory (Modules 06–11)
| # | Module | Key Concepts | Exercises |
|---|--------|-------------|-----------|
| 06 | Build: CLI Tools | std::env::args, Result/?, BufRead, pipes | 4 |
| 07 | Ownership, Borrowing & References | Move semantics, &/&mut, borrow checker, slices, String/&str | 5 |
| 08 | Heap, Box & Smart Pointers | Box, Vec, Rc, Arc, RefCell, Drop trait, RAII | 4 |
| 09 | Structs, Enums & Pattern Matching | Algebraic data types, Option, derive macros, match | 3 |
| 10 | Traits, Generics & Closures | Trait bounds, Fn/FnMut/FnOnce, impl/dyn Trait | 3 |
| 11 | Build: Allocator | Arena, pool, stack allocators, unsafe, GlobalAlloc | 3 |

### Phase 3: Data Structures & Algorithms (Modules 12–23)
| # | Module | Key Concepts | Exercises |
|---|--------|-------------|-----------|
| 12 | Build: Bytecode VM | Enum opcodes, match dispatch, stack machine | 2 |
| 13 | File I/O | std::fs, Path/PathBuf, BufReader/BufWriter | 3 |
| 14 | Concurrency & Threads | std::thread, mpsc, Arc<Mutex<T>>, Send/Sync | 3 |
| 15 | Build: Mini Shell | std::process::Command, tokenizer, pipes | 2 |
| 16 | Network & Socket Programming | TcpListener, TcpStream, UdpSocket | 3 |
| 17 | Build: HTTP Server | HTTP parsing, thread pool, static files | 2 |
| 18 | Recursion & Algorithmic Thinking | Base cases, Big-O, divide and conquer | 5 |
| 19 | Linked Lists | Option<Box<Node>>, why Rust makes this hard | 3 |
| 20 | Stacks & Queues | Vec as stack, VecDeque, expression evaluation | 3 |
| 21 | Hash Tables | Build from scratch, HashMap/HashSet, Hash/Eq traits | 3 |
| 22 | Sorting & Searching | sort/sort_by, binary_search, Ord trait | 2 |
| 23 | Trees & Heaps | BST, AVL, BinaryHeap, tries | 3 |

### Phase 4: Building Real Systems (Modules 24–31)
| # | Module | Key Concepts | Exercises |
|---|--------|-------------|-----------|
| 24 | Build: Database | B-trees, disk pages, persistence | 2 |
| 25 | Build: SQL Engine | Tokenizer, parser, AST with enums | 2 |
| 26 | Text, Unicode & Encoding | char is Unicode, String is UTF-8, OsStr | 3 |
| 27 | Build: Text Editor | Gap buffer, raw terminal, crossterm | 2 |
| 28 | Git Internals | SHA-1, blobs/trees/commits | 2 |
| 29 | Graphs | Adjacency lists, BFS, DFS, Dijkstra, union-find | 3 |
| 30 | Memory Model & Unsafe Rust | Raw pointers, transmute, FFI, Pin/Unpin | 4 |
| 31 | Macros & Build System | macro_rules!, proc macros, build.rs, cfg | 3 |

### Phase 5: Applications & Capstone (Modules 32–38)
| # | Module | Key Concepts | Exercises |
|---|--------|-------------|-----------|
| 32 | Encryption & Security | Caesar, XOR, RSA, Diffie-Hellman | 2 |
| 33 | Graphics Programming | PPM, Bresenham's line, Mandelbrot | 3 |
| 34 | Image Manipulation | Convolution, blur, sharpen, edge detection | 1 |
| 35 | Ray Tracing & 3D Graphics | Vec3, operator overloading, Phong lighting | 2 |
| 36 | Date & Time | std::time, chrono, formatting | 1 |
| 37 | Machine Learning | Matrix ops, gradient descent, backpropagation | 2 |
| 38 | Capstone Project | Mini shell, HTTP server, or SQL database | 1 |

## Teaching Approach

- **First principles** — every concept is built from what's already known
- **Visuals for everything** — ASCII diagrams for ownership, memory layouts, data structures
- **Why before how** — understand the motivation before seeing the code
- **The borrow checker is your teacher** — exercises that make you fight it and win
- **Real systems** — build a text editor, database, and ray tracer, not toy examples
- **Tool mastery** — cargo clippy, miri, fmt taught alongside the code

## License

[MIT](LICENSE)
