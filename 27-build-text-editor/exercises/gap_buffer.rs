/// # Gap Buffer Kata
///
/// Build a gap buffer -- the data structure used in GNU Emacs for efficient
/// text editing. The gap (unused space) sits at the cursor position, making
/// insertions and deletions at the cursor O(1).
///
/// ## Type:
/// ```
/// struct GapBuffer {
///     buffer: Vec<char>,
///     gap_start: usize,
///     gap_end: usize,
/// }
/// ```
///
/// ## Functions to implement:
/// - `GapBuffer::new(capacity: usize) -> GapBuffer`
/// - `GapBuffer::insert(&mut self, ch: char)` -- insert at cursor
/// - `GapBuffer::delete(&mut self)` -- delete char before cursor (backspace)
/// - `GapBuffer::move_cursor_left(&mut self)`
/// - `GapBuffer::move_cursor_right(&mut self)`
/// - `GapBuffer::move_cursor_to(&mut self, pos: usize)`
/// - `GapBuffer::to_string(&self) -> String`
/// - `GapBuffer::len(&self) -> usize` -- number of characters (excluding gap)
/// - `GapBuffer::cursor_position(&self) -> usize`
///
/// ## Hints:
/// - The buffer is: [text before gap] [gap] [text after gap]
/// - gap_start is where the cursor is (and where new chars are inserted)
/// - gap_end is one past the last gap position
/// - insert: put char at buffer[gap_start], increment gap_start
/// - delete: decrement gap_start (if > 0)
/// - move_left: move buffer[gap_start-1] to buffer[gap_end-1], adjust indices
/// - move_right: move buffer[gap_end] to buffer[gap_start], adjust indices
/// - When gap is exhausted, grow the buffer
///
/// ## Tests: 12

use kata_harness::run_tests;

// --- GapBuffer type ---

struct GapBuffer {
    buffer: Vec<char>,
    gap_start: usize,
    gap_end: usize,
}

impl GapBuffer {
    /// Create a new gap buffer with the given initial capacity.
    /// The entire buffer starts as gap (empty text).
    fn new(_capacity: usize) -> GapBuffer {
        // TODO: create a Vec<char> of size `capacity` filled with '\0' (or any placeholder)
        // gap_start = 0, gap_end = capacity
        todo!()
    }

    /// Insert a character at the current cursor position.
    /// If the gap is exhausted, grow the buffer first.
    fn insert(&mut self, _ch: char) {
        // TODO: if gap_start == gap_end, grow the buffer
        // Place ch at buffer[gap_start], increment gap_start
        todo!()
    }

    /// Delete the character before the cursor (backspace).
    /// Does nothing if cursor is at position 0.
    fn delete(&mut self) {
        // TODO: if gap_start > 0, decrement gap_start
        todo!()
    }

    /// Move the cursor one position to the left.
    fn move_cursor_left(&mut self) {
        // TODO: if gap_start > 0, move buffer[gap_start-1] to buffer[gap_end-1]
        // Decrement both gap_start and gap_end
        todo!()
    }

    /// Move the cursor one position to the right.
    fn move_cursor_right(&mut self) {
        // TODO: if gap_end < buffer.len(), move buffer[gap_end] to buffer[gap_start]
        // Increment both gap_start and gap_end
        todo!()
    }

    /// Move the cursor to an absolute position (0-based, in terms of text characters).
    fn move_cursor_to(&mut self, _pos: usize) {
        // TODO: clamp pos to [0, len()], then move left or right until cursor is at pos
        todo!()
    }

    /// Convert the buffer contents to a String (excluding the gap).
    fn to_string(&self) -> String {
        // TODO: collect buffer[0..gap_start] + buffer[gap_end..buffer.len()]
        todo!()
    }

    /// Return the number of text characters (total buffer size minus gap size).
    fn len(&self) -> usize {
        // TODO: buffer.len() - (gap_end - gap_start)
        todo!()
    }

    /// Return the current cursor position (same as gap_start, in text terms).
    fn cursor_position(&self) -> usize {
        // TODO: return gap_start
        todo!()
    }

    /// Grow the buffer when the gap is exhausted.
    fn grow(&mut self) {
        // TODO: create a larger buffer, copy text before and after gap,
        // insert new gap space in the middle
        todo!()
    }
}

// --- Tests ---

run_tests! {
    "Gap Buffer",

    "new buffer is empty" => {
        let buf = GapBuffer::new(10);
        assert_eq!(buf.len(), 0);
        assert_eq!(buf.to_string(), "");
        assert_eq!(buf.cursor_position(), 0);
    },

    "insert single char" => {
        let mut buf = GapBuffer::new(10);
        buf.insert('A');
        assert_eq!(buf.to_string(), "A");
        assert_eq!(buf.len(), 1);
        assert_eq!(buf.cursor_position(), 1);
    },

    "insert multiple chars" => {
        let mut buf = GapBuffer::new(10);
        for ch in "Hello".chars() {
            buf.insert(ch);
        }
        assert_eq!(buf.to_string(), "Hello");
        assert_eq!(buf.len(), 5);
    },

    "delete (backspace)" => {
        let mut buf = GapBuffer::new(10);
        for ch in "Hello".chars() {
            buf.insert(ch);
        }
        buf.delete();
        assert_eq!(buf.to_string(), "Hell");
        buf.delete();
        assert_eq!(buf.to_string(), "Hel");
    },

    "delete at position 0 does nothing" => {
        let mut buf = GapBuffer::new(10);
        buf.delete(); // should not panic
        assert_eq!(buf.to_string(), "");
    },

    "move cursor left" => {
        let mut buf = GapBuffer::new(10);
        for ch in "ABC".chars() {
            buf.insert(ch);
        }
        buf.move_cursor_left();
        assert_eq!(buf.cursor_position(), 2);
        buf.insert('X');
        assert_eq!(buf.to_string(), "ABXC");
    },

    "move cursor right" => {
        let mut buf = GapBuffer::new(10);
        for ch in "ABC".chars() {
            buf.insert(ch);
        }
        buf.move_cursor_left();
        buf.move_cursor_left();
        assert_eq!(buf.cursor_position(), 1);
        buf.move_cursor_right();
        assert_eq!(buf.cursor_position(), 2);
    },

    "move cursor to absolute position" => {
        let mut buf = GapBuffer::new(10);
        for ch in "Hello".chars() {
            buf.insert(ch);
        }
        buf.move_cursor_to(0);
        assert_eq!(buf.cursor_position(), 0);
        buf.insert('X');
        assert_eq!(buf.to_string(), "XHello");
    },

    "move cursor to middle and insert" => {
        let mut buf = GapBuffer::new(10);
        for ch in "Hllo".chars() {
            buf.insert(ch);
        }
        buf.move_cursor_to(1);
        buf.insert('e');
        assert_eq!(buf.to_string(), "Hello");
    },

    "grow when gap exhausted" => {
        let mut buf = GapBuffer::new(2);
        buf.insert('A');
        buf.insert('B');
        // Gap should be exhausted, next insert triggers grow
        buf.insert('C');
        assert_eq!(buf.to_string(), "ABC");
        assert_eq!(buf.len(), 3);
    },

    "insert and delete sequence" => {
        let mut buf = GapBuffer::new(10);
        for ch in "Hello World".chars() {
            buf.insert(ch);
        }
        // Delete " World"
        for _ in 0..6 {
            buf.delete();
        }
        assert_eq!(buf.to_string(), "Hello");
        // Add " Rust"
        for ch in " Rust".chars() {
            buf.insert(ch);
        }
        assert_eq!(buf.to_string(), "Hello Rust");
    },

    "cursor bounds are respected" => {
        let mut buf = GapBuffer::new(10);
        for ch in "AB".chars() {
            buf.insert(ch);
        }
        buf.move_cursor_right(); // already at end, should stay
        assert_eq!(buf.cursor_position(), 2);
        buf.move_cursor_to(0);
        buf.move_cursor_left(); // already at start, should stay
        assert_eq!(buf.cursor_position(), 0);
    },
}
