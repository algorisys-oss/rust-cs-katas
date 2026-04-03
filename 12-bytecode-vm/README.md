# Module 12: Bytecode Virtual Machine

## What Is a Virtual Machine?

A virtual machine (VM) is a program that pretends to be a computer. Instead of
executing instructions on real silicon, it reads made-up instructions from an
array and simulates their effects in software. That is the entire idea. Every
VM is just a program pretending to be hardware.

Why bother? Because when you invent your own instruction set, you control
everything: the instructions can be higher-level than real CPU instructions,
you get portability across platforms (write once, run anywhere), and you can
add safety checks that real hardware cannot enforce.

## Connecting to Module 00: Fetch-Decode-Execute

In Module 00 you learned the fundamental cycle that every CPU repeats
billions of times per second:

```
  +---------+     +---------+     +---------+
  |  FETCH  | --> | DECODE  | --> | EXECUTE |
  +---------+     +---------+     +---------+
       ^                               |
       +-------------------------------+
```

A bytecode VM does **exactly the same thing**, but in software:

1. **Fetch**: Read the instruction at `code[ip]`
2. **Decode**: Match on the opcode variant
3. **Execute**: Perform the operation (push, add, jump, etc.)
4. **Advance**: Move the instruction pointer forward
5. **Repeat** until HALT

The Rust dispatch loop is literally:

```rust
loop {
    match self.code[self.ip] {
        Op::Push(val) => self.stack.push(val),
        Op::Add       => { let b = self.pop(); let a = self.pop(); self.push(a + b); }
        Op::Halt      => break,
        // ... other opcodes ...
    }
    self.ip += 1;
}
```

That is the fetch-decode-execute cycle implemented in ~10 lines of Rust.

## Stack-Based vs Register-Based VMs

There are two main VM architectures:

### Stack-Based (what we build here)

Operations pop their inputs from a stack and push their results back on.
No need to name registers --- the stack is implicit.

```
  Program: Push 3, Push 4, Add
  
  Step 1: Push 3       Step 2: Push 4       Step 3: Add
  +-------+            +-------+            +-------+
  |       |            |   4   | <-- top    |   7   | <-- top
  |   3   | <-- top    |   3   |            |       |
  +-------+            +-------+            +-------+
```

**Real examples**: JVM (Java), CPython (Python), WebAssembly, Forth, PostScript

### Register-Based

Operations specify source and destination registers by name/number.
More like real CPU instructions.

```
  LOAD  R1, 3        ; R1 = 3
  LOAD  R2, 4        ; R2 = 4
  ADD   R3, R1, R2   ; R3 = R1 + R2 = 7
```

**Real examples**: Lua VM, Dalvik (old Android), most real CPUs

Stack-based VMs have simpler instruction encoding (fewer operands per
instruction) but need more instructions to do the same work. Register-based
VMs have more complex instructions but need fewer of them. We build a
stack-based VM because the code is simpler and the concepts are clearer.

## VM Architecture

Our VM has four components:

```
    code (instruction array)
    +-----+-----+-----+-----+-----+-----+-----+
    |Push3|Push4| Add |Print|Halt |     |     |
    +-----+-----+-----+-----+-----+-----+-----+
       0     1     2     3     4     5     6
                   ^
                   |
                   ip (instruction pointer)

    stack (operand stack)
    +-----+-----+-----+-----+-----+
    |  3  |  4  |     |     |     |
    +-----+-----+-----+-----+-----+
       0     1     2     3     4
                   ^
                   |
                   sp (stack pointer = stack.len())
```

- **code**: A `Vec<Op>` holding the program as a sequence of opcodes.
- **ip** (instruction pointer): Index of the next instruction to execute.
  Advances by 1 after each instruction, or jumps to a new address.
- **stack**: A `Vec<i64>` used as the operand stack. Values are pushed and
  popped as instructions execute.
- **output**: A `Vec<i64>` that captures values from `Print` instructions,
  so we can test programs without reading stdout.

## The Instruction Set

Our VM supports ~20 instructions, organized by category:

### Stack Operations
| Opcode     | Effect                                       |
|------------|----------------------------------------------|
| `Push(n)`  | Push integer `n` onto the stack              |
| `Pop`      | Remove the top value from the stack          |
| `Dup`      | Duplicate the top value on the stack         |

### Arithmetic
| Opcode | Effect                                            |
|--------|---------------------------------------------------|
| `Add`  | Pop two values, push their sum                    |
| `Sub`  | Pop two values, push `a - b` (second - top)       |
| `Mul`  | Pop two values, push their product                |
| `Div`  | Pop two values, push `a / b` (integer division)   |
| `Mod`  | Pop two values, push `a % b`                      |
| `Neg`  | Negate the top value                              |

### Comparison (results: 1 = true, 0 = false)
| Opcode | Effect                                            |
|--------|---------------------------------------------------|
| `Eq`   | Pop two values, push 1 if equal, else 0           |
| `Lt`   | Pop two values, push 1 if `a < b`, else 0         |
| `Gt`   | Pop two values, push 1 if `a > b`, else 0         |

### Logic (0 = false, nonzero = true)
| Opcode | Effect                                            |
|--------|---------------------------------------------------|
| `Not`  | Pop one value, push 1 if it was 0, else push 0    |
| `And`  | Pop two values, push 1 if both nonzero, else 0    |
| `Or`   | Pop two values, push 1 if either nonzero, else 0  |

### Control Flow
| Opcode    | Effect                                          |
|-----------|-------------------------------------------------|
| `Jmp(n)`  | Set ip to `n` (unconditional jump)              |
| `Jz(n)`   | Pop top; if it is 0, set ip to `n`              |
| `Jnz(n)`  | Pop top; if it is nonzero, set ip to `n`        |

### I/O and Control
| Opcode  | Effect                                            |
|---------|---------------------------------------------------|
| `Print` | Pop top value and append it to the output buffer  |
| `Halt`  | Stop execution                                    |

**Important convention for binary operations**: The first value popped is `b`
(the right operand), and the second value popped is `a` (the left operand).
So `Push(10), Push(3), Sub` computes `10 - 3 = 7`, not `3 - 10`.

```
  Sub operation:
  
  Before:          Pop b=3, Pop a=10:     Push a-b=7:
  +-------+        +-------+              +-------+
  |   3   | top    |       |              |   7   | top
  |  10   |        |       |              |       |
  +-------+        +-------+              +-------+
```

## Why Rust Enums Are Perfect for Opcodes

In C, opcodes are typically `#define` constants or an integer enum, and the
bytecode is an array of bytes. The programmer must manually ensure that only
valid opcode values exist and that operands are extracted correctly. Invalid
values cause undefined behavior.

In Rust, an `enum` makes this impossible:

```rust
#[derive(Debug, Clone, Copy, PartialEq)]
enum Op {
    Push(i64),      // carries its operand right inside the variant
    Pop, Dup,
    Add, Sub, Mul, Div, Mod, Neg,
    Eq, Lt, Gt, Not, And, Or,
    Jmp(usize),     // carries jump target address
    Jz(usize),
    Jnz(usize),
    Print, Halt,
}
```

Benefits:
- **No invalid opcodes**: You cannot create an `Op` value that is not one of
  these variants. The compiler enforces it.
- **Operands attached to instructions**: `Push(42)` carries its operand.
  No need to read the next byte from the code array separately.
- **Exhaustive matching**: If you forget to handle a variant in `match`, the
  compiler gives you an error.
- **Zero-cost**: Rust enums compile down to tagged unions, just as efficient
  as C integer constants with manual operand handling.

## How Real VMs Work

### JVM (Java Virtual Machine)
Java source compiles to `.class` files containing JVM bytecode. The JVM is
stack-based with ~200 instructions. A JIT compiler translates hot bytecode
paths to native machine code at runtime for performance.

### CPython
Python source compiles to `.pyc` bytecode files. The CPython VM is a
stack-based interpreter written in C. It uses a giant `switch` statement for
dispatch --- exactly like our `match` loop.

### Lua VM
Lua uses a register-based VM (since Lua 5.0). Each instruction encodes
source and destination register numbers in a 32-bit word. Register-based
design reduces the total number of instructions needed, which helps
performance.

### WebAssembly
WebAssembly (Wasm) is a stack-based bytecode format designed for the web
browser. It is a compilation target for C, C++, Rust, and other languages.
Browsers JIT-compile Wasm to native code.

## Exercises

### Exercise 1: vm.rs (12 tests)
Build the complete VM: define the `Op` enum, implement the `Vm` struct with
its dispatch loop, and pass all tests covering arithmetic, comparison,
conditionals, loops, and output.

### Exercise 2: disassembler.rs (8 tests)
Build a disassembler that converts a program (a slice of `Op` values) into
human-readable strings like `"0000: PUSH 42"` and `"0001: ADD"`. This is the
inverse of an assembler --- it takes machine-level instructions and produces
text a human can read.

Run exercises:
```
cargo run --bin ex-vm -p kata-12-bytecode-vm
cargo run --bin ex-disassembler -p kata-12-bytecode-vm
```

Run solutions:
```
cargo run --bin sol-vm -p kata-12-bytecode-vm
cargo run --bin sol-disassembler -p kata-12-bytecode-vm
```
