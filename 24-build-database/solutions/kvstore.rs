/// # Key-Value Store Kata -- Solution
///
/// In-memory key-value store backed by BTreeMap.

use kata_harness::run_tests;
use std::collections::BTreeMap;

struct KvStore {
    data: BTreeMap<String, String>,
}

impl KvStore {
    fn new() -> KvStore {
        KvStore {
            data: BTreeMap::new(),
        }
    }

    fn set(&mut self, key: &str, value: &str) {
        self.data.insert(key.to_string(), value.to_string());
    }

    fn get(&self, key: &str) -> Option<&str> {
        self.data.get(key).map(|v| v.as_str())
    }

    fn delete(&mut self, key: &str) -> bool {
        self.data.remove(key).is_some()
    }

    fn contains(&self, key: &str) -> bool {
        self.data.contains_key(key)
    }

    fn len(&self) -> usize {
        self.data.len()
    }

    fn keys(&self) -> Vec<&str> {
        self.data.keys().map(|k| k.as_str()).collect()
    }

    fn range_scan(&self, from: &str, to: &str) -> Vec<(&str, &str)> {
        self.data
            .range(from.to_string()..=to.to_string())
            .map(|(k, v)| (k.as_str(), v.as_str()))
            .collect()
    }
}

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
