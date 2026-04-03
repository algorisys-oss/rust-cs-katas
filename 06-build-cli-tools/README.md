# Module 06: Build CLI Tools

> "This is the Unix philosophy: Write programs that do one thing and do it well.
> Write programs to work together. Write programs to handle text streams,
> because that is a universal interface." -- Doug McIlroy

In this module, you build four real Unix tools from scratch in Rust: `wc`, `grep`,
`head`, and `uniq`. These are some of the most-used commands in any programmer's
daily workflow, and implementing them teaches you how data flows through Unix
pipelines, how Rust handles I/O and errors, and why Rust is arguably the best
language for CLI tools today.

Andrew Gallant (BurntSushi), the creator of ripgrep -- the fastest grep replacement
in existence -- has shown that Rust's zero-cost abstractions, strong type system,
and excellent standard library make it ideal for building command-line tools that
are both correct and fast.

---

## The Unix Philosophy

Unix tools follow three rules:

1. **Do one thing well** -- `wc` counts, `grep` searches, `head` truncates
2. **Compose through pipes** -- stdout of one program feeds stdin of the next
3. **Text is the universal interface** -- lines of text connect everything

Here is how a pipeline works:

```
  ┌──────────┐    pipe    ┌──────────┐    pipe    ┌──────────┐
  │  cat      │ ────────> │  grep    │ ────────> │  wc -l   │
  │  file.txt │  stdout   │  "error" │  stdout   │          │
  └──────────┘  ──────>   └──────────┘  ──────>   └──────────┘
                 stdin                    stdin

  Reads file      Filters lines         Counts remaining
  line by line    containing "error"    lines
```

Each tool reads from **stdin** (standard input), processes data, and writes to
**stdout** (standard output). Errors go to **stderr** (standard error) so they
don't pollute the data stream.

In Rust, these three streams are:

```rust
use std::io::{stdin, stdout, stderr};

let input  = stdin();      // Read from user/pipe
let output = stdout();     // Write data
let errors = stderr();     // Write error messages
```

---

## Command-Line Arguments: std::env::args()

Every CLI tool needs to read its arguments. In Rust, `std::env::args()` returns
an **iterator** over the command-line arguments:

```rust
use std::env;

fn main() {
    let args: Vec<String> = env::args().collect();
    // args[0] = program name (e.g., "./mini_grep")
    // args[1] = first argument (e.g., "pattern")
    // args[2] = second argument (e.g., "filename")
}
```

Why an iterator? Because Rust avoids allocating a `Vec` unless you ask for it.
You can process arguments lazily:

```rust
let filename = env::args().nth(1).expect("Usage: tool <filename>");
```

---

## Error Handling: Result<T, E> and the ? Operator

This is THE Rust way to handle errors. No exceptions, no error codes, no null
pointers. Just types.

### What is Result?

`Result` is an enum with exactly two variants:

```rust
enum Result<T, E> {
    Ok(T),    // Success -- holds the value
    Err(E),   // Failure -- holds the error
}
```

Every function that can fail returns a `Result`. The compiler **forces** you to
handle it -- you cannot accidentally ignore an error.

```rust
use std::fs;

fn read_config() -> Result<String, std::io::Error> {
    let contents = fs::read_to_string("config.txt")?;  // ? = early return on error
    Ok(contents)
}
```

### The ? Operator: Early Return on Error

The `?` operator is syntactic sugar for "if this is an `Err`, return it
immediately; if it's `Ok`, unwrap the value and continue."

```
  fn do_work() -> Result<Output, Error> {
      let file = open_file()?;     ──┐
      let data = read_data(file)?;   │  If any step fails,
      let result = parse(data)?;     │  the error propagates
      Ok(result)                     │  up to the caller
  }                                ──┘

  Control flow with ?:

  open_file()
      │
      ├── Ok(file)  ──> continue to read_data()
      │                      │
      │                      ├── Ok(data) ──> continue to parse()
      │                      │                     │
      │                      │                     ├── Ok(result) ──> return Ok(result)
      │                      │                     │
      │                      │                     └── Err(e) ──> return Err(e)
      │                      │
      │                      └── Err(e) ──> return Err(e)
      │
      └── Err(e) ──> return Err(e)
```

### The From Trait for Error Conversion

The `?` operator automatically converts error types using the `From` trait.
If your function returns `Result<T, Box<dyn std::error::Error>>`, then `?`
works with **any** error type:

```rust
use std::io;
use std::num::ParseIntError;

fn process() -> Result<i32, Box<dyn std::error::Error>> {
    let text = std::fs::read_to_string("number.txt")?;  // io::Error -> Box<dyn Error>
    let n: i32 = text.trim().parse()?;                   // ParseIntError -> Box<dyn Error>
    Ok(n * 2)
}
```

### .unwrap() vs ?

| Context       | Use          | Why                                        |
|---------------|--------------|--------------------------------------------|
| Tests         | `.unwrap()`  | Failure means a bug -- panic is correct    |
| Examples      | `.unwrap()`  | Keep code short, crash is fine             |
| Production    | `?`          | Propagate errors to caller for handling    |
| Prototyping   | `.unwrap()`  | Move fast, fix later                       |

---

## File I/O in Rust

### The Simple Way: Read the Whole File

```rust
use std::fs;

let contents = fs::read_to_string("file.txt")?;
// `contents` is a String with the entire file in memory
```

Good for small files. Bad for a 10 GB log file.

### The Efficient Way: Buffered Reading

```rust
use std::fs::File;
use std::io::{BufRead, BufReader};

let file = File::open("file.txt")?;
let reader = BufReader::new(file);

for line in reader.lines() {
    let line = line?;          // Each line is a Result<String, io::Error>
    println!("{}", line);
}
```

Why `BufReader`? Without it, every `.read()` call is a system call to the OS
kernel. `BufReader` reads a large chunk (8 KB by default) into an in-memory
buffer, then serves lines from the buffer. Far fewer system calls.

```
  Without BufReader:                With BufReader:

  Program    Kernel                 Program    Buffer     Kernel
  ──────── ────────                 ──────── ────────── ────────
  read(1B) -> syscall               read(1B) -> buffer
  read(1B) -> syscall               read(1B) -> buffer
  read(1B) -> syscall               read(1B) -> buffer
  read(1B) -> syscall               ...        (8192 reads from buffer)
  ...                                          -> syscall (refill 8KB)
  1000 reads = 1000 syscalls        1000 reads = 1 syscall
```

### The BufRead Trait

`BufRead` is a trait that provides line-oriented reading:

```rust
use std::io::BufRead;

trait BufRead: Read {
    fn lines(self) -> Lines<Self>;           // Iterator of Result<String>
    fn read_line(&mut self, buf: &mut String) -> Result<usize>;
}
```

Both `BufReader<File>` and `stdin().lock()` implement `BufRead`, so your code
works identically whether reading from a file or from a pipe.

### Path and PathBuf

Rust has dedicated types for file paths that handle OS differences:

```rust
use std::path::{Path, PathBuf};

let path = Path::new("/home/user/file.txt");  // borrowed, like &str
let owned = PathBuf::from("/home/user");       // owned, like String

println!("Extension: {:?}", path.extension()); // Some("txt")
println!("Parent: {:?}", path.parent());       // Some("/home/user")
```

---

## The CLI Tool Pattern

Every tool you build follows this pattern:

```
  1. Parse arguments          std::env::args()
  2. Open input               File::open() or stdin()
  3. Read line by line         BufReader::lines()
  4. Process each line         Your logic here
  5. Write output              println!() or writeln!()
  6. Handle errors             Result + ? operator
  7. Exit with code            std::process::exit()
```

Exit codes tell the shell whether the tool succeeded:

```rust
use std::process;

process::exit(0);   // Success
process::exit(1);   // General error
process::exit(2);   // Usage error (wrong arguments)
```

In a pipeline, a non-zero exit code can stop the whole chain.

---

## What You Will Build

| Exercise     | Models       | Key Concepts                            |
|--------------|--------------|-----------------------------------------|
| `mini_wc`   | `wc`         | Counting lines, words, chars, bytes     |
| `mini_grep`  | `grep`       | Pattern matching, line filtering        |
| `mini_head`  | `head/tail`  | Slicing text, byte vs line counting     |
| `mini_uniq`  | `uniq`       | Adjacent dedup, counting, filtering     |

In the exercises, you implement the **core logic as pure functions** -- no I/O,
no argument parsing. This makes the functions testable and composable. In a real
CLI tool, you would wire these functions to stdin/stdout/files, but separating
the logic from the I/O is what makes good tools great.

---

## Running the Exercises

```bash
# Run exercise (with todo!() stubs -- watch tests fail, then implement)
cargo run --bin ex-mini-wc -p kata-06-build-cli-tools

# Run solution (all tests passing)
cargo run --bin sol-mini-wc -p kata-06-build-cli-tools

# Run all tests for this module
cargo test -p kata-06-build-cli-tools
```

---

## References

- Andrew Gallant, "ripgrep" -- https://github.com/BurntSushi/ripgrep
- The Rust Programming Language, Ch. 12: "An I/O Project" (Steve Klabnik & Carol Nichols)
- Command Line Applications in Rust -- https://rust-cli.github.io/book/
