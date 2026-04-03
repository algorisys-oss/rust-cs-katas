/// # Arena (Bump) Allocator Kata
///
/// Build an arena allocator that uses a `Vec<u8>` as backing storage.
/// "Allocating" bumps an offset forward. "Freeing" resets the entire arena.
///
/// Returns offsets (usize) into the storage rather than raw pointers,
/// keeping everything in safe Rust.
///
/// ## Functions to implement:
/// - `Arena::new(capacity: usize) -> Arena`
/// - `Arena::alloc(&mut self, size: usize, align: usize) -> Option<usize>`
/// - `Arena::reset(&mut self)`
/// - `Arena::used(&self) -> usize`
/// - `Arena::capacity(&self) -> usize`
///
/// ## Hints:
/// - Alignment formula: `aligned = (offset + align - 1) & !(align - 1)`
/// - `align` is always a power of 2
/// - Return `None` if the aligned offset + size exceeds capacity
/// - `reset()` just sets offset back to 0
///
/// ## Tests: 10

use kata_harness::run_tests;

struct Arena {
    storage: Vec<u8>,
    offset: usize,
}

impl Arena {
    /// Create a new arena with the given capacity in bytes.
    fn new(_capacity: usize) -> Arena {
        // TODO: allocate storage and initialize offset to 0
        todo!()
    }

    /// Allocate `size` bytes with the given alignment.
    /// Returns the offset into storage where the allocation starts, or None if full.
    /// `align` must be a power of 2.
    fn alloc(&mut self, _size: usize, _align: usize) -> Option<usize> {
        // TODO:
        // 1. Round up self.offset to the next multiple of `align`
        //    Formula: aligned = (offset + align - 1) & !(align - 1)
        // 2. Check if aligned + size <= capacity
        // 3. If yes, update offset and return Some(aligned)
        // 4. If no, return None
        todo!()
    }

    /// Reset the arena, freeing all allocations at once.
    fn reset(&mut self) {
        // TODO: set offset back to 0
        todo!()
    }

    /// Return the number of bytes currently allocated (including alignment padding).
    fn used(&self) -> usize {
        // TODO: return the current offset
        todo!()
    }

    /// Return the total capacity of the arena in bytes.
    fn capacity(&self) -> usize {
        // TODO: return the storage length
        todo!()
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
        // Allocate 5 bytes (no alignment requirement)
        arena.alloc(5, 1).unwrap();
        // Now offset is 5. Allocate with align=4, should start at 8.
        let off = arena.alloc(4, 4).unwrap();
        assert_eq!(off, 8);
        assert_eq!(arena.used(), 12);
    },

    "8-byte alignment works" => {
        let mut arena = Arena::new(256);
        arena.alloc(3, 1).unwrap();          // offset = 3
        let off = arena.alloc(8, 8).unwrap(); // should align to 8
        assert_eq!(off, 8);
        assert_eq!(arena.used(), 16);
    },

    "already-aligned offset stays put" => {
        let mut arena = Arena::new(256);
        arena.alloc(8, 8).unwrap();          // offset = 8
        let off = arena.alloc(4, 4).unwrap(); // 8 is already 4-aligned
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
        arena.alloc(13, 1).unwrap();   // offset = 13
        // Need align=8: rounds to 16. Then 16 + 1 = 17 > 16.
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
        // Can allocate again from the beginning
        let off = arena.alloc(8, 1).unwrap();
        assert_eq!(off, 0);
    },

    "multiple aligned allocations interleave correctly" => {
        let mut arena = Arena::new(128);
        let a = arena.alloc(1, 1).unwrap();   // offset 0, used 1
        let b = arena.alloc(4, 4).unwrap();   // aligned to 4, used 8
        let c = arena.alloc(1, 1).unwrap();   // offset 8, used 9
        let d = arena.alloc(8, 8).unwrap();   // aligned to 16, used 24
        assert_eq!(a, 0);
        assert_eq!(b, 4);
        assert_eq!(c, 8);
        assert_eq!(d, 16);
        assert_eq!(arena.used(), 24);
    },
}
