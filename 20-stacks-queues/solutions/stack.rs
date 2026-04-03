/// # Stack Kata -- Solution
///
/// Generic stack using Vec, plus balanced bracket checker.

use kata_harness::run_tests;

struct Stack<T> {
    elements: Vec<T>,
}

impl<T> Stack<T> {
    fn new() -> Stack<T> {
        Stack {
            elements: Vec::new(),
        }
    }

    fn push(&mut self, item: T) {
        self.elements.push(item);
    }

    fn pop(&mut self) -> Option<T> {
        self.elements.pop()
    }

    fn peek(&self) -> Option<&T> {
        self.elements.last()
    }

    fn is_empty(&self) -> bool {
        self.elements.is_empty()
    }

    fn len(&self) -> usize {
        self.elements.len()
    }
}

/// Check if an expression has balanced parentheses, brackets, and braces.
fn is_balanced(expr: &str) -> bool {
    let mut stack = Stack::new();
    for ch in expr.chars() {
        match ch {
            '(' | '[' | '{' => stack.push(ch),
            ')' => {
                if stack.pop() != Some('(') {
                    return false;
                }
            }
            ']' => {
                if stack.pop() != Some('[') {
                    return false;
                }
            }
            '}' => {
                if stack.pop() != Some('{') {
                    return false;
                }
            }
            _ => {} // ignore non-bracket chars
        }
    }
    stack.is_empty()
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
        assert_eq!(stack.peek(), Some(&42));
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
