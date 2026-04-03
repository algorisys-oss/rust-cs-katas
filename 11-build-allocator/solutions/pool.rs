/// # Pool Allocator Kata -- Solution
///
/// A fixed-size block pool allocator using a Vec<usize> free list.

use kata_harness::run_tests;

struct Pool {
    block_size: usize,
    storage: Vec<u8>,
    free_list: Vec<usize>,
    num_blocks: usize,
}

impl Pool {
    /// Create a new pool with `num_blocks` blocks of `block_size` bytes each.
    fn new(block_size: usize, num_blocks: usize) -> Pool {
        let storage = vec![0u8; block_size * num_blocks];
        let free_list: Vec<usize> = (0..num_blocks).collect();
        Pool {
            block_size,
            storage,
            free_list,
            num_blocks,
        }
    }

    /// Allocate a block. Returns the block index, or None if the pool is exhausted.
    fn alloc(&mut self) -> Option<usize> {
        self.free_list.pop()
    }

    /// Free a block by its index, returning it to the pool.
    /// Panics if the index is invalid or the block is already free (double-free).
    fn free(&mut self, index: usize) {
        assert!(
            index < self.num_blocks,
            "Pool::free: index {} out of range (num_blocks = {})",
            index,
            self.num_blocks
        );
        assert!(
            !self.free_list.contains(&index),
            "Pool::free: double free detected for index {}",
            index
        );
        self.free_list.push(index);
    }

    /// Return the number of blocks currently available for allocation.
    fn available(&self) -> usize {
        self.free_list.len()
    }

    /// Check whether an index refers to a valid block in this pool.
    fn is_valid_index(&self, index: usize) -> bool {
        index < self.num_blocks
    }
}

// --- Tests ---

run_tests! {
    "Pool Allocator",

    "new pool has all blocks available" => {
        let pool = Pool::new(64, 8);
        assert_eq!(pool.available(), 8);
    },

    "alloc returns a valid block index" => {
        let mut pool = Pool::new(64, 8);
        let idx = pool.alloc().unwrap();
        assert!(pool.is_valid_index(idx));
        assert_eq!(pool.available(), 7);
    },

    "alloc multiple blocks" => {
        let mut pool = Pool::new(32, 4);
        let a = pool.alloc().unwrap();
        let b = pool.alloc().unwrap();
        let c = pool.alloc().unwrap();
        assert_ne!(a, b);
        assert_ne!(b, c);
        assert_ne!(a, c);
        assert_eq!(pool.available(), 1);
    },

    "alloc returns None when exhausted" => {
        let mut pool = Pool::new(16, 2);
        pool.alloc().unwrap();
        pool.alloc().unwrap();
        assert!(pool.alloc().is_none());
        assert_eq!(pool.available(), 0);
    },

    "free returns block to pool" => {
        let mut pool = Pool::new(64, 4);
        let idx = pool.alloc().unwrap();
        assert_eq!(pool.available(), 3);
        pool.free(idx);
        assert_eq!(pool.available(), 4);
    },

    "freed block can be reallocated" => {
        let mut pool = Pool::new(64, 2);
        let a = pool.alloc().unwrap();
        let b = pool.alloc().unwrap();
        assert!(pool.alloc().is_none());
        pool.free(a);
        let c = pool.alloc().unwrap();
        assert_eq!(c, a);
        assert_eq!(pool.available(), 0);
    },

    "is_valid_index rejects out-of-range" => {
        let pool = Pool::new(64, 4);
        assert!(pool.is_valid_index(0));
        assert!(pool.is_valid_index(3));
        assert!(!pool.is_valid_index(4));
        assert!(!pool.is_valid_index(100));
    },

    "alloc and free cycle" => {
        let mut pool = Pool::new(16, 3);
        let a = pool.alloc().unwrap();
        let b = pool.alloc().unwrap();
        let c = pool.alloc().unwrap();
        assert!(pool.alloc().is_none());
        pool.free(a);
        pool.free(b);
        pool.free(c);
        assert_eq!(pool.available(), 3);
        assert!(pool.alloc().is_some());
        assert!(pool.alloc().is_some());
        assert!(pool.alloc().is_some());
        assert!(pool.alloc().is_none());
    },

    "double free panics" => {
        let mut pool = Pool::new(64, 4);
        let idx = pool.alloc().unwrap();
        pool.free(idx);
        let result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            pool.free(idx);
        }));
        assert!(result.is_err());
    },

    "storage size is block_size * num_blocks" => {
        let pool = Pool::new(128, 16);
        assert_eq!(pool.storage.len(), 128 * 16);
    },
}
