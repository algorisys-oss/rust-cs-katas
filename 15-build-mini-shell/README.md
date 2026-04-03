# Module 15: Build a Mini Shell

## What is a Shell?

A shell is a program that reads commands from you, runs them, and shows you the
results. Every time you open a terminal, you are talking to a shell. Bash, Zsh,
Fish -- these are all shells.

At its core, a shell is a **REPL** -- a Read-Eval-Print Loop:

```
    +---------------------------------------------+
    |              Shell REPL Loop                 |
    |                                              |
    |   +-------+    +-------+    +---------+      |
    |   | READ  | -> | EVAL  | -> | PRINT   |      |
    |   | input |    | (run  |    | output  |      |
    |   | from  |    |  the  |    | to      |      |
    |   | user) |    |  cmd) |    | screen) |      |
    |   +-------+    +-------+    +---------+      |
    |       ^                          |           |
    |       |                          |           |
    |       +--------------------------+           |
    |              (loop back)                     |
    +---------------------------------------------+
```

1. **Read**: Get a line of input from the user (e.g., `ls -la | grep foo`)
2. **Eval**: Parse the input, figure out what to run, and execute it
3. **Print**: Show the output (or error) back to the user
4. **Loop**: Go back to step 1

## Tokenizing Input

Before the shell can execute a command, it needs to break the raw input string
into meaningful pieces called **tokens**. This is the same first step that
compilers and interpreters use.

```
  Input:  "ls -la | grep foo"

  Tokenizer breaks it into:
  +------+  +------+  +------+  +------+  +------+
  | "ls" |  | "-la"|  |  "|" |  |"grep"|  | "foo"|
  +------+  +------+  +------+  +------+  +------+
   Word      Word      Pipe     Word      Word
```

Special characters the shell cares about:
- `|` -- pipe (connect output of one command to input of another)
- `<` -- redirect input (read from a file instead of keyboard)
- `>` -- redirect output (write to a file instead of screen)
- `>>` -- redirect append (append to a file)
- `"..."` -- quoted strings (treat spaces inside as part of one token)

## Builtins vs External Commands

A shell has two kinds of commands:

**Builtin commands** are implemented inside the shell itself. They must be,
because they need to change the shell's own state:
- `cd` -- change the shell's working directory
- `echo` -- print text (could be external, but shells include it for speed)
- `pwd` -- print the current working directory
- `exit` -- terminate the shell

**External commands** are separate programs on disk. The shell finds them using
the `PATH` environment variable and spawns a new process to run them:
- `ls`, `grep`, `cat`, `cargo`, `rustc`, etc.

In Rust, you spawn external commands with `std::process::Command`:
```rust
use std::process::Command;

let output = Command::new("ls")
    .arg("-la")
    .output()
    .expect("failed to execute ls");

println!("{}", String::from_utf8_lossy(&output.stdout));
```

## Pipes: Connecting Commands

Pipes are one of Unix's most powerful ideas. The `|` character connects the
stdout of one command to the stdin of the next:

```
  "ls | grep .rs | wc -l"

  +------+      +----------+      +--------+
  |  ls  | ---> | grep .rs | ---> | wc -l  |
  +------+      +----------+      +--------+
   stdout  pipe   stdin/out  pipe   stdin
                                    => "5"
```

Each command runs as a separate process. Data flows left to right through the
pipe. This lets you compose small, focused tools into powerful pipelines --
the Unix philosophy.

## I/O Redirection

Redirection lets you connect a command's input/output to files instead of
the terminal:

```
  "sort < names.txt > sorted.txt"

  +-------------+      +------+      +--------------+
  | names.txt   | ---> | sort | ---> | sorted.txt   |
  | (file)      |  <   |      |  >   | (file)       |
  +-------------+      +------+      +--------------+
```

- `< file` -- read stdin from file
- `> file` -- write stdout to file (overwrite)
- `>> file` -- write stdout to file (append)

## Exercises

1. **tokenizer.rs** -- Build a tokenizer that breaks shell input into tokens
2. **mini_shell.rs** -- Build a mini shell with builtins and command parsing

## References

- Andrew Gallant's CLI design patterns (ripgrep)
- *The Rust Programming Language*, Chapter 12: Building a CLI Program
- Unix shell programming concepts (Bourne shell, POSIX sh)
