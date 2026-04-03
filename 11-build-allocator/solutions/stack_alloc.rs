/// # Stack Allocator Kata -- Solution
///
/// A LIFO stack allocator with marker-based partial freeing.

use kata_harness::run_tests;

struct StackAlloc {
    storage: Vec<u8>,
    offset: usize,
    markers: Vec<usize>,
}

impl StackAlloc {
    /// Create a new stack allocator with the given capacity in bytes.
    fn new(capacity: usize) -> StackAlloc {
        StackAlloc {
            storage: vec![0u8; capacity],
            offset: 0,
            markers: Vec::new(),
        }
    }

    /// Allocate `size` bytes. Returns the offset where the allocation starts,
    /// or None if there isn't enough space.
    fn alloc(&mut self, size: usize) -> Option<usize> {
        if self.offset + size > self.storage.len() {
            return None;
        }
        let start = self.offset;
        self.offset += size;
        Some(start)
    }

    /// Save the current offset as a marker for later rollback.
    fn save_marker(&mut self) -> usize {
        let marker = self.offset;
        self.markers.push(marker);
        marker
    }

    /// Free all allocations made after the given marker.
    /// The marker must be the most recently saved marker (LIFO order).
    fn free_to_marker(&mut self, marker: usize) {
        let top = self.markers.pop().expect(
            "StackAlloc::free_to_marker: no markers saved",
        );
        assert_eq!(
            top, marker,
            "StackAlloc::free_to_marker: marker {} does not match top of stack ({}). \
             Markers must be freed in LIFO order.",
            marker, top
        );
        self.offset = marker;
    }

    /// Return the number of bytes currently allocated.
    fn used(&self) -> usize {
        self.offset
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
        assert!(alloc.alloc(1).is_none());
        alloc.free_to_marker(marker);
        let off = alloc.alloc(32).unwrap();
        assert_eq!(off, 16);
    },

    "nested markers (LIFO)" => {
        let mut alloc = StackAlloc::new(256);
        alloc.alloc(8).unwrap();
        let m1 = alloc.save_marker();
        alloc.alloc(16).unwrap();
        let m2 = alloc.save_marker();
        alloc.alloc(32).unwrap();
        assert_eq!(alloc.used(), 56);
        alloc.free_to_marker(m2);
        assert_eq!(alloc.used(), 24);
        alloc.free_to_marker(m1);
        assert_eq!(alloc.used(), 8);
    },

    "wrong marker order panics" => {
        let mut alloc = StackAlloc::new(256);
        alloc.alloc(8).unwrap();
        let m1 = alloc.save_marker();
        alloc.alloc(16).unwrap();
        let _m2 = alloc.save_marker();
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
        alloc.alloc(32).unwrap();
        let marker = alloc.save_marker();
        alloc.alloc(64).unwrap();
        alloc.alloc(16).unwrap();
        assert_eq!(alloc.used(), 112);
        alloc.free_to_marker(marker);
        assert_eq!(alloc.used(), 32);
        let off = alloc.alloc(48).unwrap();
        assert_eq!(off, 32);
        assert_eq!(alloc.used(), 80);
    },
}
