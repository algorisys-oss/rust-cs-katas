/// # Key-Value Store Kata
///
/// Build an in-memory key-value store backed by a BTreeMap. Supports
/// get, set, delete, and range scans over sorted keys.
///
/// ## Type:
/// ```
/// struct KvStore { data: BTreeMap<String, String> }
/// ```
///
/// ## Functions to implement:
/// - `KvStore::new() -> KvStore`
/// - `KvStore::set(&mut self, key: &str, value: &str)`
/// - `KvStore::get(&self, key: &str) -> Option<&str>`
/// - `KvStore::delete(&mut self, key: &str) -> bool`
/// - `KvStore::contains(&self, key: &str) -> bool`
/// - `KvStore::len(&self) -> usize`
/// - `KvStore::keys(&self) -> Vec<&str>`
/// - `KvStore::range_scan(&self, from: &str, to: &str) -> Vec<(&str, &str)>`
///
/// ## Hints:
/// - set: insert into the BTreeMap (overwrites existing values)
/// - get: use BTreeMap::get, return Option<&str>
/// - delete: use BTreeMap::remove, return true if key existed
/// - range_scan: use BTreeMap::range with inclusive bounds
///
/// ## Tests: 10

use kata_harness::run_tests;
use std::collections::BTreeMap;

// --- KvStore type ---

struct KvStore {
    data: BTreeMap<String, String>,
}

impl KvStore {
    /// Create a new empty key-value store.
    fn new() -> KvStore {
        // TODO: create a KvStore with an empty BTreeMap
        todo!()
    }

    /// Set a key to a value. Overwrites any existing value for that key.
    fn set(&mut self, _key: &str, _value: &str) {
        // TODO: insert the key-value pair into the BTreeMap
        todo!()
    }

    /// Get the value associated with a key, or None if the key doesn't exist.
    fn get(&self, _key: &str) -> Option<&str> {
        // TODO: look up the key in the BTreeMap
        todo!()
    }

    /// Delete a key from the store. Returns true if the key existed.
    fn delete(&mut self, _key: &str) -> bool {
        // TODO: remove the key and return whether it was present
        todo!()
    }

    /// Check if the store contains a key.
    fn contains(&self, _key: &str) -> bool {
        // TODO: check if the BTreeMap contains the key
        todo!()
    }

    /// Return the number of key-value pairs in the store.
    fn len(&self) -> usize {
        // TODO: return the length of the BTreeMap
        todo!()
    }

    /// Return all keys in sorted order.
    fn keys(&self) -> Vec<&str> {
        // TODO: collect all keys from the BTreeMap as &str
        todo!()
    }

    /// Scan keys in the range [from, to] (inclusive), returning key-value pairs.
    fn range_scan(&self, _from: &str, _to: &str) -> Vec<(&str, &str)> {
        // TODO: use BTreeMap::range with RangeInclusive bounds
        // Return Vec of (&str, &str) pairs
        todo!()
    }
}

// --- Tests ---

run_tests! {
    "Key-Value Store",

    "new store is empty" => {
        let store = KvStore::new();
        assert_eq!(store.len(), 0);
    },

    "set and get a value" => {
        let mut store = KvStore::new();
        store.set("name", "Alice");
        assert_eq!(store.get("name"), Some("Alice"));
    },

    "get returns None for missing key" => {
        let store = KvStore::new();
        assert_eq!(store.get("missing"), None);
    },

    "set overwrites existing value" => {
        let mut store = KvStore::new();
        store.set("name", "Alice");
        store.set("name", "Bob");
        assert_eq!(store.get("name"), Some("Bob"));
        assert_eq!(store.len(), 1);
    },

    "delete existing key returns true" => {
        let mut store = KvStore::new();
        store.set("name", "Alice");
        assert!(store.delete("name"));
        assert_eq!(store.get("name"), None);
        assert_eq!(store.len(), 0);
    },

    "delete missing key returns false" => {
        let mut store = KvStore::new();
        assert!(!store.delete("missing"));
    },

    "contains checks key existence" => {
        let mut store = KvStore::new();
        store.set("name", "Alice");
        assert!(store.contains("name"));
        assert!(!store.contains("age"));
    },

    "len tracks count correctly" => {
        let mut store = KvStore::new();
        store.set("a", "1");
        store.set("b", "2");
        store.set("c", "3");
        assert_eq!(store.len(), 3);
        store.delete("b");
        assert_eq!(store.len(), 2);
    },

    "keys returns sorted keys" => {
        let mut store = KvStore::new();
        store.set("cherry", "3");
        store.set("apple", "1");
        store.set("banana", "2");
        assert_eq!(store.keys(), vec!["apple", "banana", "cherry"]);
    },

    "range_scan returns inclusive range" => {
        let mut store = KvStore::new();
        store.set("apple", "1");
        store.set("banana", "2");
        store.set("cherry", "3");
        store.set("date", "4");
        store.set("elderberry", "5");
        let results = store.range_scan("banana", "date");
        assert_eq!(results, vec![
            ("banana", "2"),
            ("cherry", "3"),
            ("date", "4"),
        ]);
    },
}
