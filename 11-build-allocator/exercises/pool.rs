/// # Pool Allocator Kata
///
/// Build a pool allocator that manages fixed-size blocks.
/// Uses a Vec<usize> free list to track available block indices.
///
/// ## Functions to implement:
/// - `Pool::new(block_size: usize, num_blocks: usize) -> Pool`
/// - `Pool::alloc(&mut self) -> Option<usize>` -- returns block index
/// - `Pool::free(&mut self, index: usize)` -- return block to free list
/// - `Pool::available(&self) -> usize` -- number of free blocks
/// - `Pool::is_valid_index(&self, index: usize) -> bool`
///
/// ## Hints:
/// - Initialize free_list with all indices [0, 1, 2, ..., num_blocks-1]
/// - `alloc()` pops from the free list
/// - `free()` pushes back to the free list (check for double-free!)
/// - `is_valid_index()` checks if index < num_blocks
///
/// ## Tests: 10

use kata_harness::run_tests;

struct Pool {
    block_size: usize,
    storage: Vec<u8>,
    free_list: Vec<usize>,
    num_blocks: usize,
}

impl Pool {
    /// Create a new pool with `num_blocks` blocks of `block_size` bytes each.
    fn new(_block_size: usize, _num_blocks: usize) -> Pool {
        // TODO:
        // 1. Allocate storage of size block_size * num_blocks
        // 2. Initialize free_list with all block indices [0, 1, ..., num_blocks-1]
        todo!()
    }

    /// Allocate a block. Returns the block index, or None if the pool is exhausted.
    fn alloc(&mut self) -> Option<usize> {
        // TODO: pop an index from the free list
        todo!()
    }

    /// Free a block by its index, returning it to the pool.
    /// Panics if the index is invalid or the block is already free.
    fn free(&mut self, _index: usize) {
        // TODO:
        // 1. Check that index is valid (< num_blocks)
        // 2. Check that index is not already in the free list (double-free detection)
        // 3. Push index back onto the free list
        todo!()
    }

    /// Return the number of blocks currently available for allocation.
    fn available(&self) -> usize {
        // TODO: return the length of the free list
        todo!()
    }

    /// Check whether an index refers to a valid block in this pool.
    fn is_valid_index(&self, _index: usize) -> bool {
        // TODO: return true if index < num_blocks
        todo!()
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
        assert_eq!(c, a); // reuses the freed block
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
        // Exhaust the pool
        let a = pool.alloc().unwrap();
        let b = pool.alloc().unwrap();
        let c = pool.alloc().unwrap();
        assert!(pool.alloc().is_none());
        // Free all
        pool.free(a);
        pool.free(b);
        pool.free(c);
        assert_eq!(pool.available(), 3);
        // Allocate again
        assert!(pool.alloc().is_some());
        assert!(pool.alloc().is_some());
        assert!(pool.alloc().is_some());
        assert!(pool.alloc().is_none());
    },

    "double free panics" => {
        let mut pool = Pool::new(64, 4);
        let idx = pool.alloc().unwrap();
        pool.free(idx);
        // Second free should panic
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
