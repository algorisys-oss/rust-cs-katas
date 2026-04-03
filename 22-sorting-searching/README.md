# Module 22: Sorting and Searching

## Why Sorting Matters

Sorting is one of the most fundamental operations in computer science. Once data
is sorted, many other operations become dramatically faster:
- **Searching**: binary search is O(log n) on sorted data vs O(n) on unsorted
- **Duplicates**: sorted data puts duplicates next to each other
- **Merging**: merging two sorted lists is O(n)
- **Statistics**: median, percentiles, min/max are trivial on sorted data

## Simple Sorts: O(n^2)

### Bubble Sort

Repeatedly walk through the list, swapping adjacent elements that are out of
order. Each pass "bubbles" the largest unsorted element to its correct position.

```
Pass 1: [5, 3, 8, 1] -> [3, 5, 1, 8]   (8 bubbles to the end)
Pass 2: [3, 5, 1, 8] -> [3, 1, 5, 8]   (5 bubbles to position)
Pass 3: [3, 1, 5, 8] -> [1, 3, 5, 8]   (3 bubbles to position)
```

- Time: O(n^2) worst/average, O(n) best (already sorted)
- Space: O(1) -- sorts in place
- Stable: yes (equal elements keep their relative order)

### Insertion Sort

Build the sorted portion one element at a time. For each new element, shift
larger elements right to make room, then insert.

```
[5, 3, 8, 1]
 ^sorted

[3, 5, 8, 1]    insert 3 before 5
 ^^^^sorted

[3, 5, 8, 1]    8 is already in place
 ^^^^^^^sorted

[1, 3, 5, 8]    insert 1 before everything
 ^^^^^^^^^^sorted
```

- Time: O(n^2) worst/average, O(n) best (already sorted)
- Space: O(1)
- Stable: yes
- Great for small arrays and nearly-sorted data

## Efficient Sorts: O(n log n)

### Merge Sort

Divide the array in half, recursively sort each half, then merge the two sorted
halves. This is the classic "divide and conquer" algorithm.

```
          [5, 3, 8, 1]
          /           \
      [5, 3]        [8, 1]        <- split
      /    \        /    \
    [5]   [3]    [8]    [1]       <- base case
      \    /        \    /
      [3, 5]        [1, 8]        <- merge
          \           /
          [1, 3, 5, 8]            <- merge
```

- Time: O(n log n) always (guaranteed)
- Space: O(n) -- needs auxiliary array for merging
- Stable: yes

### Quicksort

Pick a "pivot" element, partition the array so that everything less than the
pivot is on the left and everything greater is on the right, then recursively
sort each side.

```
[5, 3, 8, 1, 7]    pivot = 5
 ^
Partition: [3, 1] [5] [8, 7]
            left   P   right

Recurse on [3, 1] and [8, 7]:
[1, 3] [5] [7, 8]

Result: [1, 3, 5, 7, 8]
```

- Time: O(n log n) average, O(n^2) worst (bad pivot choices)
- Space: O(log n) for recursion stack
- Not stable (partitioning can reorder equal elements)
- In practice, often the fastest general-purpose sort

## The Comparison-Based Lower Bound

Any sorting algorithm that works by comparing pairs of elements requires at
least O(n log n) comparisons in the worst case. This is a proven mathematical
lower bound -- you cannot do better with comparisons alone.

(Non-comparison sorts like counting sort and radix sort can beat this bound for
specific types of data.)

## Binary Search

Binary search finds a target value in a sorted array by repeatedly halving the
search space.

```
Find 7 in [1, 3, 5, 7, 9, 11, 13]:

Step 1: mid = 3 -> arr[3] = 7  FOUND!

Find 6 in [1, 3, 5, 7, 9, 11, 13]:

Step 1: mid = 3 -> arr[3] = 7 > 6, search left half
Step 2: mid = 1 -> arr[1] = 3 < 6, search right half
Step 3: mid = 2 -> arr[2] = 5 < 6, search right half
Step 4: low > high -> NOT FOUND
```

- Time: O(log n)
- Space: O(1) iterative, O(log n) recursive
- Requirement: array must be sorted

### Variations: Lower Bound and Upper Bound

- **Lower bound**: the first position where `target` could be inserted while
  maintaining sorted order (first element >= target)
- **Upper bound**: the first position *after* all elements equal to `target`
  (first element > target)

```
arr = [1, 3, 3, 3, 5, 7]

lower_bound(3) = 1    (index of first 3)
upper_bound(3) = 4    (index just past last 3)
count of 3s = upper_bound - lower_bound = 4 - 1 = 3
```

## Sorting in Rust

Rust's standard library provides several sorting methods on slices:

```rust
let mut v = vec![3, 1, 4, 1, 5];

v.sort();                          // sorts in ascending order (requires Ord)
v.sort_by(|a, b| b.cmp(a));       // sorts descending using a comparator
v.sort_by_key(|x| x.abs());       // sorts by a derived key

// For types that implement Ord:
// sort() is stable (preserves order of equal elements)
// sort_unstable() may be faster but doesn't preserve order
```

The `Ord` trait defines a total ordering. Types like `i32`, `String`, etc.
implement it. Floating-point types (`f32`, `f64`) implement `PartialOrd` but
not `Ord` (because NaN breaks total ordering), so you must use `sort_by`.

## Exercises

| Exercise | Binary | What you'll build |
|----------|--------|-------------------|
| `sorting.rs` | `ex-sorting` | Bubble sort, insertion sort, merge sort, quicksort |
| `binary_search.rs` | `ex-binary-search` | Binary search and its variations |

Run an exercise:
```bash
cargo run --bin ex-sorting -p kata-22-sorting-searching
```

Run the solution:
```bash
cargo run --bin sol-sorting -p kata-22-sorting-searching
```
