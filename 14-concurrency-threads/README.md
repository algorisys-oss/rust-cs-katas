# Module 14: Concurrency and Threads

> "Fearless concurrency" is one of Rust's most celebrated features.
> The compiler prevents data races at compile time — no other mainstream
> language can make this guarantee.
>
> This module draws heavily on Mara Bos' *Rust Atomics and Locks* (O'Reilly, 2023),
> the definitive guide to concurrency primitives in Rust.

---

## First Principles: What Is Concurrency?

Concurrency means multiple things happening at the same time (or appearing to).
Your computer runs hundreds of tasks simultaneously — a web browser, a text editor,
a music player. How?

### Processes vs Threads

```
  PROCESS A                    PROCESS B
 ┌──────────────────┐        ┌──────────────────┐
 │  Code             │        │  Code             │
 │  Stack            │        │  Stack            │
 │  Heap (private)   │        │  Heap (private)   │
 │  File descriptors │        │  File descriptors │
 └──────────────────┘        └──────────────────┘
       ▲                            ▲
       │  Separate memory spaces    │
       │  Cannot see each other's   │
       │  data without IPC          │
       └────────────────────────────┘

  PROCESS with THREADS
 ┌─────────────────────────────────────────┐
 │  Shared: Code, Heap, File descriptors   │
 │                                         │
 │  ┌─────────┐  ┌─────────┐  ┌─────────┐ │
 │  │ Thread 1│  │ Thread 2│  │ Thread 3│ │
 │  │ Stack   │  │ Stack   │  │ Stack   │ │
 │  └─────────┘  └─────────┘  └─────────┘ │
 │       ▲             ▲            ▲      │
 │       └─── Each has own stack ───┘      │
 └─────────────────────────────────────────┘
```

- **Process**: an isolated program with its own memory. Processes cannot
  directly read each other's data.
- **Thread**: a lightweight unit of execution *within* a process. Threads
  share the same heap memory, which makes them fast — but also dangerous
  if you are not careful about who reads and writes what.

The fundamental problem of threading: **shared mutable state**.
If two threads write to the same memory at the same time, you get a
**data race** — undefined behavior that causes crashes, corruption,
or wrong results.

Most languages (C, C++, Java, Python, Go) leave it up to the programmer
to avoid data races. Rust prevents them **at compile time**.

---

## Spawning Threads: `std::thread::spawn`

```rust
use std::thread;

let handle = thread::spawn(|| {
    println!("Hello from a new thread!");
});

// Wait for the thread to finish
handle.join().unwrap();
```

`thread::spawn` takes a closure and returns a `JoinHandle<T>`.
Calling `.join()` blocks the current thread until the spawned thread finishes,
and returns the value the closure produced.

```
  Main thread              Spawned thread
  ─────┬─────              ──────┬──────
       │                         │
       │── spawn() ─────────────►│
       │                         │ (runs closure)
       │                         │
       │◄── join() ──────────────│ (returns result)
       │                         ╳ (thread ends)
       ▼
```

### Why `move` Is Required

Threads can outlive the scope that created them. Rust needs to guarantee
that any data the thread uses will live long enough. The `move` keyword
transfers ownership of captured variables into the closure:

```rust
let name = String::from("Alice");

thread::spawn(move || {
    // `name` is MOVED into this closure — the thread now owns it
    println!("Hello, {}!", name);
});

// `name` is no longer available here — it was moved
```

Without `move`, the closure would try to *borrow* `name`. But the borrow
might outlive `name` if the main thread drops it first. The compiler
rejects this — no dangling references, ever.

### Scoped Threads: `std::thread::scope`

Rust 1.63 introduced scoped threads, which *can* borrow from the parent:

```rust
let data = vec![1, 2, 3, 4];

thread::scope(|s| {
    s.spawn(|| {
        // We can borrow `data` here — the scope guarantees
        // all threads finish before `data` is dropped
        println!("sum = {}", data.iter().sum::<i32>());
    });
}); // <-- All scoped threads are joined here automatically
```

Scoped threads solve the `move` problem: the scope guarantees all threads
complete before the borrowed data goes out of scope.

---

## Send and Sync: Compile-Time Thread Safety

Rust's "fearless concurrency" comes from two marker traits:

- **`Send`**: a type is safe to *transfer* to another thread.
  Most types are Send. `Rc<T>` is NOT Send (its reference count is not atomic).
- **`Sync`**: a type is safe to *share references* between threads.
  `T` is Sync if `&T` is Send. `Mutex<T>` is Sync (because locking
  controls access). `Cell<T>` is NOT Sync (interior mutability without locking).

```
  Send: Can I give ownership to another thread?
  ┌─────────┐    move    ┌─────────┐
  │ Thread A │ ────────► │ Thread B │   OK if T: Send
  └─────────┘            └─────────┘

  Sync: Can multiple threads hold &T at the same time?
  ┌─────────┐   &data    ┌─────────┐
  │ Thread A │ ◄────────►│ Thread B │   OK if T: Sync
  └─────────┘            └─────────┘
```

The compiler automatically enforces these. If you try to send a non-Send
type to another thread, you get a compile error — not a runtime crash.

> "In Rust, data races are compile errors, not runtime bugs."
> — Mara Bos, *Rust Atomics and Locks*, Chapter 1

---

## Mutex<T>: Mutual Exclusion

A `Mutex` (mutual exclusion) protects data so only one thread can access
it at a time:

```rust
use std::sync::Mutex;

let m = Mutex::new(0);

{
    let mut num = m.lock().unwrap(); // Lock the mutex
    *num = 42;                        // Modify the data
} // <-- MutexGuard is dropped here, automatically unlocking

// RAII: the lock is released when the guard goes out of scope.
// No manual "unlock" call needed — you can't forget!
```

```
  Thread A            Mutex              Thread B
  ────┬────          ┌─────┐            ────┬────
      │              │ data│                │
      │── lock() ──►│█████│                │
      │  (acquired)  │     │                │
      │  modify data │     │── lock() ──►  BLOCKS
      │              │     │                │ (waiting)
      │── drop ────►│     │                │
      │  (released)  │     │◄── acquired ──│
      │              │     │   modify data  │
      │              │     │── drop ──────►│
      ▼              └─────┘               ▼
```

### Arc<T>: Atomic Reference Counting

`Rc<T>` is for single-threaded reference counting. For multiple threads,
you need `Arc<T>` — same idea, but the reference count is updated atomically
(thread-safe).

```rust
use std::sync::Arc;

let data = Arc::new(vec![1, 2, 3]);
let data_clone = Arc::clone(&data); // Increment atomic refcount

thread::spawn(move || {
    println!("{:?}", data_clone); // Thread owns its Arc handle
});
```

### The Arc<Mutex<T>> Pattern

To share *mutable* data across threads, combine them:

```rust
use std::sync::{Arc, Mutex};
use std::thread;

let counter = Arc::new(Mutex::new(0));
let mut handles = vec![];

for _ in 0..10 {
    let counter = Arc::clone(&counter);
    let handle = thread::spawn(move || {
        let mut num = counter.lock().unwrap();
        *num += 1;
    });
    handles.push(handle);
}

for handle in handles {
    handle.join().unwrap();
}

println!("Result: {}", *counter.lock().unwrap()); // 10
```

```
  Arc<Mutex<T>> — shared ownership of protected data

  Arc ──────► Arc ──────► Arc
   │           │           │
   └─────┬─────┘           │
         ▼                 ▼
     ┌────────────────────────┐
     │     Mutex<counter>     │
     │   ┌──────────────┐    │
     │   │  data: usize  │    │
     │   └──────────────┘    │
     └────────────────────────┘
```

---

## Channels: Message Passing

An alternative to shared state is **message passing**: threads communicate
by sending values through channels.

```rust
use std::sync::mpsc;
use std::thread;

let (tx, rx) = mpsc::channel();

thread::spawn(move || {
    tx.send("hello from thread!").unwrap();
});

let msg = rx.recv().unwrap();
println!("{}", msg);
```

`mpsc` = **m**ultiple **p**roducer, **s**ingle **c**onsumer.
You can clone the sender (`tx.clone()`) to have many threads sending
to one receiver.

```
  Producer 1 ──► tx.clone() ──┐
                               │
  Producer 2 ──► tx.clone() ──┼──► Channel ──► rx ──► Consumer
                               │
  Producer 3 ──► tx.clone() ──┘

  Many senders, one receiver.
  Values are moved through the channel — ownership is transferred.
```

### Pipelines

Channels can be chained to form processing pipelines:

```
  Stage 1          Stage 2          Stage 3
  ┌──────┐  ch1   ┌──────┐  ch2   ┌──────┐
  │ read │──────►│double│──────►│format│──► output
  └──────┘        └──────┘        └──────┘
```

Each stage runs in its own thread, processing data as it arrives.

---

## Deadlock

A deadlock occurs when two or more threads are waiting for each other,
and none can proceed:

```
  Thread A: locks Mutex 1, waits for Mutex 2
  Thread B: locks Mutex 2, waits for Mutex 1

  Both wait forever. The program hangs.
```

How to avoid deadlocks:
1. **Lock ordering**: always acquire locks in the same order.
2. **Minimize lock scope**: hold locks for as short a time as possible.
3. **Use channels**: message passing avoids shared locks entirely.
4. **Use `try_lock()`**: returns immediately if the lock is held.

Rust prevents *data races* at compile time, but it does NOT prevent
deadlocks. Deadlocks are a logic error, not a memory safety issue.

---

## Spawning Child Processes: `std::process::Command`

In C, you use `fork()` + `exec()` to spawn a child process.
In Rust, `std::process::Command` provides a safe, ergonomic API:

```rust
use std::process::Command;

let output = Command::new("echo")
    .arg("hello")
    .output()
    .expect("failed to execute");

println!("{}", String::from_utf8_lossy(&output.stdout));
```

This is the Rust equivalent of fork/exec — no unsafe code, no manual
memory management, no zombie processes to worry about.

---

## Key Takeaways

1. **Threads share memory** — that is both their power and their danger.
2. **`move` closures** transfer ownership into the thread.
3. **Scoped threads** let you borrow from the parent safely.
4. **Send + Sync** are enforced by the compiler — data races are impossible.
5. **Mutex** protects shared data; **Arc** enables shared ownership across threads.
6. **Channels** offer message-passing as an alternative to shared state.
7. **Deadlocks** are still possible — they are logic errors, not memory errors.
8. **`Command`** replaces fork/exec with a safe API.

---

## Further Reading

- Mara Bos, *Rust Atomics and Locks* (O'Reilly, 2023) — Chapters 1-4
- The Rust Programming Language, Chapter 16: "Fearless Concurrency"
- Jon Gjengset, *Crust of Rust: Atomics and Memory Ordering* (YouTube)
