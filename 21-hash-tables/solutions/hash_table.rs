/// # Hash Table Kata -- Solution
///
/// A hash table built from scratch using chaining for collision resolution.

use kata_harness::run_tests;

struct HashTable {
    buckets: Vec<Vec<(String, String)>>,
    size: usize,
}

impl HashTable {
    fn new(capacity: usize) -> HashTable {
        let mut buckets = Vec::with_capacity(capacity);
        for _ in 0..capacity {
            buckets.push(Vec::new());
        }
        HashTable { buckets, size: 0 }
    }

    fn hash(&self, key: &str) -> usize {
        key.as_bytes().iter().map(|&b| b as usize).sum::<usize>() % self.buckets.len()
    }

    fn insert(&mut self, key: String, value: String) {
        let idx = self.hash(&key);
        // Check if the key already exists in the chain
        for pair in self.buckets[idx].iter_mut() {
            if pair.0 == key {
                pair.1 = value;
                return;
            }
        }
        // Key not found -- insert new pair
        self.buckets[idx].push((key, value));
        self.size += 1;
    }

    fn get(&self, key: &str) -> Option<&str> {
        let idx = self.hash(key);
        for pair in &self.buckets[idx] {
            if pair.0 == key {
                return Some(&pair.1);
            }
        }
        None
    }

    fn remove(&mut self, key: &str) -> bool {
        let idx = self.hash(key);
        let bucket = &mut self.buckets[idx];
        if let Some(pos) = bucket.iter().position(|pair| pair.0 == key) {
            bucket.swap_remove(pos);
            self.size -= 1;
            true
        } else {
            false
        }
    }

    fn len(&self) -> usize {
        self.size
    }

    fn contains_key(&self, key: &str) -> bool {
        self.get(key).is_some()
    }
}

// --- Tests ---

run_tests! {
    "Hash Table",

    "new creates empty table" => {
        let ht = HashTable::new(8);
        assert_eq!(ht.len(), 0);
    },

    "hash produces consistent index" => {
        let ht = HashTable::new(8);
        let idx1 = ht.hash("hello");
        let idx2 = ht.hash("hello");
        assert_eq!(idx1, idx2);
        assert!(idx1 < 8);
    },

    "hash produces index within bounds" => {
        let ht = HashTable::new(4);
        for key in &["a", "bb", "ccc", "dddd", "eeeee"] {
            assert!(ht.hash(key) < 4, "hash for '{}' out of bounds", key);
        }
    },

    "insert and get single pair" => {
        let mut ht = HashTable::new(8);
        ht.insert("name".to_string(), "Alice".to_string());
        assert_eq!(ht.get("name"), Some("Alice"));
    },

    "insert updates existing key" => {
        let mut ht = HashTable::new(8);
        ht.insert("name".to_string(), "Alice".to_string());
        ht.insert("name".to_string(), "Bob".to_string());
        assert_eq!(ht.get("name"), Some("Bob"));
        assert_eq!(ht.len(), 1);
    },

    "get returns None for missing key" => {
        let ht = HashTable::new(8);
        assert_eq!(ht.get("missing"), None);
    },

    "insert multiple pairs" => {
        let mut ht = HashTable::new(8);
        ht.insert("a".to_string(), "1".to_string());
        ht.insert("b".to_string(), "2".to_string());
        ht.insert("c".to_string(), "3".to_string());
        assert_eq!(ht.len(), 3);
        assert_eq!(ht.get("a"), Some("1"));
        assert_eq!(ht.get("b"), Some("2"));
        assert_eq!(ht.get("c"), Some("3"));
    },

    "contains_key finds existing keys" => {
        let mut ht = HashTable::new(8);
        ht.insert("key".to_string(), "val".to_string());
        assert!(ht.contains_key("key"));
        assert!(!ht.contains_key("other"));
    },

    "remove existing key returns true" => {
        let mut ht = HashTable::new(8);
        ht.insert("key".to_string(), "val".to_string());
        assert!(ht.remove("key"));
        assert_eq!(ht.len(), 0);
        assert_eq!(ht.get("key"), None);
    },

    "remove missing key returns false" => {
        let mut ht = HashTable::new(8);
        assert!(!ht.remove("nope"));
    },

    "handles collisions (small capacity)" => {
        let mut ht = HashTable::new(2);
        ht.insert("a".to_string(), "1".to_string());
        ht.insert("b".to_string(), "2".to_string());
        ht.insert("c".to_string(), "3".to_string());
        ht.insert("d".to_string(), "4".to_string());
        assert_eq!(ht.len(), 4);
        assert_eq!(ht.get("a"), Some("1"));
        assert_eq!(ht.get("b"), Some("2"));
        assert_eq!(ht.get("c"), Some("3"));
        assert_eq!(ht.get("d"), Some("4"));
    },

    "remove then re-insert" => {
        let mut ht = HashTable::new(8);
        ht.insert("key".to_string(), "v1".to_string());
        ht.remove("key");
        ht.insert("key".to_string(), "v2".to_string());
        assert_eq!(ht.get("key"), Some("v2"));
        assert_eq!(ht.len(), 1);
    },
}
