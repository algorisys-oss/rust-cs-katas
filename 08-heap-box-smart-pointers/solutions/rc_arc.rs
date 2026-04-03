/// # Rc and Arc Kata -- Solution
///
/// Reference implementation for shared ownership with Rc<T>.

use kata_harness::run_tests;
use std::rc::Rc;

struct Node {
    value: i32,
    children: Vec<Rc<Node>>,
}

fn shared_owner() -> (Rc<String>, Rc<String>) {
    let original = Rc::new(String::from("shared data"));
    let clone = Rc::clone(&original);
    (original, clone)
}

fn reference_count(rc: &Rc<String>) -> usize {
    Rc::strong_count(rc)
}

fn make_tree() -> Rc<Node> {
    let shared = Rc::new(Node {
        value: 4,
        children: vec![],
    });

    let left = Rc::new(Node {
        value: 2,
        children: vec![Rc::clone(&shared)],
    });

    let right = Rc::new(Node {
        value: 3,
        children: vec![Rc::clone(&shared)],
    });

    Rc::new(Node {
        value: 1,
        children: vec![left, right],
    })
}

fn count_nodes(node: &Rc<Node>) -> usize {
    1 + node.children.iter().map(count_nodes).sum::<usize>()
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
        assert_eq!(count_nodes(&tree), 5);
    },
}
