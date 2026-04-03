# Module 38: Capstone Project

## Putting It All Together

You have now learned systems programming from the ground up: how computers work,
how memory is managed, data structures, algorithms, networking, concurrency,
parsing, graphics, and more.

The capstone module is your chance to build a complete project that combines
skills from multiple modules. This is where everything clicks together.

## Suggested Projects

Choose one (or invent your own):

### 1. Mini Shell (provided exercise)
Combine: tokenizing (Module 25), process concepts (Module 15), string handling
(Module 26), command parsing, builtin commands.

### 2. HTTP Server
Combine: socket programming (Module 16), HTTP protocol (Module 17), file I/O
(Module 13), concurrency (Module 14).

### 3. SQL Database
Combine: B-trees (Module 23), file I/O (Module 13), SQL parsing (Module 25),
hash tables (Module 21).

### 4. Ray Tracer
Combine: linear algebra (Module 37), graphics (Module 33), floating point math,
image output (Module 34).

### 5. Text Editor
Combine: terminal I/O (Module 27), rope/gap buffer data structures, file I/O
(Module 13), Unicode (Module 26).

### 6. Your Own Project
The best capstone is one you are excited about. Pick a problem you care about
and build a solution.

## The Mini Shell

This module provides one complete exercise: a mini shell. A shell is a perfect
capstone because it touches so many concepts:

```
+--------------------------------------------------+
|  User types: ls -la | grep ".rs" | wc -l         |
+--------------------------------------------------+
         |
         v
+------------------+
|  Tokenizer       |  Split on spaces, handle pipes
+------------------+
         |
         v
+------------------+
|  Parser          |  Build Command structs
+------------------+
         |
         v
+------------------+
|  Builtin check   |  echo, cd, pwd, exit?
+------------------+
    |           |
    v           v
+--------+  +------------------+
| Run    |  |  Spawn process   |
| builtin|  |  (fork + exec)   |
+--------+  +------------------+
    |           |
    v           v
+------------------+
|  Output          |
+------------------+
```

### Shell Concepts

**Tokenizing**: Split input into tokens. Respect pipes (`|`) as separators.

**Builtins**: Some commands are handled by the shell itself, not by spawning
a child process:
- `echo` -- print arguments
- `cd` -- change directory
- `pwd` -- print working directory
- `exit` -- terminate the shell

**Pipes**: Connect stdout of one command to stdin of the next:
```
ls | grep ".rs" | wc -l

  ls ----stdout---> grep ----stdout---> wc
       (pipe 1)          (pipe 2)
```

**Home expansion**: Replace `~` at the start of a path with the home directory:
```
~/Documents  ->  /home/user/Documents
~            ->  /home/user
~/           ->  /home/user/
```

## Exercises

In `exercises/mini_shell.rs`, implement the core components of a mini shell:
- Parse input into Command structs (simple commands and pipelines)
- Identify and execute builtin commands
- Format the shell prompt
- Expand home directory in paths
