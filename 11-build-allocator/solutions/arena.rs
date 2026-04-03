/// # Arena (Bump) Allocator Kata -- Solution
///
/// A bump allocator using Vec<u8> as backing storage.
/// Returns offsets instead of raw pointers to stay in safe Rust.

use kata_harness::run_tests;

struct Arena {
    storage: Vec<u8>,
    offset: usize,
}

impl Arena {
    /// Create a new arena with the given capacity in bytes.
    fn new(capacity: usize) -> Arena {
        Arena {
            storage: vec![0u8; capacity],
            offset: 0,
        }
    }

    /// Allocate `size` bytes with the given alignment.
    /// Returns the offset into storage where the allocation starts, or None if full.
    fn alloc(&mut self, size: usize, align: usize) -> Option<usize> {
        // Round up offset to the next multiple of align
        let aligned = (self.offset + align - 1) & !(align - 1);
        if aligned + size > self.storage.len() {
            return None;
        }
        self.offset = aligned + size;
        Some(aligned)
    }

    /// Reset the arena, freeing all allocations at once.
    fn reset(&mut self) {
        self.offset = 0;
    }

    /// Return the number of bytes currently allocated (including alignment padding).
    fn used(&self) -> usize {
        self.offset
    }

    /// Return the total capacity of the arena in bytes.
    fn capacity(&self) -> usize {
        self.storage.len()
    }
}

// --- Tests ---

run_tests! {
    "Arena (Bump) Allocator",

    "new arena has correct capacity" => {
        let arena = Arena::new(1024);
        assert_eq!(arena.capacity(), 1024);
        assert_eq!(arena.used(), 0);
    },

    "simple allocation returns offset 0" => {
        let mut arena = Arena::new(256);
        let off = arena.alloc(16, 1).unwrap();
        assert_eq!(off, 0);
        assert_eq!(arena.used(), 16);
    },

    "sequential allocations are contiguous" => {
        let mut arena = Arena::new(256);
        let a = arena.alloc(8, 1).unwrap();
        let b = arena.alloc(8, 1).unwrap();
        assert_eq!(a, 0);
        assert_eq!(b, 8);
        assert_eq!(arena.used(), 16);
    },

    "alignment pads offset correctly" => {
        let mut arena = Arena::new(256);
        arena.alloc(5, 1).unwrap();
        let off = arena.alloc(4, 4).unwrap();
        assert_eq!(off, 8);
        assert_eq!(arena.used(), 12);
    },

    "8-byte alignment works" => {
        let mut arena = Arena::new(256);
        arena.alloc(3, 1).unwrap();
        let off = arena.alloc(8, 8).unwrap();
        assert_eq!(off, 8);
        assert_eq!(arena.used(), 16);
    },

    "already-aligned offset stays put" => {
        let mut arena = Arena::new(256);
        arena.alloc(8, 8).unwrap();
        let off = arena.alloc(4, 4).unwrap();
        assert_eq!(off, 8);
    },

    "returns None when full" => {
        let mut arena = Arena::new(16);
        let a = arena.alloc(16, 1);
        assert!(a.is_some());
        let b = arena.alloc(1, 1);
        assert!(b.is_none());
    },

    "returns None when alignment causes overflow" => {
        let mut arena = Arena::new(16);
        arena.alloc(13, 1).unwrap();
        let result = arena.alloc(1, 8);
        assert!(result.is_none());
    },

    "reset frees all allocations" => {
        let mut arena = Arena::new(64);
        arena.alloc(32, 1).unwrap();
        arena.alloc(16, 1).unwrap();
        assert_eq!(arena.used(), 48);
        arena.reset();
        assert_eq!(arena.used(), 0);
        let off = arena.alloc(8, 1).unwrap();
        assert_eq!(off, 0);
    },

    "multiple aligned allocations interleave correctly" => {
        let mut arena = Arena::new(128);
        let a = arena.alloc(1, 1).unwrap();
        let b = arena.alloc(4, 4).unwrap();
        let c = arena.alloc(1, 1).unwrap();
        let d = arena.alloc(8, 8).unwrap();
        assert_eq!(a, 0);
        assert_eq!(b, 4);
        assert_eq!(c, 8);
        assert_eq!(d, 16);
        assert_eq!(arena.used(), 24);
    },
}
