# Module 13: File I/O

## What Is a File?

A file is a **named sequence of bytes** stored on persistent storage (disk, SSD).
That's it. Whether it's a text document, an image, or a compiled program, the
storage device sees them all the same way: bytes, one after another, with a name
so you can find them again.

```
  Persistent Storage (disk)
  ┌─────────────────────────────────────────────┐
  │  "hello.txt"                                │
  │  ┌──┬──┬──┬──┬──┬──┬──┬──┬──┬──┬──┬──┬──┐  │
  │  │48│65│6C│6C│6F│2C│20│77│6F│72│6C│64│0A│  │
  │  └──┴──┴──┴──┴──┴──┴──┴──┴──┴──┴──┴──┴──┘  │
  │   H  e  l  l  o  ,     w  o  r  l  d  \n   │
  └─────────────────────────────────────────────┘
```

The operating system provides the **file system** — a tree of directories and
files that maps human-readable names to byte sequences on disk.

## File Descriptors (Unix Concept)

When a program opens a file, the OS kernel creates a **file descriptor** — a
small integer that acts as a handle to the open file. Your program never touches
the disk directly; it asks the kernel via system calls (`read`, `write`, `close`)
using the file descriptor number.

```
  Your Rust Program            Kernel
  ┌──────────────┐         ┌──────────────────────────┐
  │ let f = File │         │  File Descriptor Table    │
  │   ::open()   │────────>│  ┌────┬─────────────────┐ │
  │              │  fd=3   │  │ 0  │ stdin            │ │
  │ f.read(buf)  │────────>│  │ 1  │ stdout           │ │
  │              │         │  │ 2  │ stderr           │ │
  │ drop(f)      │────────>│  │ 3  │ hello.txt ←──── │ │
  │  (close)     │         │  └────┴─────────────────┘ │
  └──────────────┘         └──────────────────────────┘
                                        │
                                        v
                                   ┌─────────┐
                                   │  Disk   │
                                   └─────────┘
```

Every Unix process starts with three open descriptors:
- **0 (stdin)** — standard input
- **1 (stdout)** — standard output
- **2 (stderr)** — standard error

Rust wraps file descriptors in safe types (`File`, `Stdin`, `Stdout`) so you
never deal with raw integers. When a `File` value is dropped, Rust automatically
calls `close` on the descriptor — no resource leaks.

## The "Everything Is a File" Philosophy

Unix treats many things as files: terminals, pipes, network sockets, even
hardware devices. They all share the same `read`/`write` interface. Rust embraces
this with the `Read` and `Write` traits — any type implementing these traits
can be used wherever byte I/O is needed.

## std::fs — File System Operations

The `std::fs` module provides high-level functions for common operations:

```rust
use std::fs;

// Read entire file into a String
let content = fs::read_to_string("hello.txt")?;

// Write a string to a file (creates or overwrites)
fs::write("output.txt", "Hello, world!\n")?;

// Open for reading (returns File handle)
let file = fs::File::open("data.bin")?;

// Create for writing (returns File handle)
let file = fs::File::create("new.txt")?;
```

`read_to_string` and `write` are convenience functions — great for small files.
For large files or fine-grained control, use `File::open` / `File::create` with
the `Read` and `Write` traits.

## std::io — The Read and Write Traits

These are the core I/O traits. Any type that implements them can do byte-level
I/O:

```rust
use std::io::{Read, Write};

// Read trait — pull bytes from a source
trait Read {
    fn read(&mut self, buf: &mut [u8]) -> io::Result<usize>;
    // + many provided methods: read_to_string, read_exact, bytes, ...
}

// Write trait — push bytes to a destination
trait Write {
    fn write(&mut self, buf: &[u8]) -> io::Result<usize>;
    fn flush(&mut self) -> io::Result<()>;
    // + many provided methods: write_all, write_fmt, ...
}
```

Implementors include `File`, `TcpStream`, `Vec<u8>`, `&[u8]`, `Stdin`,
`Stdout`, and more. Write a function that takes `impl Read` and it works with
files, network sockets, or in-memory buffers equally.

## Buffered vs Unbuffered I/O

Every `read()` or `write()` call is a **system call** — a context switch to the
kernel. System calls are expensive (hundreds of nanoseconds each). If you read
one byte at a time from a file, you make one syscall per byte. Terrible.

**Buffered I/O** reads a large chunk into an in-memory buffer, then serves
small reads from that buffer. Far fewer syscalls.

```
  Unbuffered (slow)                 Buffered (fast)
  ┌──────────┐                     ┌──────────┐
  │ Program  │ read(1 byte)        │ Program  │ read(1 byte)
  │          │──────────> Kernel   │          │──> Buffer ──> (already there!)
  │          │ read(1 byte)        │          │ read(1 byte)
  │          │──────────> Kernel   │          │──> Buffer ──> (already there!)
  │          │ read(1 byte)        │          │ ...
  │          │──────────> Kernel   │          │ (buffer empty)
  │          │ ...                 │          │──────────> Kernel (read 8KB)
  └──────────┘                     └──────────┘
  1000 bytes = 1000 syscalls       1000 bytes = 1 syscall
```

```rust
use std::io::BufReader;
use std::fs::File;

let file = File::open("big.txt")?;
let reader = BufReader::new(file);  // wraps file in 8KB buffer
```

### BufRead Trait

`BufReader` implements the `BufRead` trait, which adds line-oriented methods:

```rust
use std::io::BufRead;

for line in reader.lines() {
    let line = line?;   // each line is a Result<String>
    println!("{}", line);
}
```

### BufWriter

Same idea for output — batches small writes into fewer syscalls:

```rust
use std::io::BufWriter;

let file = File::create("output.txt")?;
let mut writer = BufWriter::new(file);
// Many small writes are buffered, then flushed in bulk
```

```
  Buffered I/O Stack
  ┌─────────────────────────┐
  │  Your code              │  reader.read_line(&mut s)
  ├─────────────────────────┤
  │  BufReader (8KB buffer) │  serves from buffer
  ├─────────────────────────┤
  │  File (file descriptor) │  read() syscall when buffer empty
  ├─────────────────────────┤
  │  Kernel / Disk          │  actual I/O
  └─────────────────────────┘
```

## Path and PathBuf

File paths differ across platforms (`/home/user/file` vs `C:\Users\file`).
Rust provides cross-platform path types:

- **`Path`** — borrowed reference to a path (like `&str`)
- **`PathBuf`** — owned path (like `String`)

```rust
use std::path::{Path, PathBuf};

let p = Path::new("/home/user/docs");
let file = p.join("notes.txt");  // returns PathBuf
assert_eq!(file, PathBuf::from("/home/user/docs/notes.txt"));

// Useful methods
p.exists();
p.is_file();
p.is_dir();
p.extension();     // Some("txt")
p.file_name();     // Some("notes.txt")
p.parent();        // Some("/home/user/docs")
```

## Error Handling: std::io::Result

All I/O operations can fail. Rust uses `std::io::Result<T>`, which is a type
alias:

```rust
type Result<T> = std::result::Result<T, std::io::Error>;
```

`io::Error` contains an `ErrorKind` enum (NotFound, PermissionDenied,
AlreadyExists, etc.) and optionally an OS error code.

```rust
use std::io;

fn read_config() -> io::Result<String> {
    let content = std::fs::read_to_string("config.toml")?;  // ? propagates
    Ok(content)
}

// Handle specific errors
match std::fs::read_to_string("missing.txt") {
    Ok(s) => println!("Got: {}", s),
    Err(e) if e.kind() == io::ErrorKind::NotFound => {
        println!("File not found, using defaults");
    }
    Err(e) => return Err(e),
}
```

## Binary vs Text Mode

At the byte level, there is no difference — a file is always bytes. The
distinction is in **interpretation**:

- **Text mode**: bytes are decoded as characters (UTF-8 in Rust). Line endings
  may be `\n` (Unix) or `\r\n` (Windows). `read_to_string` validates UTF-8.
- **Binary mode**: bytes are just bytes. Use `read` / `read_to_end` to get
  `Vec<u8>`. No encoding assumptions.

Rust does not silently convert line endings (unlike C's `fopen` on Windows).
You always get the raw bytes. This is a feature — no surprises.

## Seeking

For random access within a file, use the `Seek` trait:

```rust
use std::io::{Seek, SeekFrom};

file.seek(SeekFrom::Start(100))?;      // jump to byte 100
file.seek(SeekFrom::Current(-10))?;    // back up 10 bytes
file.seek(SeekFrom::End(0))?;          // jump to end (get file size)
```

Sequential files (pipes, sockets, stdin) are not seekable — `seek` returns an
error. Only regular files on disk support random access.

## Key References

- **Steve Klabnik & Carol Nichols** — *The Rust Programming Language*, Chapter 12
  (building a CLI tool with file I/O) is the model for our `wc` kata.
- **Andrew Gallant** (BurntSushi) — ripgrep's file handling patterns: buffered
  reading, memory-mapped files, cross-platform path handling.
- **Jon Gjengset** — *Crust of Rust* episodes on I/O and error handling.

## Exercises

| Kata | What you build | Key concepts |
|------|---------------|--------------|
| `wc` | Word/line/byte counter | String processing, formatted output |
| `hexdump` | Hex dump formatter | Binary data, byte formatting, ASCII |
| `todo_app` | In-memory todo list with serialization | Structs, parsing, serialize/deserialize |

Run exercises:
```bash
cargo run --bin ex-wc -p kata-13-file-io
cargo run --bin ex-hexdump -p kata-13-file-io
cargo run --bin ex-todo-app -p kata-13-file-io
```

Check solutions:
```bash
cargo run --bin sol-wc -p kata-13-file-io
cargo run --bin sol-hexdump -p kata-13-file-io
cargo run --bin sol-todo-app -p kata-13-file-io
```
