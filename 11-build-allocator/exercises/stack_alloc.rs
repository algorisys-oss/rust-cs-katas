/// # Stack Allocator Kata
///
/// Build a LIFO (last-in, first-out) stack allocator.
/// Like the arena, it bumps a pointer forward to allocate.
/// Unlike the arena, it supports partial freeing via "markers" --
/// you can save the current offset, then later roll back to it.
///
/// ## Functions to implement:
/// - `StackAlloc::new(capacity: usize) -> StackAlloc`
/// - `StackAlloc::alloc(&mut self, size: usize) -> Option<usize>` -- bump allocate
/// - `StackAlloc::save_marker(&mut self) -> usize` -- save current offset
/// - `StackAlloc::free_to_marker(&mut self, marker: usize)` -- rollback to marker
/// - `StackAlloc::used(&self) -> usize`
///
/// ## Hints:
/// - `alloc()` is like the arena: bump offset, return old offset
/// - `save_marker()` records the current offset in a markers Vec and returns it
/// - `free_to_marker()` sets offset back to the marker value
/// - Markers must be freed in LIFO order (validate this!)
///
/// ## Tests: 10

use kata_harness::run_tests;

struct StackAlloc {
    storage: Vec<u8>,
    offset: usize,
    markers: Vec<usize>,
}

impl StackAlloc {
    /// Create a new stack allocator with the given capacity in bytes.
    fn new(_capacity: usize) -> StackAlloc {
        // TODO: allocate storage, set offset to 0, empty markers vec
        todo!()
    }

    /// Allocate `size` bytes. Returns the offset where the allocation starts,
    /// or None if there isn't enough space.
    fn alloc(&mut self, _size: usize) -> Option<usize> {
        // TODO:
        // 1. Check if offset + size <= capacity
        // 2. Save current offset as the start of this allocation
        // 3. Bump offset forward by size
        // 4. Return Some(start)
        todo!()
    }

    /// Save the current offset as a marker for later rollback.
    /// Returns the marker value (which is the current offset).
    fn save_marker(&mut self) -> usize {
        // TODO: push current offset onto markers vec and return it
        todo!()
    }

    /// Free all allocations made after the given marker.
    /// The marker must be the most recently saved marker (LIFO order).
    /// Panics if the marker doesn't match the top of the markers stack.
    fn free_to_marker(&mut self, _marker: usize) {
        // TODO:
        // 1. Pop the top marker from the markers stack
        // 2. Verify it matches the given marker value (panic if not)
        // 3. Set offset back to the marker value
        todo!()
    }

    /// Return the number of bytes currently allocated.
    fn used(&self) -> usize {
        // TODO: return current offset
        todo!()
    }
}

// --- Tests ---

run_tests! {
    "Stack Allocator",

    "new allocator starts empty" => {
        let alloc = StackAlloc::new(512);
        assert_eq!(alloc.used(), 0);
    },

    "simple allocation" => {
        let mut alloc = StackAlloc::new(256);
        let off = alloc.alloc(32).unwrap();
        assert_eq!(off, 0);
        assert_eq!(alloc.used(), 32);
    },

    "sequential allocations" => {
        let mut alloc = StackAlloc::new(256);
        let a = alloc.alloc(16).unwrap();
        let b = alloc.alloc(24).unwrap();
        assert_eq!(a, 0);
        assert_eq!(b, 16);
        assert_eq!(alloc.used(), 40);
    },

    "returns None when full" => {
        let mut alloc = StackAlloc::new(32);
        alloc.alloc(32).unwrap();
        assert!(alloc.alloc(1).is_none());
    },

    "save and restore marker" => {
        let mut alloc = StackAlloc::new(256);
        alloc.alloc(16).unwrap();
        let marker = alloc.save_marker();
        assert_eq!(marker, 16);
        alloc.alloc(32).unwrap();
        assert_eq!(alloc.used(), 48);
        alloc.free_to_marker(marker);
        assert_eq!(alloc.used(), 16);
    },

    "freed space can be reused" => {
        let mut alloc = StackAlloc::new(64);
        alloc.alloc(16).unwrap();
        let marker = alloc.save_marker();
        alloc.alloc(48).unwrap();
        assert!(alloc.alloc(1).is_none()); // full
        alloc.free_to_marker(marker);
        let off = alloc.alloc(32).unwrap();
        assert_eq!(off, 16); // reuses freed space
    },

    "nested markers (LIFO)" => {
        let mut alloc = StackAlloc::new(256);
        alloc.alloc(8).unwrap();
        let m1 = alloc.save_marker();  // marker at 8
        alloc.alloc(16).unwrap();
        let m2 = alloc.save_marker();  // marker at 24
        alloc.alloc(32).unwrap();
        assert_eq!(alloc.used(), 56);
        // Free inner marker first (LIFO)
        alloc.free_to_marker(m2);
        assert_eq!(alloc.used(), 24);
        // Then free outer marker
        alloc.free_to_marker(m1);
        assert_eq!(alloc.used(), 8);
    },

    "wrong marker order panics" => {
        let mut alloc = StackAlloc::new(256);
        alloc.alloc(8).unwrap();
        let m1 = alloc.save_marker();
        alloc.alloc(16).unwrap();
        let _m2 = alloc.save_marker();
        // Try to free m1 before m2 -- should panic (not LIFO order)
        let result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            alloc.free_to_marker(m1);
        }));
        assert!(result.is_err());
    },

    "free_to_marker with no markers panics" => {
        let mut alloc = StackAlloc::new(256);
        alloc.alloc(16).unwrap();
        let result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            alloc.free_to_marker(0);
        }));
        assert!(result.is_err());
    },

    "full lifecycle: alloc, mark, alloc, free, alloc" => {
        let mut alloc = StackAlloc::new(128);
        // Phase 1: allocate some base data
        alloc.alloc(32).unwrap();
        let marker = alloc.save_marker();
        // Phase 2: temporary allocations
        alloc.alloc(64).unwrap();
        alloc.alloc(16).unwrap();
        assert_eq!(alloc.used(), 112);
        // Phase 3: free temporaries
        alloc.free_to_marker(marker);
        assert_eq!(alloc.used(), 32);
        // Phase 4: allocate new data in reclaimed space
        let off = alloc.alloc(48).unwrap();
        assert_eq!(off, 32);
        assert_eq!(alloc.used(), 80);
    },
}
