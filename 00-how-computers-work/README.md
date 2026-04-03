# Module 00: How Computers Work

Before you write a single line of code, you need a mental model of the machine
your code runs on. This module builds that model from the ground up.

---

## What Is a Computer?

At its core, a computer is a machine that follows instructions. That's it.
Every video game, web browser, and AI chatbot boils down to a processor
following a long list of very simple instructions, billions of times per second.

A computer has four main parts:

```
                ┌─────────────────────────────────────────────┐
                │                COMPUTER                     │
                │                                             │
                │   ┌───────────┐         ┌──────────────┐   │
                │   │           │  BUS    │              │   │
                │   │    CPU    │◄───────►│     RAM      │   │
                │   │ (brains)  │         │ (short-term  │   │
                │   │           │         │   memory)    │   │
                │   └─────┬─────┘         └──────────────┘   │
                │         │                                   │
                │         │ BUS                               │
                │         │                                   │
                │   ┌─────▼─────┐         ┌──────────────┐   │
                │   │  Input/   │         │   Storage    │   │
                │   │  Output   │         │ (long-term   │   │
                │   │ (screen,  │         │   memory:    │   │
                │   │  keyboard)│         │  SSD / HDD)  │   │
                │   └───────────┘         └──────────────┘   │
                │                                             │
                └─────────────────────────────────────────────┘
```

### CPU (Central Processing Unit)

The CPU is the "brain." It can do exactly three things:

1. **Arithmetic** — add, subtract, multiply, compare numbers
2. **Move data** — copy values between memory and its own tiny workspace (registers)
3. **Make decisions** — jump to a different instruction based on a condition

That's it. Everything your computer does is built from these three primitives.

Inside the CPU there are **registers** — tiny, ultra-fast storage slots that hold
the values the CPU is currently working with. A typical CPU has 16-32 general-
purpose registers, each holding 64 bits (on a modern machine).

### RAM (Random Access Memory)

RAM is the computer's short-term memory. It's fast (nanoseconds to access) but
**volatile** — when you turn off the power, everything in RAM disappears.

Think of RAM as a giant array of numbered slots. Each slot holds one **byte**
(8 bits). The slot number is called an **address**.

```
    Address    Value (1 byte)
    ─────────────────────────
    0x0000     01101001
    0x0001     00001010
    0x0002     11110000
    0x0003     00000000
       ...        ...
    0xFFFF     10101010
```

A computer with 8 GB of RAM has roughly 8 billion of these slots.

### Storage (SSD / HDD)

Storage is long-term memory. It survives power-offs but is much slower than RAM
(microseconds for SSDs, milliseconds for hard drives). Your files, programs,
and operating system live here.

When you run a program, the OS copies it from storage into RAM, then tells the
CPU to start executing it.

### The Bus

The bus is the highway that connects everything. Data travels along the bus
between the CPU, RAM, storage, and I/O devices. Think of it as the wires that
carry electrical signals between components.

---

## The Fetch-Decode-Execute Cycle

The CPU runs in an endless loop:

```
    ┌──────────────────────────────────────────────────┐
    │                                                  │
    │   ┌─────────┐    ┌──────────┐    ┌───────────┐  │
    │   │  FETCH  │───►│  DECODE  │───►│  EXECUTE  │  │
    │   └─────────┘    └──────────┘    └───────────┘  │
    │        ▲                               │         │
    │        └───────────────────────────────┘         │
    │                                                  │
    └──────────────────────────────────────────────────┘
```

1. **Fetch** — Read the next instruction from RAM (the address is stored in a
   special register called the **program counter** or **instruction pointer**).

2. **Decode** — Figure out what the instruction means. Is it "add two numbers"?
   "Store a value in memory"? "Jump to a different instruction"?

3. **Execute** — Do it. Perform the arithmetic, move the data, or take the jump.

Then the program counter advances to the next instruction, and the cycle repeats.
A modern CPU does this billions of times per second (measured in GHz — a 3 GHz
CPU does roughly 3 billion cycles per second).

### Example

Suppose RAM contains these instructions starting at address 100:

```
    Address   Instruction           Meaning
    ──────────────────────────────────────────────────
    100       LOAD  R1, [200]       Copy value at address 200 into register R1
    101       LOAD  R2, [201]       Copy value at address 201 into register R2
    102       ADD   R3, R1, R2      R3 = R1 + R2
    103       STORE [202], R3       Copy R3 into address 202
```

And memory has:

```
    Address   Value
    ──────────────────
    200       5
    201       3
    202       0   (will become 8)
```

The CPU fetches instruction at 100, decodes it as "load from address 200 into
R1," executes it (R1 now holds 5). Moves to 101, loads 3 into R2. Moves to
102, adds them (R3 = 8). Moves to 103, stores 8 into address 202. Done — the
computer just added 5 + 3.

---

## Binary: The Language of Computers

### Why Binary?

Computers are built from transistors — tiny switches that are either **on** or
**off**. There's no "halfway." So the most natural number system for a computer
has exactly two digits: **0** (off) and **1** (on). This is **binary** (base 2).

### Number Systems

You already know **decimal** (base 10), which uses digits 0-9. Each position
represents a power of 10:

```
    Decimal number: 347

    Position:    2       1       0
    Power:       10^2    10^1    10^0
    Value:       100     10      1
    Digit:       3       4       7

    347 = 3*100 + 4*10 + 7*1
```

Binary works the same way, but with powers of **2**:

```
    Binary number: 1101

    Position:    3       2       1       0
    Power:       2^3     2^2     2^1     2^0
    Value:       8       4       2       1
    Digit:       1       1       0       1

    1101 = 1*8 + 1*4 + 0*2 + 1*1 = 13 (decimal)
```

**Hexadecimal** (base 16) uses digits 0-9 and letters A-F (where A=10, B=11,
C=12, D=13, E=14, F=15). Programmers love hex because each hex digit maps to
exactly 4 binary digits:

```
    Hex    Binary     Decimal
    ─────────────────────────
     0     0000         0
     1     0001         1
     2     0010         2
     3     0011         3
     4     0100         4
     5     0101         5
     6     0110         6
     7     0111         7
     8     1000         8
     9     1001         9
     A     1010        10
     B     1011        11
     C     1100        12
     D     1101        13
     E     1110        14
     F     1111        15
```

So the hex number `0xFF` is `11111111` in binary, which is `255` in decimal.
The hex number `0x2A` is `00101010` in binary, which is `42` in decimal.

### Converting Decimal to Any Base

The algorithm is simple: **repeatedly divide by the base and collect remainders
in reverse order.**

Example: convert 42 to binary (base 2):

```
    42 / 2 = 21  remainder 0
    21 / 2 = 10  remainder 1
    10 / 2 =  5  remainder 0
     5 / 2 =  2  remainder 1
     2 / 2 =  1  remainder 0
     1 / 2 =  0  remainder 1

    Read remainders bottom-to-top: 101010
    42 decimal = 101010 binary
```

Example: convert 255 to hex (base 16):

```
    255 / 16 = 15  remainder 15 (F)
     15 / 16 =  0  remainder 15 (F)

    Read bottom-to-top: FF
    255 decimal = FF hex
```

### Converting Any Base to Decimal

Multiply each digit by its positional value and sum:

```
    Binary 101010 to decimal:

    1*32 + 0*16 + 1*8 + 0*4 + 1*2 + 0*1 = 42
```

---

## Bits, Bytes, and Beyond

| Unit      | Size              | Example                          |
|-----------|-------------------|----------------------------------|
| Bit       | 1 or 0            | A single switch                  |
| Nibble    | 4 bits            | One hex digit (0-F)              |
| Byte      | 8 bits            | One ASCII character, values 0-255|
| Kilobyte  | 1,024 bytes       | A few paragraphs of text         |
| Megabyte  | 1,024 KB          | A high-res photo                 |
| Gigabyte  | 1,024 MB          | A short HD video                 |
| Terabyte  | 1,024 GB          | ~500 hours of HD video           |

**Why 1,024 instead of 1,000?** Because 1,024 = 2^10, and computers work in
powers of 2. (Note: storage manufacturers often use 1,000 to make their drives
look bigger.)

### How Many Values Can N Bits Represent?

With **n** bits, you can represent **2^n** distinct values:

```
    Bits    Values    Range (unsigned)
    ────────────────────────────────────
     1       2        0 to 1
     2       4        0 to 3
     4      16        0 to 15
     8     256        0 to 255
    16   65,536       0 to 65,535
    32   ~4 billion   0 to 4,294,967,295
    64   ~1.8 * 10^19 (a very large number)
```

This is why a `u8` in Rust holds values 0-255, and a `u32` holds values up to
about 4.3 billion.

---

## Counting Set Bits (Population Count)

A **set bit** is a bit whose value is 1. Counting set bits is a fundamental
operation in systems programming, used in hash tables, compression, error
detection, and many other places.

The simplest algorithm: check each bit one at a time.

```
    n = 13  (binary: 1101)

    Check bit 0:  1101 & 0001 = 1  (set)    count = 1
    Check bit 1:  1101 & 0010 = 0  (clear)  count = 1
    Check bit 2:  1101 & 0100 = 4  (set)    count = 2
    Check bit 3:  1101 & 1000 = 8  (set)    count = 3

    13 has 3 set bits.
```

In Rust, the `&` operator does bitwise AND, and `>> k` shifts bits right by k
positions. So `(n >> k) & 1` isolates bit k.

---

## Powers of Two

A number is a **power of two** if it has exactly one set bit:

```
    1    = 00000001   (power of 2)
    2    = 00000010   (power of 2)
    4    = 00000100   (power of 2)
    8    = 00001000   (power of 2)
    6    = 00000110   (NOT a power of 2 — two bits set)
    0    = 00000000   (NOT a power of 2 — zero bits set)
```

There's a clever trick: if `n` is a power of two, then `n & (n - 1) == 0`.

```
    n = 8:     1000
    n - 1 = 7: 0111
    n & (n-1): 0000  => power of two!

    n = 6:     0110
    n - 1 = 5: 0101
    n & (n-1): 0100  => NOT zero, so not a power of two
```

---

## What Is a Program?

A **program** is a file containing instructions that the CPU can execute. When
you write Rust code and compile it with `cargo build`, the compiler translates
your human-readable source code into **machine code** — the raw binary
instructions the CPU understands.

```
    Source code           Compiler         Machine code
    (human-readable)     ─────────►       (CPU-readable)

    fn add(a: i32,       rustc            01001000 10000011
           b: i32)                        11100100 00010000
       -> i32 {                           10001001 01111101
        a + b                             11111100 10001001
    }                                     01110101 11111000
                                          ...
```

The machine code is stored in a file (the **executable**). When you type
`cargo run`, the operating system loads that file into RAM and tells the CPU
to start executing it.

---

## What Is an Operating System?

The **operating system** (OS) is the first program that runs when you turn on
your computer. It manages everything:

- **Memory management** — decides which program gets which chunk of RAM
- **Process management** — runs multiple programs "at the same time" by rapidly
  switching between them (time-sharing)
- **File system** — organizes data on storage into files and directories
- **Hardware abstraction** — provides a uniform interface to keyboards, screens,
  network cards, etc., so programs don't need to know the hardware details
- **Security** — keeps programs isolated from each other so a buggy game can't
  corrupt your documents

```
    ┌──────────────────────────────────────────┐
    │           User Applications              │
    │  (browser, editor, games, your program)  │
    ├──────────────────────────────────────────┤
    │          Operating System                │
    │  (Linux, macOS, Windows)                 │
    │  - process scheduler                     │
    │  - memory manager                        │
    │  - file system                           │
    │  - device drivers                        │
    ├──────────────────────────────────────────┤
    │              Hardware                    │
    │  (CPU, RAM, SSD, GPU, keyboard, ...)     │
    └──────────────────────────────────────────┘
```

Programs talk to the OS through **system calls** (syscalls). When your Rust
program calls `println!`, it eventually makes a syscall asking the OS to write
bytes to the terminal. The OS checks that the request is valid, performs the
actual hardware operation, and returns control to your program.

---

## Memory Layout of a Running Program

When the OS loads your program into RAM, it organizes memory into sections:

```
    High addresses
    ┌──────────────────┐
    │      Stack       │  Local variables, function call frames
    │    (grows ↓)     │  Managed automatically
    ├──────────────────┤
    │        │         │
    │        ▼         │
    │                  │
    │        ▲         │
    │        │         │
    ├──────────────────┤
    │       Heap       │  Dynamic allocations (Box, Vec, String)
    │    (grows ↑)     │  Managed by the programmer (or Rust's ownership)
    ├──────────────────┤
    │    Data / BSS    │  Global and static variables
    ├──────────────────┤
    │      Code        │  Your compiled machine instructions
    │     (Text)       │
    └──────────────────┘
    Low addresses
```

You'll learn much more about the stack and heap in later modules. For now, just
know that your program's instructions and data live in different parts of RAM.

---

## Exercises

This module has two exercises:

1. **Binary Printer** (`exercises/binary_printer.rs`)
   - Convert integers to binary strings
   - Count set bits
   - Detect powers of two

2. **Base Converter** (`exercises/base_converter.rs`)
   - Convert between decimal, binary, and hexadecimal
   - Implement the "repeated division" algorithm
   - Implement the "positional multiplication" algorithm

Run exercises:
```bash
cargo run --bin ex-binary-printer -p kata-00-how-computers-work
cargo run --bin ex-base-converter -p kata-00-how-computers-work
```

Check solutions:
```bash
cargo run --bin sol-binary-printer -p kata-00-how-computers-work
cargo run --bin sol-base-converter -p kata-00-how-computers-work
```

Run standard tests:
```bash
cargo test -p kata-00-how-computers-work
```
