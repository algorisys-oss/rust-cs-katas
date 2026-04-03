/// # Gap Buffer Kata -- Solution
///
/// Gap buffer data structure for efficient text editing.

use kata_harness::run_tests;

struct GapBuffer {
    buffer: Vec<char>,
    gap_start: usize,
    gap_end: usize,
}

impl GapBuffer {
    fn new(capacity: usize) -> GapBuffer {
        let cap = if capacity == 0 { 4 } else { capacity };
        GapBuffer {
            buffer: vec!['\0'; cap],
            gap_start: 0,
            gap_end: cap,
        }
    }

    fn insert(&mut self, ch: char) {
        if self.gap_start == self.gap_end {
            self.grow();
        }
        self.buffer[self.gap_start] = ch;
        self.gap_start += 1;
    }

    fn delete(&mut self) {
        if self.gap_start > 0 {
            self.gap_start -= 1;
        }
    }

    fn move_cursor_left(&mut self) {
        if self.gap_start > 0 {
            self.gap_end -= 1;
            self.gap_start -= 1;
            self.buffer[self.gap_end] = self.buffer[self.gap_start];
        }
    }

    fn move_cursor_right(&mut self) {
        if self.gap_end < self.buffer.len() {
            self.buffer[self.gap_start] = self.buffer[self.gap_end];
            self.gap_start += 1;
            self.gap_end += 1;
        }
    }

    fn move_cursor_to(&mut self, pos: usize) {
        let target = pos.min(self.len());
        while self.gap_start < target {
            self.move_cursor_right();
        }
        while self.gap_start > target {
            self.move_cursor_left();
        }
    }

    fn to_string(&self) -> String {
        self.buffer[..self.gap_start]
            .iter()
            .chain(self.buffer[self.gap_end..].iter())
            .collect()
    }

    fn len(&self) -> usize {
        self.buffer.len() - (self.gap_end - self.gap_start)
    }

    fn cursor_position(&self) -> usize {
        self.gap_start
    }

    fn grow(&mut self) {
        let old_len = self.buffer.len();
        let new_gap_size = old_len.max(4);
        let new_len = old_len + new_gap_size;
        let mut new_buffer = vec!['\0'; new_len];

        // Copy text before gap
        new_buffer[..self.gap_start].copy_from_slice(&self.buffer[..self.gap_start]);

        // Copy text after gap to the end of the new buffer
        let after_gap_len = old_len - self.gap_end;
        let new_gap_end = new_len - after_gap_len;
        new_buffer[new_gap_end..].copy_from_slice(&self.buffer[self.gap_end..]);

        self.buffer = new_buffer;
        self.gap_end = new_gap_end;
    }
}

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
        buf.delete();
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
        buf.insert('C');
        assert_eq!(buf.to_string(), "ABC");
        assert_eq!(buf.len(), 3);
    },

    "insert and delete sequence" => {
        let mut buf = GapBuffer::new(10);
        for ch in "Hello World".chars() {
            buf.insert(ch);
        }
        for _ in 0..6 {
            buf.delete();
        }
        assert_eq!(buf.to_string(), "Hello");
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
        buf.move_cursor_right();
        assert_eq!(buf.cursor_position(), 2);
        buf.move_cursor_to(0);
        buf.move_cursor_left();
        assert_eq!(buf.cursor_position(), 0);
    },
}
