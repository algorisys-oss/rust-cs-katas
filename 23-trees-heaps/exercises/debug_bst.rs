/// # Debug BST Kata
///
/// Each function below has a bug. Your job is to find and fix it.
/// Use the failing tests and the bug hints to guide you.
///
/// Debugging strategies:
/// - Read the test expectations carefully
/// - Add println!() to trace values (run with `-- --nocapture`)
/// - Think about base cases and recursion direction
///
/// Functions to fix:
/// - buggy_contains: search goes the wrong direction
/// - buggy_count_leaves: wrong base case check
/// - buggy_is_bst: validation logic is broken
/// - buggy_mirror: only mirrors one side
///
/// Run:  cargo run --bin ex-debug-bst -p kata-23-trees-heaps
/// Tests: 8

use kata_harness::run_tests;

// --- Tree types ---

type Tree = Option<Box<TreeNode>>;

struct TreeNode {
    value: i32,
    left: Tree,
    right: Tree,
}

/// Helper to insert into BST (this one is correct).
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
            Some(node)
        }
    }
}

fn build_tree(values: &[i32]) -> Tree {
    let mut root: Tree = None;
    for &v in values {
        root = insert(root, v);
    }
    root
}

// -- Function 1 ---------------------------------------------------------------
/// Check if the BST contains a value.
///
/// BUG HINT: The comparison directions are swapped -- it goes left when it
/// should go right, and vice versa.
// TODO: Fix the direction of the recursive search.

fn buggy_contains(root: &Tree, value: i32) -> bool {
    match root {
        None => false,
        Some(node) => {
            if value == node.value {
                true
            } else if value < node.value {
                // BUG: should search left subtree, but searches right
                buggy_contains(&node.right, value)
            } else {
                // BUG: should search right subtree, but searches left
                buggy_contains(&node.left, value)
            }
        }
    }
}

// -- Function 2 ---------------------------------------------------------------
/// Count the number of leaf nodes (nodes with no children).
///
/// BUG HINT: The leaf check is wrong -- it checks if *either* child is None
/// instead of if *both* children are None.
// TODO: Fix the leaf detection condition.

fn buggy_count_leaves(root: &Tree) -> usize {
    match root {
        None => 0,
        Some(node) => {
            // BUG: a leaf has BOTH children as None, not just one
            if node.left.is_none() || node.right.is_none() {
                1
            } else {
                buggy_count_leaves(&node.left) + buggy_count_leaves(&node.right)
            }
        }
    }
}

// -- Function 3 ---------------------------------------------------------------
/// Check if a binary tree satisfies the BST property.
/// Every node's value must be strictly between min and max bounds.
///
/// BUG HINT: The bounds are not updated correctly when recursing.
// TODO: Fix the bound updates in the recursive calls.

fn buggy_is_bst(root: &Tree) -> bool {
    fn check(node: &Tree, min: i64, max: i64) -> bool {
        match node {
            None => true,
            Some(n) => {
                let val = n.value as i64;
                if val <= min || val >= max {
                    return false;
                }
                // BUG: should update max to val when going left, min to val when going right
                // Currently passes the same bounds to both sides
                check(&n.left, min, max) && check(&n.right, min, max)
            }
        }
    }
    check(root, i64::MIN, i64::MAX)
}

// -- Function 4 ---------------------------------------------------------------
/// Create a mirror (horizontally flipped) copy of the tree.
///
/// BUG HINT: Only one side is mirrored; the other is copied directly.
// TODO: Fix so both left and right subtrees are mirrored.

fn buggy_mirror(root: &Tree) -> Tree {
    match root {
        None => None,
        Some(node) => {
            // BUG: right side is mirrored but left side is just copied (not mirrored)
            let new_left = buggy_mirror(&node.right);  // correct: mirror right -> new left
            let new_right = clone_tree(&node.left);      // BUG: should mirror, not just clone
            Some(Box::new(TreeNode {
                value: node.value,
                left: new_left,
                right: new_right,
            }))
        }
    }
}

/// Helper: simple tree clone (not mirror). Used by the buggy function.
fn clone_tree(root: &Tree) -> Tree {
    match root {
        None => None,
        Some(node) => Some(Box::new(TreeNode {
            value: node.value,
            left: clone_tree(&node.left),
            right: clone_tree(&node.right),
        })),
    }
}

/// Helper: collect inorder traversal for testing.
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

// --- Tests ---

run_tests! {
    "Debug BST",

    "buggy_contains finds existing value" => {
        let tree = build_tree(&[10, 5, 15, 3, 7]);
        assert!(buggy_contains(&tree, 7));
        assert!(buggy_contains(&tree, 3));
    },

    "buggy_contains returns false for missing" => {
        let tree = build_tree(&[10, 5, 15, 3, 7]);
        assert!(!buggy_contains(&tree, 4));
        assert!(!buggy_contains(&tree, 20));
    },

    "buggy_count_leaves correct count" => {
        //       10
        //      /  \
        //     5   15
        //    / \
        //   3   7
        let tree = build_tree(&[10, 5, 15, 3, 7]);
        assert_eq!(buggy_count_leaves(&tree), 3); // leaves: 3, 7, 15
    },

    "buggy_count_leaves single node" => {
        let tree = build_tree(&[42]);
        assert_eq!(buggy_count_leaves(&tree), 1);
    },

    "buggy_is_bst valid BST" => {
        let tree = build_tree(&[10, 5, 15, 3, 7]);
        assert!(buggy_is_bst(&tree));
    },

    "buggy_is_bst invalid BST" => {
        // Manually construct an invalid BST: left child > parent
        let invalid = Some(Box::new(TreeNode {
            value: 10,
            left: Some(Box::new(TreeNode { value: 20, left: None, right: None })),
            right: Some(Box::new(TreeNode { value: 15, left: None, right: None })),
        }));
        assert!(!buggy_is_bst(&invalid));
    },

    "buggy_mirror basic" => {
        let tree = build_tree(&[10, 5, 15]);
        let mirrored = buggy_mirror(&tree);
        // Original inorder: [5, 10, 15]
        // Mirrored inorder: [15, 10, 5]
        assert_eq!(inorder(&mirrored), vec![15, 10, 5]);
    },

    "buggy_mirror deeper tree" => {
        let tree = build_tree(&[10, 5, 15, 3, 7]);
        let mirrored = buggy_mirror(&tree);
        // Original inorder: [3, 5, 7, 10, 15]
        // Mirrored inorder: [15, 10, 7, 5, 3]
        assert_eq!(inorder(&mirrored), vec![15, 10, 7, 5, 3]);
    },
}
