/// # LRU Cache Kata -- Solution
///
/// Simplified LRU cache using Vec for ordering.

use kata_harness::run_tests;

struct LruCache {
    capacity: usize,
    entries: Vec<(String, String)>,
}

impl LruCache {
    fn new(capacity: usize) -> LruCache {
        LruCache {
            capacity,
            entries: Vec::new(),
        }
    }

    fn get(&mut self, key: &str) -> Option<String> {
        if let Some(pos) = self.entries.iter().position(|e| e.0 == key) {
            let entry = self.entries.remove(pos);
            let value = entry.1.clone();
            self.entries.push(entry);
            Some(value)
        } else {
            None
        }
    }

    fn put(&mut self, key: String, value: String) {
        // Remove existing entry if present
        if let Some(pos) = self.entries.iter().position(|e| e.0 == key) {
            self.entries.remove(pos);
        }
        // Evict LRU if at capacity
        if self.entries.len() >= self.capacity {
            self.entries.remove(0);
        }
        // Add new entry as most recent
        self.entries.push((key, value));
    }

    fn len(&self) -> usize {
        self.entries.len()
    }
}

run_tests! {
    "LRU Cache",

    "new cache is empty" => {
        let cache = LruCache::new(3);
        assert_eq!(cache.len(), 0);
    },

    "put and get a single entry" => {
        let mut cache = LruCache::new(3);
        cache.put("key1".to_string(), "value1".to_string());
        assert_eq!(cache.get("key1"), Some("value1".to_string()));
    },

    "get returns None for missing key" => {
        let mut cache = LruCache::new(3);
        assert_eq!(cache.get("missing"), None);
    },

    "put multiple entries" => {
        let mut cache = LruCache::new(3);
        cache.put("a".to_string(), "1".to_string());
        cache.put("b".to_string(), "2".to_string());
        cache.put("c".to_string(), "3".to_string());
        assert_eq!(cache.len(), 3);
        assert_eq!(cache.get("a"), Some("1".to_string()));
        assert_eq!(cache.get("b"), Some("2".to_string()));
        assert_eq!(cache.get("c"), Some("3".to_string()));
    },

    "evicts LRU when at capacity" => {
        let mut cache = LruCache::new(2);
        cache.put("a".to_string(), "1".to_string());
        cache.put("b".to_string(), "2".to_string());
        cache.put("c".to_string(), "3".to_string());
        assert_eq!(cache.len(), 2);
        assert_eq!(cache.get("a"), None);
        assert_eq!(cache.get("b"), Some("2".to_string()));
        assert_eq!(cache.get("c"), Some("3".to_string()));
    },

    "get makes entry most recent (not evicted)" => {
        let mut cache = LruCache::new(2);
        cache.put("a".to_string(), "1".to_string());
        cache.put("b".to_string(), "2".to_string());
        cache.get("a");
        cache.put("c".to_string(), "3".to_string());
        assert_eq!(cache.get("b"), None);
        assert_eq!(cache.get("a"), Some("1".to_string()));
        assert_eq!(cache.get("c"), Some("3".to_string()));
    },

    "put updates existing key" => {
        let mut cache = LruCache::new(3);
        cache.put("a".to_string(), "old".to_string());
        cache.put("a".to_string(), "new".to_string());
        assert_eq!(cache.get("a"), Some("new".to_string()));
        assert_eq!(cache.len(), 1);
    },

    "capacity of 1" => {
        let mut cache = LruCache::new(1);
        cache.put("a".to_string(), "1".to_string());
        assert_eq!(cache.get("a"), Some("1".to_string()));
        cache.put("b".to_string(), "2".to_string());
        assert_eq!(cache.get("a"), None);
        assert_eq!(cache.get("b"), Some("2".to_string()));
    },

    "many evictions" => {
        let mut cache = LruCache::new(3);
        for i in 0..10 {
            cache.put(format!("k{}", i), format!("v{}", i));
        }
        assert_eq!(cache.len(), 3);
        assert_eq!(cache.get("k7"), Some("v7".to_string()));
        assert_eq!(cache.get("k8"), Some("v8".to_string()));
        assert_eq!(cache.get("k9"), Some("v9".to_string()));
        assert_eq!(cache.get("k0"), None);
    },

    "put existing key does not increase size" => {
        let mut cache = LruCache::new(3);
        cache.put("a".to_string(), "1".to_string());
        cache.put("b".to_string(), "2".to_string());
        cache.put("a".to_string(), "updated".to_string());
        assert_eq!(cache.len(), 2);
        assert_eq!(cache.get("a"), Some("updated".to_string()));
    },
}
