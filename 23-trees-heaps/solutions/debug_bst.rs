/// # Debug BST Kata -- Solution
///
/// All bugs have been fixed.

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

// -- Function 1 (FIXED: correct search directions) ----------------------------

fn buggy_contains(root: &Tree, value: i32) -> bool {
    match root {
        None => false,
        Some(node) => {
            if value == node.value {
                true
            } else if value < node.value {
                buggy_contains(&node.left, value)
            } else {
                buggy_contains(&node.right, value)
            }
        }
    }
}

// -- Function 2 (FIXED: leaf has BOTH children None) --------------------------

fn buggy_count_leaves(root: &Tree) -> usize {
    match root {
        None => 0,
        Some(node) => {
            if node.left.is_none() && node.right.is_none() {
                1
            } else {
                buggy_count_leaves(&node.left) + buggy_count_leaves(&node.right)
            }
        }
    }
}

// -- Function 3 (FIXED: update bounds when recursing) -------------------------

fn buggy_is_bst(root: &Tree) -> bool {
    fn check(node: &Tree, min: i64, max: i64) -> bool {
        match node {
            None => true,
            Some(n) => {
                let val = n.value as i64;
                if val <= min || val >= max {
                    return false;
                }
                check(&n.left, min, val) && check(&n.right, val, max)
            }
        }
    }
    check(root, i64::MIN, i64::MAX)
}

// -- Function 4 (FIXED: mirror both subtrees) ---------------------------------

fn buggy_mirror(root: &Tree) -> Tree {
    match root {
        None => None,
        Some(node) => {
            let new_left = buggy_mirror(&node.right);
            let new_right = buggy_mirror(&node.left);
            Some(Box::new(TreeNode {
                value: node.value,
                left: new_left,
                right: new_right,
            }))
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
        let tree = build_tree(&[10, 5, 15, 3, 7]);
        assert_eq!(buggy_count_leaves(&tree), 3);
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
        assert_eq!(inorder(&mirrored), vec![15, 10, 5]);
    },

    "buggy_mirror deeper tree" => {
        let tree = build_tree(&[10, 5, 15, 3, 7]);
        let mirrored = buggy_mirror(&tree);
        assert_eq!(inorder(&mirrored), vec![15, 10, 7, 5, 3]);
    },
}
