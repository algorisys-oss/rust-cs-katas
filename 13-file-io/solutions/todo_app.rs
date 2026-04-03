/// # Todo App Kata -- Solution
///
/// In-memory todo list with serialization/deserialization.

use kata_harness::run_tests;

struct TodoItem {
    text: String,
    done: bool,
}

struct TodoList {
    items: Vec<TodoItem>,
}

impl TodoList {
    fn new() -> TodoList {
        TodoList { items: Vec::new() }
    }

    fn add(&mut self, text: &str) {
        self.items.push(TodoItem {
            text: text.to_string(),
            done: false,
        });
    }

    fn complete(&mut self, index: usize) -> bool {
        if index >= self.items.len() {
            return false;
        }
        self.items[index].done = true;
        true
    }

    fn remove(&mut self, index: usize) -> bool {
        if index >= self.items.len() {
            return false;
        }
        self.items.remove(index);
        true
    }

    fn list(&self) -> Vec<String> {
        self.items
            .iter()
            .map(|item| {
                let marker = if item.done { "x" } else { " " };
                format!("[{}] {}", marker, item.text)
            })
            .collect()
    }

    fn pending_count(&self) -> usize {
        self.items.iter().filter(|item| !item.done).count()
    }

    fn serialize(&self) -> String {
        self.items
            .iter()
            .map(|item| {
                let flag = if item.done { "1" } else { "0" };
                format!("{}|{}", flag, item.text)
            })
            .collect::<Vec<_>>()
            .join("\n")
    }

    fn deserialize(data: &str) -> TodoList {
        let items = data
            .lines()
            .filter(|line| !line.is_empty())
            .map(|line| {
                let (flag, text) = line.split_once('|').unwrap_or(("0", line));
                TodoItem {
                    text: text.to_string(),
                    done: flag == "1",
                }
            })
            .collect();

        TodoList { items }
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
