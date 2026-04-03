/// # Closures and Iterators Kata -- Solution
///
/// Demonstrates closures, higher-order functions, and iterator chains.

use kata_harness::run_tests;

// --- Closure functions ---

/// Apply a function to a value and return the result.
fn apply<F: Fn(i32) -> i32>(f: F, x: i32) -> i32 {
    f(x)
}

/// Return a closure that multiplies its argument by factor.
fn make_multiplier(factor: i32) -> impl Fn(i32) -> i32 {
    move |x| x * factor
}

/// Count how many elements in the slice satisfy the predicate.
fn count_matching<F: Fn(&i32) -> bool>(slice: &[i32], predicate: F) -> usize {
    slice.iter().filter(|x| predicate(x)).count()
}

// --- Iterator functions ---

/// Compute 1^2 + 2^2 + ... + n^2 using iterator methods.
fn sum_of_squares(n: u32) -> u32 {
    (1..=n).map(|x| x * x).sum()
}

/// Return all even Fibonacci numbers less than or equal to limit.
/// Fibonacci sequence: 0, 1, 1, 2, 3, 5, 8, 13, 21, 34, ...
fn even_fibonacci(limit: u64) -> Vec<u64> {
    let mut fibs = Vec::new();
    let (mut a, mut b) = (0u64, 1u64);
    while a <= limit {
        if a % 2 == 0 {
            fibs.push(a);
        }
        let next = a + b;
        a = b;
        b = next;
    }
    fibs
}

/// Flatten a slice of Vecs into one sorted Vec.
fn flatten_and_sort(nested: &[Vec<i32>]) -> Vec<i32> {
    let mut result: Vec<i32> = nested.iter().flatten().copied().collect();
    result.sort();
    result
}

/// Return the length of each whitespace-separated word in the sentence.
fn word_lengths(sentence: &str) -> Vec<usize> {
    sentence.split_whitespace().map(|w| w.len()).collect()
}

// --- Tests ---

run_tests! {
    "Closures and Iterators",

    "apply: double function" => {
        let result = apply(|x| x * 2, 5);
        assert_eq!(result, 10);
    },

    "apply: add ten" => {
        let result = apply(|x| x + 10, 3);
        assert_eq!(result, 13);
    },

    "make_multiplier: times 3" => {
        let triple = make_multiplier(3);
        assert_eq!(triple(5), 15);
        assert_eq!(triple(0), 0);
        assert_eq!(triple(-2), -6);
    },

    "make_multiplier: times 0" => {
        let zero = make_multiplier(0);
        assert_eq!(zero(100), 0);
    },

    "count_matching: even numbers" => {
        let data = vec![1, 2, 3, 4, 5, 6, 7, 8, 9, 10];
        assert_eq!(count_matching(&data, |x| x % 2 == 0), 5);
    },

    "count_matching: greater than 5" => {
        let data = vec![1, 2, 3, 4, 5, 6, 7, 8, 9, 10];
        assert_eq!(count_matching(&data, |x| *x > 5), 5);
    },

    "sum_of_squares: 1..=5" => {
        assert_eq!(sum_of_squares(5), 55);
    },

    "sum_of_squares: edge cases" => {
        assert_eq!(sum_of_squares(0), 0);
        assert_eq!(sum_of_squares(1), 1);
        assert_eq!(sum_of_squares(10), 385);
    },

    "even_fibonacci: up to 34" => {
        assert_eq!(even_fibonacci(34), vec![0, 2, 8, 34]);
    },

    "even_fibonacci: up to 10" => {
        assert_eq!(even_fibonacci(10), vec![0, 2, 8]);
    },

    "flatten_and_sort" => {
        let nested = vec![vec![3, 1], vec![4, 1, 5], vec![9, 2, 6]];
        assert_eq!(flatten_and_sort(&nested), vec![1, 1, 2, 3, 4, 5, 6, 9]);
    },

    "word_lengths" => {
        assert_eq!(word_lengths("hello world"), vec![5, 5]);
        assert_eq!(word_lengths("Rust is great"), vec![4, 2, 5]);
        assert_eq!(word_lengths(""), Vec::<usize>::new());
    },
}
