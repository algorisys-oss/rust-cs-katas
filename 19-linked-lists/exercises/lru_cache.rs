/// # LRU Cache Kata
///
/// Build a simplified Least Recently Used (LRU) cache. An LRU cache has a
/// fixed capacity; when full, it evicts the least recently used entry to make
/// room for new ones.
///
/// We use a Vec instead of a linked list for simplicity -- this is actually
/// what you would do in real Rust code for small caches.
///
/// ## Types and functions to implement:
/// - `struct LruCache { capacity: usize, entries: Vec<(String, String)> }`
/// - `LruCache::new(capacity: usize) -> LruCache`
/// - `LruCache::get(&mut self, key: &str) -> Option<String>` -- returns value, moves to most recent
/// - `LruCache::put(&mut self, key: String, value: String)` -- inserts/updates, evicts if full
/// - `LruCache::len(&self) -> usize`
///
/// ## Hints:
/// - Entries are ordered: index 0 = least recently used, last = most recently used
/// - get: find the key, remove it from its position, push it to the end, return the value
/// - put: if key exists, remove old entry. If at capacity, remove index 0. Push new entry to end.
/// - Use .iter().position(|e| e.0 == key) to find entries
///
/// ## Tests: 10

use kata_harness::run_tests;

struct LruCache {
    capacity: usize,
    entries: Vec<(String, String)>,
}

impl LruCache {
    /// Create a new LRU cache with the given capacity.
    fn new(_capacity: usize) -> LruCache {
        // TODO: initialize with empty entries vec
        todo!()
    }

    /// Get a value by key. Returns None if not found.
    /// If found, moves the entry to the most-recently-used position.
    fn get(&mut self, _key: &str) -> Option<String> {
        // TODO: find the entry, remove it, push it to the end, return the value
        todo!()
    }

    /// Insert or update a key-value pair.
    /// If the key already exists, update its value and move to most recent.
    /// If at capacity, evict the least recently used entry (index 0).
    fn put(&mut self, _key: String, _value: String) {
        // TODO: remove existing entry if present
        // TODO: if at capacity, remove the LRU entry (index 0)
        // TODO: push new entry to the end
        todo!()
    }

    /// Return the number of entries in the cache.
    fn len(&self) -> usize {
        // TODO: return entries length
        todo!()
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
        // Cache is full: [a, b]
        cache.put("c".to_string(), "3".to_string());
        // "a" was LRU, should be evicted: [b, c]
        assert_eq!(cache.len(), 2);
        assert_eq!(cache.get("a"), None);
        assert_eq!(cache.get("b"), Some("2".to_string()));
        assert_eq!(cache.get("c"), Some("3".to_string()));
    },

    "get makes entry most recent (not evicted)" => {
        let mut cache = LruCache::new(2);
        cache.put("a".to_string(), "1".to_string());
        cache.put("b".to_string(), "2".to_string());
        // Access "a" to make it most recent
        cache.get("a");
        // Now "b" is LRU
        cache.put("c".to_string(), "3".to_string());
        // "b" should be evicted, "a" should remain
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
        // Only the last 3 should remain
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
