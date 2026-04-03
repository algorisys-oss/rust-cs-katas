/// # Box Basics Kata -- Solution
///
/// Reference implementation for heap allocation with Box<T> and recursive list.

use kata_harness::run_tests;

enum List {
    Cons(i32, Box<List>),
    Nil,
}

fn boxed_value(x: i32) -> Box<i32> {
    Box::new(x)
}

fn unbox(b: Box<i32>) -> i32 {
    *b
}

fn box_sum(a: Box<i32>, b: Box<i32>) -> i32 {
    *a + *b
}

fn list_from_vec(v: &[i32]) -> List {
    let mut list = List::Nil;
    for &item in v.iter().rev() {
        list = List::Cons(item, Box::new(list));
    }
    list
}

fn list_sum(list: &List) -> i32 {
    match list {
        List::Nil => 0,
        List::Cons(val, next) => val + list_sum(next),
    }
}

fn list_len(list: &List) -> usize {
    match list {
        List::Nil => 0,
        List::Cons(_, next) => 1 + list_len(next),
    }
}

run_tests! {
    "Box Basics",

    "boxed_value puts value on heap" => {
        let b = boxed_value(42);
        assert_eq!(*b, 42);
    },

    "boxed_value with zero" => {
        let b = boxed_value(0);
        assert_eq!(*b, 0);
    },

    "unbox extracts value from box" => {
        let b = Box::new(99);
        assert_eq!(unbox(b), 99);
    },

    "box_sum adds two boxed values" => {
        let a = Box::new(10);
        let b = Box::new(20);
        assert_eq!(box_sum(a, b), 30);
    },

    "box_sum with negative values" => {
        let a = Box::new(-5);
        let b = Box::new(15);
        assert_eq!(box_sum(a, b), 10);
    },

    "list_from_vec creates list from slice" => {
        let list = list_from_vec(&[1, 2, 3]);
        assert_eq!(list_sum(&list), 6);
    },

    "list_from_vec with empty slice" => {
        let list = list_from_vec(&[]);
        assert_eq!(list_sum(&list), 0);
        assert_eq!(list_len(&list), 0);
    },

    "list_sum sums all elements" => {
        let list = list_from_vec(&[10, 20, 30, 40]);
        assert_eq!(list_sum(&list), 100);
    },

    "list_len counts elements" => {
        let list = list_from_vec(&[1, 2, 3, 4, 5]);
        assert_eq!(list_len(&list), 5);
    },

    "list with single element" => {
        let list = list_from_vec(&[42]);
        assert_eq!(list_sum(&list), 42);
        assert_eq!(list_len(&list), 1);
    },
}
