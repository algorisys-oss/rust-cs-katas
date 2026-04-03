/// # B-Tree Kata
///
/// Build a simplified B-tree of order 3 (each node holds at most 2 keys and
/// 3 children). Implements insert with node splitting, search, in-order
/// traversal, and height calculation.
///
/// ## Types:
/// ```
/// struct BTreeNode { keys: Vec<i32>, children: Vec<BTreeNode>, leaf: bool }
/// struct BTree { root: Option<BTreeNode> }
/// ```
///
/// ## Functions to implement:
/// - `BTree::new() -> BTree`
/// - `BTree::insert(&mut self, key: i32)`
/// - `BTree::contains(&self, key: i32) -> bool`
/// - `BTree::inorder(&self) -> Vec<i32>`
/// - `BTree::height(&self) -> usize`
///
/// ## Hints:
/// - Order 3 means max 2 keys per node, max 3 children
/// - When a node has 3 keys, split: promote middle key to parent
/// - Insert always starts at a leaf; splits propagate upward
/// - contains: at each node, find the right child to descend into
/// - inorder: interleave children and keys (child0, key0, child1, key1, child2)
///
/// ## Tests: 10

use kata_harness::run_tests;

// --- B-Tree types ---

const MAX_KEYS: usize = 2; // Order 3: at most 2 keys per node

#[derive(Debug, Clone)]
struct BTreeNode {
    keys: Vec<i32>,
    children: Vec<BTreeNode>,
    leaf: bool,
}

struct BTree {
    root: Option<BTreeNode>,
}

impl BTreeNode {
    /// Create a new leaf node with no keys.
    fn new_leaf() -> BTreeNode {
        // TODO: create a BTreeNode with empty keys, empty children, leaf=true
        todo!()
    }

    /// Check if this node is full (has MAX_KEYS + 1 keys, needing a split).
    fn is_overfull(&self) -> bool {
        self.keys.len() > MAX_KEYS
    }

    /// Split an overfull node into (left, median_key, right).
    /// The middle key is promoted; left gets keys before it, right gets keys after.
    fn split(self) -> (BTreeNode, i32, BTreeNode) {
        // TODO: find the middle index (keys.len() / 2)
        // median = keys[mid]
        // left node gets keys[..mid] and children[..=mid]
        // right node gets keys[mid+1..] and children[mid+1..]
        // Both are leaves only if the original was a leaf
        todo!()
    }

    /// Insert a key into this subtree. Returns the node (possibly modified).
    /// If the node becomes overfull after insertion, the caller handles the split.
    fn insert(self, _key: i32) -> BTreeNode {
        // TODO:
        // If leaf: insert key in sorted position
        // If internal: find the child to descend into, recurse, check if child is overfull
        //   If child is overfull: split it, insert median into self.keys, replace child with left/right
        todo!()
    }

    /// Search for a key in this subtree.
    fn contains(&self, _key: i32) -> bool {
        // TODO: check if key is in self.keys
        // If not and this is a leaf, return false
        // If not and this is internal, descend into the correct child
        todo!()
    }

    /// Return all keys in this subtree in sorted order (in-order traversal).
    fn inorder(&self) -> Vec<i32> {
        // TODO: for each index i, collect children[i].inorder(), then keys[i]
        // Don't forget the last child (children may have one more element than keys)
        todo!()
    }

    /// Return the height of this subtree. A leaf has height 1.
    fn height(&self) -> usize {
        // TODO: if leaf, return 1; otherwise 1 + height of first child
        // (all children have the same height in a valid B-tree)
        todo!()
    }
}

impl BTree {
    /// Create a new empty B-tree.
    fn new() -> BTree {
        // TODO: create a BTree with root = None
        todo!()
    }

    /// Insert a key into the B-tree.
    fn insert(&mut self, _key: i32) {
        // TODO:
        // If root is None, create a new leaf with the key
        // Otherwise, insert into the root; if root becomes overfull, split it
        //   and create a new root with the median key and two children
        todo!()
    }

    /// Check if the B-tree contains a key.
    fn contains(&self, _key: i32) -> bool {
        // TODO: delegate to root node's contains, or return false if empty
        todo!()
    }

    /// Return all keys in sorted order.
    fn inorder(&self) -> Vec<i32> {
        // TODO: delegate to root node's inorder, or return empty vec
        todo!()
    }

    /// Return the height of the tree. An empty tree has height 0.
    fn height(&self) -> usize {
        // TODO: delegate to root node's height, or return 0 if empty
        todo!()
    }
}

// --- Tests ---

run_tests! {
    "B-Tree (Order 3)",

    "new tree is empty" => {
        let tree = BTree::new();
        assert_eq!(tree.inorder(), Vec::<i32>::new());
        assert_eq!(tree.height(), 0);
    },

    "insert single key" => {
        let mut tree = BTree::new();
        tree.insert(10);
        assert_eq!(tree.inorder(), vec![10]);
        assert_eq!(tree.height(), 1);
    },

    "insert two keys into leaf" => {
        let mut tree = BTree::new();
        tree.insert(10);
        tree.insert(20);
        assert_eq!(tree.inorder(), vec![10, 20]);
        assert_eq!(tree.height(), 1);
    },

    "insert three keys causes split" => {
        let mut tree = BTree::new();
        tree.insert(10);
        tree.insert(20);
        tree.insert(5);
        // Root should split: median=10, left=[5], right=[20]
        assert_eq!(tree.inorder(), vec![5, 10, 20]);
        assert_eq!(tree.height(), 2);
    },

    "insert maintains sorted order" => {
        let mut tree = BTree::new();
        for &v in &[30, 10, 20, 50, 40, 5, 15] {
            tree.insert(v);
        }
        assert_eq!(tree.inorder(), vec![5, 10, 15, 20, 30, 40, 50]);
    },

    "contains finds inserted keys" => {
        let mut tree = BTree::new();
        for &v in &[10, 20, 5, 15, 25] {
            tree.insert(v);
        }
        assert!(tree.contains(10));
        assert!(tree.contains(5));
        assert!(tree.contains(25));
    },

    "contains returns false for missing keys" => {
        let mut tree = BTree::new();
        for &v in &[10, 20, 5] {
            tree.insert(v);
        }
        assert!(!tree.contains(1));
        assert!(!tree.contains(15));
        assert!(!tree.contains(100));
    },

    "contains on empty tree" => {
        let tree = BTree::new();
        assert!(!tree.contains(1));
    },

    "height grows with splits" => {
        let mut tree = BTree::new();
        tree.insert(10);
        assert_eq!(tree.height(), 1);
        tree.insert(20);
        assert_eq!(tree.height(), 1);
        tree.insert(5);
        assert_eq!(tree.height(), 2); // split happened
    },

    "many inserts maintain correctness" => {
        let mut tree = BTree::new();
        let values: Vec<i32> = (1..=20).collect();
        for &v in &values {
            tree.insert(v);
        }
        assert_eq!(tree.inorder(), values);
        // All values should be findable
        for &v in &values {
            assert!(tree.contains(v));
        }
        assert!(!tree.contains(0));
        assert!(!tree.contains(21));
    },
}
