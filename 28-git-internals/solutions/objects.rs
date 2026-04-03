/// # Git Object Store Kata -- Solution
///
/// Content-addressable object store modeled after git.

use kata_harness::run_tests;
use std::collections::HashMap;

const FNV_OFFSET_BASIS: u64 = 14695981039346656037;
const FNV_PRIME: u64 = 1099511628211;

fn fnv_hash(data: &[u8]) -> String {
    let mut hash = FNV_OFFSET_BASIS;
    for &byte in data {
        hash ^= byte as u64;
        hash = hash.wrapping_mul(FNV_PRIME);
    }
    format!("{:016x}", hash)
}

#[derive(Debug, Clone, PartialEq)]
struct TreeEntry {
    name: String,
    hash: String,
}

struct ObjectStore {
    objects: HashMap<String, Vec<u8>>,
}

impl ObjectStore {
    fn new() -> Self {
        ObjectStore {
            objects: HashMap::new(),
        }
    }

    fn store_blob(&mut self, content: &[u8]) -> String {
        let hash = fnv_hash(content);
        self.objects.insert(hash.clone(), content.to_vec());
        hash
    }

    fn get_blob(&self, hash: &str) -> Option<Vec<u8>> {
        self.objects.get(hash).cloned()
    }

    fn store_tree(&mut self, entries: &[TreeEntry]) -> String {
        let mut data = String::new();
        for entry in entries {
            data.push_str(&entry.name);
            data.push(':');
            data.push_str(&entry.hash);
            data.push('\n');
        }
        let bytes = data.into_bytes();
        let hash = fnv_hash(&bytes);
        self.objects.insert(hash.clone(), bytes);
        hash
    }

    fn get_tree(&self, hash: &str) -> Option<Vec<TreeEntry>> {
        let bytes = self.objects.get(hash)?;
        let text = String::from_utf8_lossy(bytes);
        let mut entries = Vec::new();
        for line in text.lines() {
            if line.is_empty() {
                continue;
            }
            let mut parts = line.splitn(2, ':');
            let name = parts.next()?.to_string();
            let hash = parts.next()?.to_string();
            entries.push(TreeEntry { name, hash });
        }
        Some(entries)
    }

    fn num_objects(&self) -> usize {
        self.objects.len()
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
        assert_eq!(store.num_objects(), 1);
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
        assert_eq!(store.num_objects(), 4);
    },
}
