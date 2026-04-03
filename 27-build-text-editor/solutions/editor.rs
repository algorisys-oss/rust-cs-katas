/// # Line Editor Kata -- Solution
///
/// Simple line-based text editor with cursor movement.

use kata_harness::run_tests;

struct Editor {
    lines: Vec<String>,
    cursor_line: usize,
    cursor_col: usize,
}

impl Editor {
    fn new() -> Editor {
        Editor {
            lines: vec![String::new()],
            cursor_line: 0,
            cursor_col: 0,
        }
    }

    fn insert_char(&mut self, ch: char) {
        if ch == '\n' {
            let remainder = self.lines[self.cursor_line][self.cursor_col..].to_string();
            self.lines[self.cursor_line].truncate(self.cursor_col);
            self.cursor_line += 1;
            self.lines.insert(self.cursor_line, remainder);
            self.cursor_col = 0;
        } else {
            self.lines[self.cursor_line].insert(self.cursor_col, ch);
            self.cursor_col += 1;
        }
    }

    fn delete_char(&mut self) {
        if self.cursor_col > 0 {
            self.cursor_col -= 1;
            self.lines[self.cursor_line].remove(self.cursor_col);
        } else if self.cursor_line > 0 {
            let current = self.lines.remove(self.cursor_line);
            self.cursor_line -= 1;
            self.cursor_col = self.lines[self.cursor_line].len();
            self.lines[self.cursor_line].push_str(&current);
        }
    }

    fn move_up(&mut self) {
        if self.cursor_line > 0 {
            self.cursor_line -= 1;
            self.cursor_col = self.cursor_col.min(self.lines[self.cursor_line].len());
        }
    }

    fn move_down(&mut self) {
        if self.cursor_line < self.lines.len() - 1 {
            self.cursor_line += 1;
            self.cursor_col = self.cursor_col.min(self.lines[self.cursor_line].len());
        }
    }

    fn move_left(&mut self) {
        if self.cursor_col > 0 {
            self.cursor_col -= 1;
        }
    }

    fn move_right(&mut self) {
        if self.cursor_col < self.lines[self.cursor_line].len() {
            self.cursor_col += 1;
        }
    }

    fn current_line(&self) -> &str {
        &self.lines[self.cursor_line]
    }

    fn line_count(&self) -> usize {
        self.lines.len()
    }

    fn to_string(&self) -> String {
        self.lines.join("\n")
    }
}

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
        for _ in 0..5 {
            editor.move_left();
        }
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
        editor.move_up();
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
