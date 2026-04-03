/// # Git Object Store Kata
///
/// Build a content-addressable object store like git uses internally.
/// Objects are stored by their hash -- the content IS the address.
///
/// ## Types to implement:
/// - `ObjectStore { objects: HashMap<String, Vec<u8>> }`
/// - `TreeEntry { name: String, hash: String }`
///
/// ## Methods to implement:
/// - `ObjectStore::new() -> Self`
/// - `ObjectStore::store_blob(content: &[u8]) -> String` -- returns hash key
/// - `ObjectStore::get_blob(hash: &str) -> Option<Vec<u8>>`
/// - `ObjectStore::store_tree(entries: &[TreeEntry]) -> String`
/// - `ObjectStore::get_tree(hash: &str) -> Option<Vec<TreeEntry>>`
/// - `ObjectStore::num_objects() -> usize`
///
/// ## Hints:
/// - Use the FNV-1a hash from the sha1 exercise (copy the function)
/// - store_blob: hash the content, store it, return the hex hash
/// - store_tree: serialize entries to bytes (e.g., "name:hash\n"), then store
/// - get_tree: deserialize the bytes back to TreeEntry structs
///
/// ## Tests: 10

use kata_harness::run_tests;
use std::collections::HashMap;

// FNV-1a constants (same as sha1 exercise)
const FNV_OFFSET_BASIS: u64 = 14695981039346656037;
const FNV_PRIME: u64 = 1099511628211;

/// Compute the FNV-1a hash of the given byte slice.
fn fnv_hash(data: &[u8]) -> String {
    let mut hash = FNV_OFFSET_BASIS;
    for &byte in data {
        hash ^= byte as u64;
        hash = hash.wrapping_mul(FNV_PRIME);
    }
    format!("{:016x}", hash)
}

/// An entry in a tree object: a name and the hash of the object it points to.
#[derive(Debug, Clone, PartialEq)]
struct TreeEntry {
    name: String,
    hash: String,
}

/// A content-addressable object store. Objects are stored by their hash.
struct ObjectStore {
    objects: HashMap<String, Vec<u8>>,
}

impl ObjectStore {
    /// Create a new, empty object store.
    fn new() -> Self {
        // TODO: initialize with empty HashMap
        todo!()
    }

    /// Store a blob (raw bytes) and return its hash key.
    fn store_blob(&mut self, _content: &[u8]) -> String {
        // TODO: hash the content with fnv_hash, insert into objects, return hash
        todo!()
    }

    /// Retrieve a blob by its hash. Returns None if not found.
    fn get_blob(&self, _hash: &str) -> Option<Vec<u8>> {
        // TODO: look up in objects HashMap
        todo!()
    }

    /// Store a tree (list of entries) and return its hash key.
    /// Serialize entries as "name:hash\n" for each entry.
    fn store_tree(&mut self, _entries: &[TreeEntry]) -> String {
        // TODO: serialize entries to a byte string, then store like a blob
        todo!()
    }

    /// Retrieve and deserialize a tree by its hash.
    fn get_tree(&self, _hash: &str) -> Option<Vec<TreeEntry>> {
        // TODO: get the bytes, parse "name:hash\n" lines back to TreeEntry
        todo!()
    }

    /// Return the total number of objects stored.
    fn num_objects(&self) -> usize {
        // TODO: return HashMap length
        todo!()
    }
}

// --- Tests ---

run_tests! {
    "Git Object Store",

    "new store is empty" => {
        let store = ObjectStore::new();
        assert_eq!(store.num_objects(), 0);
    },

    "store and retrieve blob" => {
        let mut store = ObjectStore::new();
        let hash = store.store_blob(b"hello world");
        let data = store.get_blob(&hash).unwrap();
        assert_eq!(data, b"hello world");
    },

    "same content same hash" => {
        let mut store = ObjectStore::new();
        let h1 = store.store_blob(b"hello");
        let h2 = store.store_blob(b"hello");
        assert_eq!(h1, h2);
        assert_eq!(store.num_objects(), 1); // deduplicated!
    },

    "different content different hash" => {
        let mut store = ObjectStore::new();
        let h1 = store.store_blob(b"hello");
        let h2 = store.store_blob(b"world");
        assert_ne!(h1, h2);
        assert_eq!(store.num_objects(), 2);
    },

    "get nonexistent blob" => {
        let store = ObjectStore::new();
        assert!(store.get_blob("nonexistent").is_none());
    },

    "store and retrieve tree" => {
        let mut store = ObjectStore::new();
        let blob_hash = store.store_blob(b"file content");
        let entries = vec![TreeEntry {
            name: "hello.txt".to_string(),
            hash: blob_hash.clone(),
        }];
        let tree_hash = store.store_tree(&entries);
        let retrieved = store.get_tree(&tree_hash).unwrap();
        assert_eq!(retrieved.len(), 1);
        assert_eq!(retrieved[0].name, "hello.txt");
        assert_eq!(retrieved[0].hash, blob_hash);
    },

    "tree with multiple entries" => {
        let mut store = ObjectStore::new();
        let h1 = store.store_blob(b"content a");
        let h2 = store.store_blob(b"content b");
        let entries = vec![
            TreeEntry { name: "a.txt".to_string(), hash: h1.clone() },
            TreeEntry { name: "b.txt".to_string(), hash: h2.clone() },
        ];
        let tree_hash = store.store_tree(&entries);
        let retrieved = store.get_tree(&tree_hash).unwrap();
        assert_eq!(retrieved.len(), 2);
        assert_eq!(retrieved[0].name, "a.txt");
        assert_eq!(retrieved[1].name, "b.txt");
    },

    "get nonexistent tree" => {
        let store = ObjectStore::new();
        assert!(store.get_tree("nonexistent").is_none());
    },

    "tree hash is deterministic" => {
        let mut store = ObjectStore::new();
        let bh = store.store_blob(b"data");
        let entries = vec![TreeEntry { name: "f.txt".to_string(), hash: bh }];
        let t1 = store.store_tree(&entries);
        let t2 = store.store_tree(&entries);
        assert_eq!(t1, t2);
    },

    "objects count includes blobs and trees" => {
        let mut store = ObjectStore::new();
        store.store_blob(b"blob1");
        store.store_blob(b"blob2");
        let h = store.store_blob(b"blob3");
        let entries = vec![TreeEntry { name: "f.txt".to_string(), hash: h }];
        store.store_tree(&entries);
        assert_eq!(store.num_objects(), 4); // 3 blobs + 1 tree
    },
}
