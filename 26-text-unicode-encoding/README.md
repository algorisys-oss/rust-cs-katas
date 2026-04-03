# Module 26: Text, Unicode, and Encoding

## From Bits to Characters

Computers only understand numbers. To represent text, we need an agreed-upon
mapping from numbers to characters. This module traces that journey from ASCII
to Unicode to UTF-8, and how Rust handles text safely.

## ASCII: The Beginning (1963)

ASCII uses 7 bits to encode 128 characters:

```
Dec  Char   Dec  Char   Dec  Char   Dec  Char
 32  space   48  '0'    65  'A'     97  'a'
 33  '!'     49  '1'    66  'B'     98  'b'
 34  '"'     50  '2'    67  'C'     99  'c'
 ...         ...        ...         ...
 47  '/'     57  '9'    90  'Z'    122  'z'

0-31: control characters (newline=10, tab=9, null=0)
127:  DEL
```

ASCII works great for English but can't represent accented characters,
Chinese, Arabic, emoji, or most of the world's writing systems.

## Unicode: One Encoding to Rule Them All

Unicode assigns a unique **code point** to every character in every writing
system. Code points are written as U+XXXX:

```
U+0041  A          (Latin)
U+00E9  e          (Latin with accent)
U+4E16  world      (Chinese)
U+1F600 grinning   (Emoji)
```

As of Unicode 15.0, there are ~149,000 characters across 161 scripts.
Code points range from U+0000 to U+10FFFF (about 1.1 million possible).

## UTF-8: The Encoding

Unicode defines *what* each code point means. UTF-8 defines *how* to store
code points as bytes. It's a variable-length encoding:

```
Code point range        Byte 1     Byte 2     Byte 3     Byte 4
U+0000..U+007F         0xxxxxxx
U+0080..U+07FF         110xxxxx   10xxxxxx
U+0800..U+FFFF         1110xxxx   10xxxxxx   10xxxxxx
U+10000..U+10FFFF      11110xxx   10xxxxxx   10xxxxxx   10xxxxxx
```

### UTF-8 Encoding Examples

```
'A' = U+0041 = 0x41 = 0100_0001
  1 byte: 0_1000001 -> [0x41]

'e' = U+00E9 = 0xE9 = 1110_1001
  2 bytes: 110_00011  10_101001 -> [0xC3, 0xA9]

'world' = U+4E16 = 0100_1110_0001_0110
  3 bytes: 1110_0100  10_111000  10_010110 -> [0xE4, 0xB8, 0x96]

'grinning' = U+1F600 = 0001_1111_0110_0000_0000
  4 bytes: 11110_000  10_011111  10_011000  10_000000 -> [0xF0, 0x9F, 0x98, 0x80]
```

### Why UTF-8 Is Brilliant

1. **Backward compatible with ASCII**: ASCII bytes are valid UTF-8
2. **Self-synchronizing**: you can find character boundaries by looking at any byte
3. **No byte-order issues**: unlike UTF-16, no BOM needed
4. **Compact for ASCII text**: English text is 1 byte per character

## Rust's String Types

Rust has strong opinions about text, and they're good ones:

```
Type        Encoding    Owned?    Use case
----------- ----------- --------- --------------------------
String      UTF-8       Yes       Owned, growable string
&str        UTF-8       No        Borrowed string slice
char        Unicode     N/A       Single Unicode scalar value (4 bytes)
&[u8]       arbitrary   No        Raw bytes (might not be valid UTF-8)
OsStr       OS-native   No        File paths on Windows (might not be UTF-8)
```

### Why `char` Is 4 Bytes

A Rust `char` represents a single **Unicode scalar value**. Since code points
go up to U+10FFFF, you need at least 21 bits. Rust rounds up to 32 bits (4
bytes) for alignment. This means:

```rust
let c: char = 'A';           // 4 bytes in memory, stores U+0041
let s: &str = "A";           // 1 byte in memory (UTF-8 encoded)
assert_eq!(std::mem::size_of::<char>(), 4);
```

### String vs &str

```
String (owned, heap-allocated):
  stack: [ ptr | len=5 | capacity=8 ]
            |
            v
  heap:  [H][e][l][l][o][_][_][_]
                             ^unused capacity

&str (borrowed slice, just a pointer + length):
  stack: [ ptr | len=5 ]
            |
            v
  heap:  [H][e][l][l][o]     (borrowed from String or static)
```

### The Indexing Trap

You cannot index a Rust string by byte position with `s[0]` because a byte
index might land in the middle of a multi-byte character:

```rust
let s = "hello";   // "hello" in Chinese, 15 bytes, 5 chars
// s[0] -- compile error! Which 'unit' do you want?

// Instead, be explicit:
s.bytes()    // iterate over bytes
s.chars()    // iterate over Unicode scalar values
s.as_bytes() // get &[u8]
```

## Exercises

| Exercise | Binary | What you'll build |
|----------|--------|-------------------|
| `utf8.rs` | `ex-utf8` | UTF-8 encoding/decoding by hand |
| `charcount.rs` | `ex-charcount` | Character classification and counting |
| `text_stats.rs` | `ex-text-stats` | Word/sentence counting and text analysis |

Run an exercise:
```bash
cargo run --bin ex-utf8 -p kata-26-text-unicode-encoding
```

Run the solution:
```bash
cargo run --bin sol-utf8 -p kata-26-text-unicode-encoding
```
