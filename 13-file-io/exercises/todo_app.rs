/// # Todo App Kata
///
/// Build an in-memory todo list with serialization/deserialization.
/// No actual file I/O — all data stays in memory for testability.
/// This practices the skills you'd need to persist data to files.
///
/// ## Types:
/// ```rust
/// struct TodoItem { text: String, done: bool }
/// struct TodoList { items: Vec<TodoItem> }
/// ```
///
/// ## Functions to implement:
/// - `TodoList::new() -> TodoList`
/// - `TodoList::add(&mut self, text: &str)` — add item (not done)
/// - `TodoList::complete(&mut self, index: usize) -> bool` — mark done, false if out of bounds
/// - `TodoList::remove(&mut self, index: usize) -> bool` — remove item, false if out of bounds
/// - `TodoList::list(&self) -> Vec<String>` — format as "[x] task" or "[ ] task"
/// - `TodoList::pending_count(&self) -> usize` — count of incomplete items
/// - `TodoList::serialize(&self) -> String` — format: "done|text" per line ("0|task" or "1|task")
/// - `TodoList::deserialize(data: &str) -> TodoList` — parse serialized format
///
/// ## Serialization format:
/// Each line: "0|buy milk" (not done) or "1|buy milk" (done).
/// Empty string deserializes to an empty list.
///
/// ## Tests: 10

use kata_harness::run_tests;

struct TodoItem {
    text: String,
    done: bool,
}

struct TodoList {
    items: Vec<TodoItem>,
}

impl TodoList {
    /// Create a new empty todo list.
    fn new() -> TodoList {
        // TODO: return an empty TodoList
        todo!()
    }

    /// Add a new incomplete item.
    fn add(&mut self, _text: &str) {
        // TODO: push a new TodoItem with done = false
        todo!()
    }

    /// Mark item at `index` as complete. Returns false if index is out of bounds.
    fn complete(&mut self, _index: usize) -> bool {
        // TODO: check bounds, set done = true, return success
        todo!()
    }

    /// Remove item at `index`. Returns false if index is out of bounds.
    fn remove(&mut self, _index: usize) -> bool {
        // TODO: check bounds, remove item, return success
        todo!()
    }

    /// Format items as a list of strings: "[x] task" for done, "[ ] task" for pending.
    fn list(&self) -> Vec<String> {
        // TODO: iterate items, format each as "[x] text" or "[ ] text"
        todo!()
    }

    /// Count items that are not yet done.
    fn pending_count(&self) -> usize {
        // TODO: count items where done == false
        todo!()
    }

    /// Serialize to a string. Each line: "0|text" or "1|text".
    fn serialize(&self) -> String {
        // TODO: format each item as "{0_or_1}|{text}" and join with newlines
        todo!()
    }

    /// Deserialize from a string. Each line: "0|text" or "1|text".
    fn deserialize(data: &str) -> TodoList {
        // TODO: split by lines, parse each "done_flag|text"
        // TODO: skip empty lines
        // TODO: "1" means done, anything else means not done
        let _ = data;
        todo!()
    }
}

run_tests! {
    "File I/O — Todo App",

    "new list is empty" => {
        let list = TodoList::new();
        assert_eq!(list.items.len(), 0);
        assert_eq!(list.pending_count(), 0);
    },

    "add items" => {
        let mut list = TodoList::new();
        list.add("Buy milk");
        list.add("Write code");
        assert_eq!(list.items.len(), 2);
        assert_eq!(list.pending_count(), 2);
    },

    "complete valid index" => {
        let mut list = TodoList::new();
        list.add("Task");
        assert!(list.complete(0));
        assert_eq!(list.pending_count(), 0);
    },

    "complete invalid index returns false" => {
        let mut list = TodoList::new();
        list.add("Task");
        assert!(!list.complete(5));
    },

    "remove valid index" => {
        let mut list = TodoList::new();
        list.add("First");
        list.add("Second");
        assert!(list.remove(0));
        assert_eq!(list.items.len(), 1);
        assert_eq!(list.items[0].text, "Second");
    },

    "remove invalid index returns false" => {
        let mut list = TodoList::new();
        assert!(!list.remove(0));
    },

    "list formats correctly" => {
        let mut list = TodoList::new();
        list.add("Buy milk");
        list.add("Write code");
        list.complete(1);
        let formatted = list.list();
        assert_eq!(formatted[0], "[ ] Buy milk");
        assert_eq!(formatted[1], "[x] Write code");
    },

    "serialize produces correct format" => {
        let mut list = TodoList::new();
        list.add("Buy milk");
        list.add("Write code");
        list.complete(1);
        let data = list.serialize();
        let lines: Vec<&str> = data.lines().collect();
        assert_eq!(lines[0], "0|Buy milk");
        assert_eq!(lines[1], "1|Write code");
    },

    "deserialize parses correctly" => {
        let data = "0|Buy milk\n1|Write code\n";
        let list = TodoList::deserialize(data);
        assert_eq!(list.items.len(), 2);
        assert!(!list.items[0].done);
        assert_eq!(list.items[0].text, "Buy milk");
        assert!(list.items[1].done);
        assert_eq!(list.items[1].text, "Write code");
    },

    "round-trip: serialize then deserialize" => {
        let mut original = TodoList::new();
        original.add("Task A");
        original.add("Task B");
        original.add("Task C");
        original.complete(1);

        let data = original.serialize();
        let restored = TodoList::deserialize(&data);

        assert_eq!(restored.items.len(), 3);
        assert!(!restored.items[0].done);
        assert!(restored.items[1].done);
        assert!(!restored.items[2].done);
        assert_eq!(restored.items[0].text, "Task A");
        assert_eq!(restored.items[1].text, "Task B");
        assert_eq!(restored.items[2].text, "Task C");
    },
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_new_is_empty() {
        let list = TodoList::new();
        assert_eq!(list.items.len(), 0);
    }

    #[test]
    fn test_add_and_list() {
        let mut list = TodoList::new();
        list.add("Test");
        assert_eq!(list.list(), vec!["[ ] Test"]);
    }

    #[test]
    fn test_deserialize_empty() {
        let list = TodoList::deserialize("");
        assert_eq!(list.items.len(), 0);
    }
}
