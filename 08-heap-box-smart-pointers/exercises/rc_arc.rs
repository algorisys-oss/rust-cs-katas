/// # Rc and Arc Kata
///
/// Practice shared ownership with Rc<T> and build a tree with shared nodes.
///
/// ## Functions to implement:
/// - `shared_owner() -> (Rc<String>, Rc<String>)` -- create two Rc clones of the same String
/// - `reference_count(rc: &Rc<String>) -> usize` -- return the strong reference count
/// - `make_tree() -> Rc<Node>` -- build a small tree with shared nodes
/// - `count_nodes(node: &Rc<Node>) -> usize` -- count all nodes via traversal
///
/// ## Hints:
/// - `Rc::new(value)` creates a new reference-counted pointer
/// - `Rc::clone(&rc)` increments the count (cheap! not a deep clone)
/// - `Rc::strong_count(&rc)` returns how many Rc pointers share the data
/// - For the tree: a node's children are `Vec<Rc<Node>>`, allowing shared nodes
///
/// ## Tests: 10

use kata_harness::run_tests;
use std::rc::Rc;

// --- A tree node with shared children ---

struct Node {
    value: i32,
    children: Vec<Rc<Node>>,
}

// --- Implement these functions ---

/// Create an Rc<String> containing "shared data", then clone it.
/// Return both the original and the clone as a tuple.
fn shared_owner() -> (Rc<String>, Rc<String>) {
    // TODO: create Rc::new(String::from("shared data"))
    // then Rc::clone it, return both
    todo!()
}

/// Return the strong reference count of the given Rc.
fn reference_count(_rc: &Rc<String>) -> usize {
    // TODO: use Rc::strong_count
    todo!()
}

/// Build this tree structure:
///
///        root (1)
///       /        \
///     left (2)   right (3)
///       \        /
///       shared (4)     <-- same node, shared by left and right!
///
/// Return the root as Rc<Node>.
fn make_tree() -> Rc<Node> {
    // TODO:
    // 1. Create shared = Rc::new(Node { value: 4, children: vec![] })
    // 2. Create left = Rc::new(Node { value: 2, children: vec![Rc::clone(&shared)] })
    // 3. Create right = Rc::new(Node { value: 3, children: vec![Rc::clone(&shared)] })
    // 4. Create root = Rc::new(Node { value: 1, children: vec![left, right] })
    // 5. Return root
    todo!()
}

/// Count the total number of nodes reachable from this node (including itself).
/// Note: shared nodes will be counted each time they are reached.
fn count_nodes(_node: &Rc<Node>) -> usize {
    // TODO: 1 (for this node) + sum of count_nodes for each child
    todo!()
}

run_tests! {
    "Rc and Arc",

    "shared_owner returns two Rc to same data" => {
        let (a, b) = shared_owner();
        assert_eq!(*a, *b);
        assert_eq!(*a, "shared data");
    },

    "shared_owner Rcs point to same allocation" => {
        let (a, b) = shared_owner();
        // Rc::ptr_eq checks if two Rcs point to the same allocation
        assert!(Rc::ptr_eq(&a, &b));
    },

    "reference_count returns correct count" => {
        let rc = Rc::new(String::from("test"));
        assert_eq!(reference_count(&rc), 1);
    },

    "reference_count after clone" => {
        let rc = Rc::new(String::from("test"));
        let _clone = Rc::clone(&rc);
        assert_eq!(reference_count(&rc), 2);
    },

    "reference_count after multiple clones" => {
        let rc = Rc::new(String::from("test"));
        let _c1 = Rc::clone(&rc);
        let _c2 = Rc::clone(&rc);
        let _c3 = Rc::clone(&rc);
        assert_eq!(reference_count(&rc), 4);
    },

    "reference_count decreases on drop" => {
        let rc = Rc::new(String::from("test"));
        let clone = Rc::clone(&rc);
        assert_eq!(reference_count(&rc), 2);
        drop(clone);
        assert_eq!(reference_count(&rc), 1);
    },

    "make_tree root has value 1" => {
        let tree = make_tree();
        assert_eq!(tree.value, 1);
    },

    "make_tree root has two children" => {
        let tree = make_tree();
        assert_eq!(tree.children.len(), 2);
        assert_eq!(tree.children[0].value, 2);
        assert_eq!(tree.children[1].value, 3);
    },

    "make_tree shared node is shared" => {
        let tree = make_tree();
        let left_child = &tree.children[0].children[0];
        let right_child = &tree.children[1].children[0];
        assert_eq!(left_child.value, 4);
        assert!(Rc::ptr_eq(left_child, right_child));
    },

    "count_nodes counts all reachable nodes" => {
        let tree = make_tree();
        // root(1) + left(2) + right(3) + shared(4) counted twice = 5
        assert_eq!(count_nodes(&tree), 5);
    },
}
