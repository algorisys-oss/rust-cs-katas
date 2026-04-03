/// # Binary Search Tree Kata -- Solution
///
/// A BST built with Option<Box<TreeNode>> and functional-style insert.

use kata_harness::run_tests;

type Tree = Option<Box<TreeNode>>;

struct TreeNode {
    value: i32,
    left: Tree,
    right: Tree,
}

fn insert(root: Tree, value: i32) -> Tree {
    match root {
        None => Some(Box::new(TreeNode {
            value,
            left: None,
            right: None,
        })),
        Some(mut node) => {
            if value < node.value {
                node.left = insert(node.left, value);
            } else if value > node.value {
                node.right = insert(node.right, value);
            }
            // If equal, do nothing (no duplicates)
            Some(node)
        }
    }
}

fn contains(root: &Tree, value: i32) -> bool {
    match root {
        None => false,
        Some(node) => {
            if value == node.value {
                true
            } else if value < node.value {
                contains(&node.left, value)
            } else {
                contains(&node.right, value)
            }
        }
    }
}

fn min_value(root: &Tree) -> Option<i32> {
    match root {
        None => None,
        Some(node) => {
            if node.left.is_none() {
                Some(node.value)
            } else {
                min_value(&node.left)
            }
        }
    }
}

fn max_value(root: &Tree) -> Option<i32> {
    match root {
        None => None,
        Some(node) => {
            if node.right.is_none() {
                Some(node.value)
            } else {
                max_value(&node.right)
            }
        }
    }
}

fn inorder(root: &Tree) -> Vec<i32> {
    match root {
        None => vec![],
        Some(node) => {
            let mut result = inorder(&node.left);
            result.push(node.value);
            result.extend(inorder(&node.right));
            result
        }
    }
}

fn preorder(root: &Tree) -> Vec<i32> {
    match root {
        None => vec![],
        Some(node) => {
            let mut result = vec![node.value];
            result.extend(preorder(&node.left));
            result.extend(preorder(&node.right));
            result
        }
    }
}

fn height(root: &Tree) -> usize {
    match root {
        None => 0,
        Some(node) => {
            let left_h = height(&node.left);
            let right_h = height(&node.right);
            1 + left_h.max(right_h)
        }
    }
}

fn count_nodes(root: &Tree) -> usize {
    match root {
        None => 0,
        Some(node) => 1 + count_nodes(&node.left) + count_nodes(&node.right),
    }
}

fn build_tree(values: &[i32]) -> Tree {
    let mut root: Tree = None;
    for &v in values {
        root = insert(root, v);
    }
    root
}

// --- Tests ---

run_tests! {
    "Binary Search Tree",

    "insert into empty tree" => {
        let tree = insert(None, 10);
        assert!(tree.is_some());
        assert_eq!(tree.as_ref().unwrap().value, 10);
    },

    "insert multiple values" => {
        let tree = build_tree(&[10, 5, 15, 3, 7]);
        assert_eq!(count_nodes(&tree), 5);
    },

    "insert ignores duplicates" => {
        let tree = build_tree(&[10, 5, 15, 5, 10]);
        assert_eq!(count_nodes(&tree), 3);
    },

    "contains finds values" => {
        let tree = build_tree(&[10, 5, 15, 3, 7, 20]);
        assert!(contains(&tree, 10));
        assert!(contains(&tree, 3));
        assert!(contains(&tree, 20));
        assert!(!contains(&tree, 4));
        assert!(!contains(&tree, 100));
    },

    "contains on empty tree" => {
        let tree: Tree = None;
        assert!(!contains(&tree, 1));
    },

    "min_value and max_value" => {
        let tree = build_tree(&[10, 5, 15, 3, 7, 20]);
        assert_eq!(min_value(&tree), Some(3));
        assert_eq!(max_value(&tree), Some(20));
    },

    "min_value and max_value empty tree" => {
        let tree: Tree = None;
        assert_eq!(min_value(&tree), None);
        assert_eq!(max_value(&tree), None);
    },

    "inorder traversal is sorted" => {
        let tree = build_tree(&[10, 5, 15, 3, 7, 20]);
        assert_eq!(inorder(&tree), vec![3, 5, 7, 10, 15, 20]);
    },

    "preorder traversal" => {
        let tree = build_tree(&[10, 5, 15, 3, 7, 20]);
        assert_eq!(preorder(&tree), vec![10, 5, 3, 7, 15, 20]);
    },

    "height of empty tree" => {
        let tree: Tree = None;
        assert_eq!(height(&tree), 0);
    },

    "height of balanced tree" => {
        let tree = build_tree(&[10, 5, 15, 3, 7, 12, 20]);
        assert_eq!(height(&tree), 3);
    },

    "count_nodes" => {
        let tree = build_tree(&[10, 5, 15]);
        assert_eq!(count_nodes(&tree), 3);
        assert_eq!(count_nodes(&None), 0);
    },
}
