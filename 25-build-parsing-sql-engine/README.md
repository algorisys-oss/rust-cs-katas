# Module 25: Build a Parsing & SQL Engine

## Parsing from First Principles

Parsing is how computers understand structured text. Every programming language,
configuration file, and query language needs a parser. The process has distinct
stages that form a pipeline:

```
Source text          Tokens            AST              Result
"3 + 4 * 2"  --->  [3,+,4,*,2]  --->  Add         --->  11
                                      / \
                   Tokenizer        3   Mul        Evaluator
                   (Lexer)             / \
                                     4   2
                                   Parser
```

## Stage 1: Tokenizer (Lexer)

The tokenizer breaks raw text into **tokens** -- meaningful chunks. It handles
whitespace, string boundaries, number parsing, and keyword recognition.

```
Input:  "SELECT * FROM users WHERE id = 1;"

Tokens: [SELECT] [*] [FROM] [users] [WHERE] [id] [=] [1] [;]
         keyword  star keyword ident  keyword ident eq number semi

Whitespace is consumed but not emitted as a token.
```

### How a Tokenizer Works

```
Input: "SELECT * FROM users"
        ^
        cursor

1. cursor='S' -> letter, scan word -> "SELECT" -> keyword token
2. cursor=' ' -> whitespace, skip
3. cursor='*' -> special char -> Star token
4. cursor=' ' -> whitespace, skip
5. cursor='F' -> letter, scan word -> "FROM" -> keyword token
6. cursor=' ' -> whitespace, skip
7. cursor='u' -> letter, scan word -> "users" -> Ident("users") token
8. end of input -> Eof token
```

### Why Rust Enums Are Perfect for Tokens

Rust enums can carry data, making them ideal for tokens:

```rust
enum Token {
    Select,                // keyword, no data
    Number(i64),           // carries the numeric value
    Ident(String),         // carries the identifier name
    StringLit(String),     // carries the string contents
}
```

In C, you'd need a struct with a tag + union -- error-prone and unsafe. Rust's
enum is type-safe and the compiler ensures you handle every variant.

## Stage 2: Parser

The parser takes tokens and builds an **Abstract Syntax Tree** (AST) -- a tree
that represents the structure of the expression.

### Operator Precedence

The expression `3 + 4 * 2` should evaluate to `11`, not `14`. Multiplication
has higher precedence than addition:

```
"3 + 4 * 2"

Wrong (left-to-right):     Correct (precedence):

    *                           +
   / \                         / \
  +   2                       3   *
 / \                             / \
3   4                           4   2

Result: 14                  Result: 11
```

### Recursive Descent Parsing

We use **recursive descent** -- one of the simplest parsing techniques. Each
precedence level gets its own function:

```
Expression grammar (informal):

  expr     = term (('+' | '-') term)*
  term     = factor (('*' | '/') factor)*
  factor   = NUMBER | '(' expr ')'

Call hierarchy for "3 + 4 * 2":

  parse_expr()
    parse_term() -> Num(3)
    see '+', consume it
    parse_term()
      parse_factor() -> Num(4)
      see '*', consume it
      parse_factor() -> Num(2)
      return Mul(Num(4), Num(2))
    return Add(Num(3), Mul(Num(4), Num(2)))
```

### AST Nodes in Rust

```rust
enum Expr {
    Num(f64),
    Add(Box<Expr>, Box<Expr>),
    Sub(Box<Expr>, Box<Expr>),
    Mul(Box<Expr>, Box<Expr>),
    Div(Box<Expr>, Box<Expr>),
}
```

`Box` is needed because `Expr` is recursive -- an `Add` contains two `Expr`
values. Without `Box`, `Expr` would have infinite size. `Box` puts the children
on the heap, so each variant is a fixed size.

## Stage 3: Evaluator

The evaluator walks the AST and computes the result:

```rust
fn eval(expr: &Expr) -> f64 {
    match expr {
        Expr::Num(n) => *n,
        Expr::Add(a, b) => eval(a) + eval(b),
        Expr::Sub(a, b) => eval(a) - eval(b),
        Expr::Mul(a, b) => eval(a) * eval(b),
        Expr::Div(a, b) => eval(a) / eval(b),
    }
}
```

This is a **tree walk** -- the simplest evaluation strategy. Real interpreters
might compile the AST to bytecode first (as we did in Module 12).

## SQL: A Real-World Parsing Target

SQL is a declarative language for querying databases. A SQL engine must:
1. **Tokenize** the query text
2. **Parse** tokens into an AST (SELECT, FROM, WHERE clauses)
3. **Plan** the query execution (which indexes to use)
4. **Execute** the plan against stored data

Our tokenizer handles the first step. A full SQL engine is a large project,
but the tokenizer teaches the core technique.

## Exercises

| Exercise | Binary | What you'll build |
|----------|--------|-------------------|
| `tokenizer.rs` | `ex-sql-tokenizer` | SQL tokenizer (lexer) |
| `eval.rs` | `ex-eval` | Expression parser + evaluator |

Run an exercise:
```bash
cargo run --bin ex-sql-tokenizer -p kata-25-build-parsing-sql-engine
```

Run the solution:
```bash
cargo run --bin sol-sql-tokenizer -p kata-25-build-parsing-sql-engine
```
