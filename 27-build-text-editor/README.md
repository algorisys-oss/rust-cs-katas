# Module 27: Build a Text Editor

## The Problem with Arrays

When you type a character in the middle of a document, every character after
the cursor must shift right to make room. In a plain array (or `Vec<char>`),
inserting at position `i` costs O(n) because you move `n - i` elements:

```
Insert 'X' at position 3 in "HELLO":

Before: [H][E][L][L][O]
                ^cursor

Step 1: Shift right      [H][E][L][ ][L][O]
Step 2: Insert           [H][E][L][X][L][O]

Moved 2 characters. In a 1MB file, inserting at the start moves ~1 million chars.
```

This is O(n) per keystroke -- far too slow for a text editor.

## The Gap Buffer

A **gap buffer** is the classic solution, used in GNU Emacs and many other
editors. The idea: keep a "gap" (unused space) in the middle of the buffer,
right at the cursor position. Insertions and deletions at the cursor are O(1)
because you just fill or expand the gap.

### Gap Buffer State

```
Buffer with "HE__LLO" (gap at position 2, gap size 2):

  [H][E][_][_][L][L][O]
        ^gap_start  ^gap_end
        (cursor)

Logical content: "HELLO" (gap is invisible to the user)
```

### Insert at Cursor: O(1)

```
Insert 'X' at cursor (position 2):

Before: [H][E][_][_][L][L][O]
              ^gs    ^ge

After:  [H][E][X][_][L][L][O]
                 ^gs ^ge

Just write into the gap and advance gap_start. No shifting!
```

### Delete at Cursor: O(1)

```
Delete char before cursor (backspace):

Before: [H][E][X][_][L][L][O]
                 ^gs ^ge

After:  [H][E][_][_][L][L][O]
              ^gs    ^ge

Just move gap_start back. No shifting!
```

### Move Cursor: O(distance)

Moving the cursor means moving the gap. Characters "jump over" the gap:

```
Move cursor right by 2 (from position 2 to position 4):

Before: [H][E][_][_][L][L][O]
              ^gs    ^ge

Step 1: [H][E][L][_][_][L][O]   copy 'L' from ge to gs, advance both
Step 2: [H][E][L][L][_][_][O]   copy 'L' from ge to gs, advance both

After:  [H][E][L][L][_][_][O]
                    ^gs    ^ge
```

Moving the cursor is O(k) where k is the distance moved. Since most edits
happen near the cursor, this is fast in practice.

### When the Gap Runs Out

When the gap shrinks to zero, we must reallocate:

```
Gap exhausted:    [H][E][L][L][O]    (gap_start == gap_end)
                                      No room to insert!

After regrow:     [H][E][L][L][O][_][_][_][_][_]
                                 ^gs              ^ge
                  New gap created at cursor position
```

This is O(n) but happens rarely -- amortized O(1) per insert (same as Vec).

## From Gap Buffer to Line Editor

A real text editor works with lines. We can build a simple line editor on top
of the gap buffer concept, using a `Vec<String>` for lines with a cursor
that tracks both line and column.

```
Editor state:

  Line 0: "Hello, world!"
  Line 1: "This is line 2."
  Line 2: "End."
           ^cursor at (2, 0)

Operations:
  insert_char('X') -> "XEnd." at (2, 1)
  move_up()        -> (1, 1)
  move_left()      -> (1, 0)
```

## Real Text Editor Data Structures

| Structure | Insert | Delete | Memory | Used by |
|-----------|--------|--------|--------|---------|
| Array | O(n) | O(n) | Compact | Simple editors |
| Gap buffer | O(1)* | O(1)* | 1 gap | Emacs |
| Piece table | O(1) | O(1) | Append-only | VS Code |
| Rope | O(log n) | O(log n) | Tree of strings | xi-editor, Zed |

*amortized, near cursor

## Exercises

| Exercise | Binary | What you'll build |
|----------|--------|-------------------|
| `gap_buffer.rs` | `ex-gap-buffer` | Gap buffer data structure |
| `editor.rs` | `ex-editor` | Simple line editor |

Run an exercise:
```bash
cargo run --bin ex-gap-buffer -p kata-27-build-text-editor
```

Run the solution:
```bash
cargo run --bin sol-gap-buffer -p kata-27-build-text-editor
```
