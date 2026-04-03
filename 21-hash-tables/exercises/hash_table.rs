/// # Hash Table Kata
///
/// Build a hash table from scratch using chaining (Vec of Vec) for collision
/// resolution. This teaches the core mechanics: hashing, bucket selection,
/// collision handling, and how amortized O(1) works in practice.
///
/// ## Struct:
/// ```
/// struct HashTable {
///     buckets: Vec<Vec<(String, String)>>,
///     size: usize,
/// }
/// ```
///
/// ## Functions to implement:
/// - `HashTable::new(capacity: usize) -> HashTable`
/// - `HashTable::hash(&self, key: &str) -> usize` -- sum of bytes % capacity
/// - `HashTable::insert(&mut self, key: String, value: String)` -- upsert
/// - `HashTable::get(&self, key: &str) -> Option<&str>`
/// - `HashTable::remove(&mut self, key: &str) -> bool`
/// - `HashTable::len(&self) -> usize`
/// - `HashTable::contains_key(&self, key: &str) -> bool`
///
/// ## Hints:
/// - hash: key.as_bytes().iter().map(|&b| b as usize).sum::<usize>() % capacity
/// - insert should update the value if the key already exists
/// - remove returns true if the key was found and removed
/// - len returns the number of key-value pairs (not the capacity)
///
/// ## Tests: 12

use kata_harness::run_tests;

// --- Hash Table struct ---

struct HashTable {
    buckets: Vec<Vec<(String, String)>>,
    size: usize,
}

impl HashTable {
    /// Create a new hash table with the given number of buckets.
    fn new(_capacity: usize) -> HashTable {
        // TODO: create a Vec of empty Vecs with the given capacity
        todo!()
    }

    /// Compute the bucket index for a key.
    /// Simple hash: sum of all bytes modulo the number of buckets.
    fn hash(&self, _key: &str) -> usize {
        // TODO: sum the bytes of the key, mod by number of buckets
        todo!()
    }

    /// Insert a key-value pair. If the key already exists, update the value.
    fn insert(&mut self, _key: String, _value: String) {
        // TODO: hash the key, find the bucket, update if exists, else push
        // Don't forget to increment size only on new inserts
        todo!()
    }

    /// Look up a value by key. Returns None if the key is not found.
    fn get(&self, _key: &str) -> Option<&str> {
        // TODO: hash the key, search the bucket chain
        todo!()
    }

    /// Remove a key-value pair. Returns true if the key was found and removed.
    fn remove(&mut self, _key: &str) -> bool {
        // TODO: hash the key, find and remove from the bucket
        // Don't forget to decrement size
        todo!()
    }

    /// Return the number of key-value pairs in the table.
    fn len(&self) -> usize {
        // TODO: return self.size
        todo!()
    }

    /// Check whether the table contains the given key.
    fn contains_key(&self, _key: &str) -> bool {
        // TODO: use get() to check
        todo!()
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
        let mut ht = HashTable::new(2); // only 2 buckets -- forces collisions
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
