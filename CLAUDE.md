# Rust CS Katas — Systems Programming Tutorial

## Project Purpose
Teaching systems programming with Rust through hands-on katas.
Mirror of the C-katas curriculum, translated to idiomatic Rust.
Each module has concept notes + exercises (katas) that build on each other.

## Audience
- Beginner to systems programming (17-year-old target)
- Assumes basic computer literacy but no prior Rust experience
- Goal: deep understanding, not just syntax — understand *why* things work
- First-principles explanations for every concept, with ASCII diagrams

## Standards & Tooling
- **Rust Edition**: 2021
- **Toolchain**: rustup + cargo
- **Linting**: `cargo clippy` (with `-D warnings` in CI)
- **Formatting**: `cargo fmt`
- **Memory checking**: `cargo miri` (replaces valgrind)
- **Debugging**: `rust-gdb` or `rust-lldb`
- **Style**: snake_case for functions/variables, CamelCase for types, UPPER_CASE for constants
- **Testing**: Embedded test harness (custom macro) + `#[cfg(test)]` standard tests
- **Dependencies**: None in early modules; introduced gradually with explanation

## Repository Structure
```
rust-cs-katas/
├── CLAUDE.md
├── AGENDA.md
├── README.md
├── Cargo.toml          # Workspace manifest
├── kata-harness/       # Shared test macro crate
├── 00-how-computers-work/
│   ├── Cargo.toml
│   ├── README.md       # Concept notes, diagrams, explanations
│   ├── exercises/      # .rs files with todo!() stubs
│   └── solutions/      # Reference implementations
├── 01-setup-first-program/
│   └── ...
...
└── 38-capstone-project/
```

Each module directory contains:
- `README.md` — concept notes, diagrams, first-principles explanations
- `exercises/` — kata files with `todo!()` stubs and `// TODO` markers
- `solutions/` — reference implementations (all tests passing)
- `Cargo.toml` — binary targets for each exercise and solution

## Teaching Approach
- **First principles**: every concept is built up from what's already known
- **Concept first, then code**: explain *why* before *how*
- **Visuals for every concept**: ASCII diagrams for memory layouts, ownership transfers, borrow scopes
- Every kata has a clear problem statement and expected output
- Build real things: text editor, database, HTTP server — not toy examples
- Rust's safety guarantees are taught through contrast with C pitfalls
- Ownership, borrowing, and lifetimes are the core differentiator — teach them deeply

## Exercise Pattern
Each exercise file follows this structure:
1. Doc comment: problem statement, function list, hints, test count
2. Function stubs with `todo!()` and `// TODO:` comments
3. `main()` with custom test macro: catch_unwind, pass/fail counter, visual output
4. `#[cfg(test)] mod tests` with standard `#[test]` functions

Students can run exercises two ways:
- `cargo run --bin ex-<name> -p kata-<module>` — visual pass/fail output
- `cargo test -p kata-<module>` — standard cargo test output

## Code Guidelines
- No magic numbers — use `const` or enums
- Handle errors with `Result<T, E>` and `?` — no `.unwrap()` in production code
- Use `.unwrap()` only in tests and examples where failure means a bug
- Prefer stack allocation when lifetime is clear
- Comments explain *why*, not *what*
- Use `clippy` lints as teaching moments
- Introduce `unsafe` only when necessary (allocators, FFI) and explain why
