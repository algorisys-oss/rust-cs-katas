/// # B-Tree Kata -- Solution
///
/// Simplified B-tree of order 3 with insert, search, and traversal.

use kata_harness::run_tests;

const MAX_KEYS: usize = 2;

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
    fn new_leaf() -> BTreeNode {
        BTreeNode {
            keys: Vec::new(),
            children: Vec::new(),
            leaf: true,
        }
    }

    fn is_overfull(&self) -> bool {
        self.keys.len() > MAX_KEYS
    }

    fn split(mut self) -> (BTreeNode, i32, BTreeNode) {
        let mid = self.keys.len() / 2;
        let median = self.keys[mid];

        let right_keys = self.keys.split_off(mid + 1);
        self.keys.pop(); // remove the median

        let right_children = if self.children.len() > mid + 1 {
            self.children.split_off(mid + 1)
        } else {
            Vec::new()
        };

        let left = BTreeNode {
            keys: self.keys,
            children: self.children,
            leaf: self.leaf,
        };

        let right = BTreeNode {
            keys: right_keys,
            children: right_children,
            leaf: self.leaf,
        };

        (left, median, right)
    }

    fn insert(mut self, key: i32) -> BTreeNode {
        if self.leaf {
            // Find the right position and insert
            let pos = self.keys.iter().position(|&k| key < k).unwrap_or(self.keys.len());
            self.keys.insert(pos, key);
            self
        } else {
            // Find the child to descend into
            let pos = self.keys.iter().position(|&k| key < k).unwrap_or(self.keys.len());
            let child = self.children.remove(pos);
            let child = child.insert(key);

            if child.is_overfull() {
                let (left, median, right) = child.split();
                self.keys.insert(pos, median);
                self.children.insert(pos, left);
                self.children.insert(pos + 1, right);
            } else {
                self.children.insert(pos, child);
            }
            self
        }
    }

    fn contains(&self, key: i32) -> bool {
        if let Some(pos) = self.keys.iter().position(|&k| k == key) {
            let _ = pos;
            return true;
        }
        if self.leaf {
            return false;
        }
        let pos = self.keys.iter().position(|&k| key < k).unwrap_or(self.keys.len());
        self.children[pos].contains(key)
    }

    fn inorder(&self) -> Vec<i32> {
        let mut result = Vec::new();
        for i in 0..self.keys.len() {
            if i < self.children.len() {
                result.extend(self.children[i].inorder());
            }
            result.push(self.keys[i]);
        }
        if self.keys.len() < self.children.len() {
            result.extend(self.children[self.keys.len()].inorder());
        }
        result
    }

    fn height(&self) -> usize {
        if self.leaf {
            1
        } else {
            1 + self.children[0].height()
        }
    }
}

impl BTree {
    fn new() -> BTree {
        BTree { root: None }
    }

    fn insert(&mut self, key: i32) {
        match self.root.take() {
            None => {
                let mut node = BTreeNode::new_leaf();
                node.keys.push(key);
                self.root = Some(node);
            }
            Some(root) => {
                let root = root.insert(key);
                if root.is_overfull() {
                    let (left, median, right) = root.split();
                    let new_root = BTreeNode {
                        keys: vec![median],
                        children: vec![left, right],
                        leaf: false,
                    };
                    self.root = Some(new_root);
                } else {
                    self.root = Some(root);
                }
            }
        }
    }

    fn contains(&self, key: i32) -> bool {
        match &self.root {
            None => false,
            Some(root) => root.contains(key),
        }
    }

    fn inorder(&self) -> Vec<i32> {
        match &self.root {
            None => Vec::new(),
            Some(root) => root.inorder(),
        }
    }

    fn height(&self) -> usize {
        match &self.root {
            None => 0,
            Some(root) => root.height(),
        }
    }
}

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
        assert_eq!(tree.height(), 2);
    },

    "many inserts maintain correctness" => {
        let mut tree = BTree::new();
        let values: Vec<i32> = (1..=20).collect();
        for &v in &values {
            tree.insert(v);
        }
        assert_eq!(tree.inorder(), values);
        for &v in &values {
            assert!(tree.contains(v));
        }
        assert!(!tree.contains(0));
        assert!(!tree.contains(21));
    },
}
