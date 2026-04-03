/// # Line Editor Kata
///
/// Build a simple line-based text editor. The editor stores text as a Vec of
/// lines, with a cursor that tracks the current line and column.
///
/// ## Type:
/// ```
/// struct Editor {
///     lines: Vec<String>,
///     cursor_line: usize,
///     cursor_col: usize,
/// }
/// ```
///
/// ## Functions to implement:
/// - `Editor::new() -> Editor`
/// - `Editor::insert_char(&mut self, ch: char)` -- insert at cursor, handle '\n'
/// - `Editor::delete_char(&mut self)` -- backspace at cursor
/// - `Editor::move_up(&mut self)`
/// - `Editor::move_down(&mut self)`
/// - `Editor::move_left(&mut self)`
/// - `Editor::move_right(&mut self)`
/// - `Editor::current_line(&self) -> &str`
/// - `Editor::line_count(&self) -> usize`
/// - `Editor::to_string(&self) -> String` -- join all lines with '\n'
///
/// ## Hints:
/// - Start with one empty line: lines = vec![String::new()]
/// - insert_char '\n': split current line at cursor_col, new line below
/// - delete_char at col 0 line > 0: merge with previous line
/// - move_up/down: clamp cursor_col to the new line's length
///
/// ## Tests: 8

use kata_harness::run_tests;

// --- Editor type ---

struct Editor {
    lines: Vec<String>,
    cursor_line: usize,
    cursor_col: usize,
}

impl Editor {
    /// Create a new editor with a single empty line.
    fn new() -> Editor {
        // TODO: lines = vec![String::new()], cursor at (0, 0)
        todo!()
    }

    /// Insert a character at the cursor position.
    /// If ch is '\n', split the current line at the cursor.
    fn insert_char(&mut self, _ch: char) {
        // TODO:
        // If ch == '\n': split lines[cursor_line] at cursor_col
        //   remainder goes to a new line below, cursor moves to (line+1, 0)
        // Else: insert ch into lines[cursor_line] at cursor_col, advance cursor_col
        todo!()
    }

    /// Delete the character before the cursor (backspace).
    /// If at column 0 and not on the first line, merge with previous line.
    fn delete_char(&mut self) {
        // TODO:
        // If cursor_col > 0: remove char at cursor_col-1, decrement cursor_col
        // Else if cursor_line > 0: merge current line into previous line,
        //   cursor moves to end of previous line, remove current line
        todo!()
    }

    /// Move the cursor up one line.
    fn move_up(&mut self) {
        // TODO: if cursor_line > 0, decrement cursor_line
        // Clamp cursor_col to new line's length
        todo!()
    }

    /// Move the cursor down one line.
    fn move_down(&mut self) {
        // TODO: if cursor_line < lines.len() - 1, increment cursor_line
        // Clamp cursor_col to new line's length
        todo!()
    }

    /// Move the cursor left one column.
    fn move_left(&mut self) {
        // TODO: if cursor_col > 0, decrement cursor_col
        todo!()
    }

    /// Move the cursor right one column.
    fn move_right(&mut self) {
        // TODO: if cursor_col < current line length, increment cursor_col
        todo!()
    }

    /// Return the current line as a string slice.
    fn current_line(&self) -> &str {
        // TODO: return &lines[cursor_line]
        todo!()
    }

    /// Return the total number of lines.
    fn line_count(&self) -> usize {
        // TODO: return lines.len()
        todo!()
    }

    /// Join all lines with newline characters.
    fn to_string(&self) -> String {
        // TODO: join lines with "\n"
        todo!()
    }
}

// --- Tests ---

run_tests! {
    "Line Editor",

    "new editor has one empty line" => {
        let editor = Editor::new();
        assert_eq!(editor.line_count(), 1);
        assert_eq!(editor.current_line(), "");
        assert_eq!(editor.to_string(), "");
    },

    "insert characters" => {
        let mut editor = Editor::new();
        for ch in "Hello".chars() {
            editor.insert_char(ch);
        }
        assert_eq!(editor.current_line(), "Hello");
        assert_eq!(editor.line_count(), 1);
    },

    "insert newline splits line" => {
        let mut editor = Editor::new();
        for ch in "Hello".chars() {
            editor.insert_char(ch);
        }
        editor.insert_char('\n');
        for ch in "World".chars() {
            editor.insert_char(ch);
        }
        assert_eq!(editor.line_count(), 2);
        assert_eq!(editor.to_string(), "Hello\nWorld");
    },

    "delete char (backspace)" => {
        let mut editor = Editor::new();
        for ch in "Hello".chars() {
            editor.insert_char(ch);
        }
        editor.delete_char();
        assert_eq!(editor.current_line(), "Hell");
    },

    "delete merges lines" => {
        let mut editor = Editor::new();
        for ch in "Hello".chars() {
            editor.insert_char(ch);
        }
        editor.insert_char('\n');
        for ch in "World".chars() {
            editor.insert_char(ch);
        }
        // Move to beginning of second line
        for _ in 0..5 {
            editor.move_left();
        }
        // Backspace merges with previous line
        editor.delete_char();
        assert_eq!(editor.line_count(), 1);
        assert_eq!(editor.current_line(), "HelloWorld");
    },

    "move up and down" => {
        let mut editor = Editor::new();
        for ch in "Line 1".chars() {
            editor.insert_char(ch);
        }
        editor.insert_char('\n');
        for ch in "Line 2".chars() {
            editor.insert_char(ch);
        }
        editor.move_up();
        assert_eq!(editor.current_line(), "Line 1");
        editor.move_down();
        assert_eq!(editor.current_line(), "Line 2");
    },

    "move up clamps column" => {
        let mut editor = Editor::new();
        for ch in "Hi".chars() {
            editor.insert_char(ch);
        }
        editor.insert_char('\n');
        for ch in "Hello World".chars() {
            editor.insert_char(ch);
        }
        // cursor_col = 11, line "Hi" has length 2
        editor.move_up();
        // cursor_col should be clamped to 2
        editor.insert_char('!');
        assert_eq!(editor.current_line(), "Hi!");
    },

    "move left and right" => {
        let mut editor = Editor::new();
        for ch in "ABC".chars() {
            editor.insert_char(ch);
        }
        editor.move_left();
        editor.move_left();
        editor.insert_char('X');
        assert_eq!(editor.current_line(), "AXBC");
        editor.move_right();
        editor.insert_char('Y');
        assert_eq!(editor.current_line(), "AXBYC");
    },
}
