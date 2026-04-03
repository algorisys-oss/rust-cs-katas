/// # Binary Search Tree Kata
///
/// Build a BST from scratch using Rust's ownership model. The tree uses
/// `Option<Box<TreeNode>>` for safe, heap-allocated recursive nodes.
/// Insert takes ownership and returns the new tree (functional style).
///
/// ## Types:
/// ```
/// type Tree = Option<Box<TreeNode>>;
/// struct TreeNode { value: i32, left: Tree, right: Tree }
/// ```
///
/// ## Functions to implement:
/// - `insert(root: Tree, value: i32) -> Tree`
/// - `contains(root: &Tree, value: i32) -> bool`
/// - `min_value(root: &Tree) -> Option<i32>`
/// - `max_value(root: &Tree) -> Option<i32>`
/// - `inorder(root: &Tree) -> Vec<i32>`
/// - `preorder(root: &Tree) -> Vec<i32>`
/// - `height(root: &Tree) -> usize` -- empty tree has height 0
/// - `count_nodes(root: &Tree) -> usize`
///
/// ## Hints:
/// - insert: match on root; None -> create leaf; Some -> recurse left/right
/// - contains: like insert but read-only, return true when value matches
/// - min_value: keep going left until there's no left child
/// - inorder: left, then root, then right (produces sorted output for BST)
/// - preorder: root, then left, then right
/// - height: 1 + max(height(left), height(right)), 0 for None
///
/// ## Tests: 12

use kata_harness::run_tests;

// --- Tree types ---

type Tree = Option<Box<TreeNode>>;

struct TreeNode {
    value: i32,
    left: Tree,
    right: Tree,
}

// --- Functions ---

/// Insert a value into the BST. Takes ownership of the tree and returns the
/// new tree. Duplicates are ignored (not inserted again).
fn insert(_root: Tree, _value: i32) -> Tree {
    // TODO: if root is None, create a new leaf node
    // If value < node.value, recurse left; if value > node.value, recurse right
    // If equal, return the tree unchanged (no duplicates)
    todo!()
}

/// Check whether the BST contains the given value.
fn contains(_root: &Tree, _value: i32) -> bool {
    // TODO: match on root, compare value, recurse left or right
    todo!()
}

/// Return the minimum value in the BST, or None if the tree is empty.
fn min_value(_root: &Tree) -> Option<i32> {
    // TODO: go left as far as possible
    todo!()
}

/// Return the maximum value in the BST, or None if the tree is empty.
fn max_value(_root: &Tree) -> Option<i32> {
    // TODO: go right as far as possible
    todo!()
}

/// Return the values of the BST in in-order traversal (sorted order).
fn inorder(_root: &Tree) -> Vec<i32> {
    // TODO: recurse left, push root, recurse right
    todo!()
}

/// Return the values of the BST in pre-order traversal (root first).
fn preorder(_root: &Tree) -> Vec<i32> {
    // TODO: push root, recurse left, recurse right
    todo!()
}

/// Return the height of the tree. An empty tree has height 0.
/// A single node has height 1.
fn height(_root: &Tree) -> usize {
    // TODO: 0 for None, 1 + max(height(left), height(right)) for Some
    todo!()
}

/// Count the total number of nodes in the tree.
fn count_nodes(_root: &Tree) -> usize {
    // TODO: 0 for None, 1 + count_nodes(left) + count_nodes(right)
    todo!()
}

// Helper to build a test tree: insert values from a slice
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
