/// # Stack Kata
///
/// Build a generic stack data structure and use it to check balanced brackets.
///
/// ## Types and functions to implement:
/// - `struct Stack<T> { elements: Vec<T> }`
/// - `Stack::new() -> Stack<T>`
/// - `Stack::push(&mut self, item: T)`
/// - `Stack::pop(&mut self) -> Option<T>`
/// - `Stack::peek(&self) -> Option<&T>`
/// - `Stack::is_empty(&self) -> bool`
/// - `Stack::len(&self) -> usize`
/// - `fn is_balanced(expr: &str) -> bool` -- check balanced parentheses/brackets
///
/// ## Hints:
/// - Stack operations map directly to Vec methods: push, pop, last
/// - is_balanced: push opening brackets, pop on closing brackets, check match
/// - At the end, the stack should be empty if balanced
///
/// ## Tests: 10

use kata_harness::run_tests;

struct Stack<T> {
    elements: Vec<T>,
}

impl<T> Stack<T> {
    /// Create a new empty stack.
    fn new() -> Stack<T> {
        // TODO: initialize with empty Vec
        todo!()
    }

    /// Push an item onto the top of the stack.
    fn push(&mut self, _item: T) {
        // TODO: add item to the end of the Vec
        todo!()
    }

    /// Remove and return the top item, or None if empty.
    fn pop(&mut self) -> Option<T> {
        // TODO: remove and return the last element
        todo!()
    }

    /// Look at the top item without removing it.
    fn peek(&self) -> Option<&T> {
        // TODO: return a reference to the last element
        todo!()
    }

    /// Check if the stack is empty.
    fn is_empty(&self) -> bool {
        // TODO: check if elements is empty
        todo!()
    }

    /// Return the number of items in the stack.
    fn len(&self) -> usize {
        // TODO: return the length of elements
        todo!()
    }
}

/// Check if an expression has balanced parentheses, brackets, and braces.
/// Supports: (), [], {}
/// Examples: "([])" -> true, "([)]" -> false, "(((" -> false
fn is_balanced(_expr: &str) -> bool {
    // TODO: use a Stack<char> to track opening brackets
    // For each char in expr:
    //   - If opening bracket: push it
    //   - If closing bracket: pop and check it matches
    // At the end, stack should be empty
    todo!()
}

run_tests! {
    "Stack",

    "new stack is empty" => {
        let stack: Stack<i32> = Stack::new();
        assert!(stack.is_empty());
        assert_eq!(stack.len(), 0);
    },

    "push and pop" => {
        let mut stack = Stack::new();
        stack.push(10);
        stack.push(20);
        stack.push(30);
        assert_eq!(stack.pop(), Some(30));
        assert_eq!(stack.pop(), Some(20));
        assert_eq!(stack.pop(), Some(10));
        assert_eq!(stack.pop(), None);
    },

    "peek returns top without removing" => {
        let mut stack = Stack::new();
        stack.push(42);
        assert_eq!(stack.peek(), Some(&42));
        assert_eq!(stack.peek(), Some(&42)); // still there
        assert_eq!(stack.len(), 1);
    },

    "len tracks size" => {
        let mut stack = Stack::new();
        assert_eq!(stack.len(), 0);
        stack.push(1);
        assert_eq!(stack.len(), 1);
        stack.push(2);
        assert_eq!(stack.len(), 2);
        stack.pop();
        assert_eq!(stack.len(), 1);
    },

    "stack with strings" => {
        let mut stack = Stack::new();
        stack.push(String::from("hello"));
        stack.push(String::from("world"));
        assert_eq!(stack.pop(), Some(String::from("world")));
        assert_eq!(stack.pop(), Some(String::from("hello")));
    },

    "peek on empty stack returns None" => {
        let stack: Stack<i32> = Stack::new();
        assert_eq!(stack.peek(), None);
    },

    "is_balanced: balanced expressions" => {
        assert!(is_balanced("()"));
        assert!(is_balanced("[]"));
        assert!(is_balanced("{}"));
        assert!(is_balanced("([])"));
        assert!(is_balanced("{[()]}"));
        assert!(is_balanced("((()))"));
        assert!(is_balanced(""));
        assert!(is_balanced("a + (b * [c - d])"));
    },

    "is_balanced: unbalanced expressions" => {
        assert!(!is_balanced("("));
        assert!(!is_balanced(")"));
        assert!(!is_balanced("([)]"));
        assert!(!is_balanced("((("));
        assert!(!is_balanced("())"));
        assert!(!is_balanced("{[}]"));
    },

    "is_balanced: only non-bracket chars" => {
        assert!(is_balanced("hello"));
        assert!(is_balanced("1 + 2 * 3"));
    },

    "LIFO ordering" => {
        let mut stack = Stack::new();
        for i in 0..100 {
            stack.push(i);
        }
        assert_eq!(stack.len(), 100);
        for i in (0..100).rev() {
            assert_eq!(stack.pop(), Some(i));
        }
        assert!(stack.is_empty());
    },
}
