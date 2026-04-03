/// # Hash Functions Kata -- Solution
///
/// FNV-1a hash functions for understanding content-addressable storage.

use kata_harness::run_tests;

const FNV_OFFSET_BASIS: u64 = 14695981039346656037;
const FNV_PRIME: u64 = 1099511628211;

fn simple_hash(data: &[u8]) -> u64 {
    let mut hash = FNV_OFFSET_BASIS;
    for &byte in data {
        hash ^= byte as u64;
        hash = hash.wrapping_mul(FNV_PRIME);
    }
    hash
}

fn hex_digest(hash: u64) -> String {
    format!("{:016x}", hash)
}

fn hash_string(s: &str) -> String {
    hex_digest(simple_hash(s.as_bytes()))
}

fn hash_bytes_pair(a: &[u8], b: &[u8]) -> u64 {
    let mut hash = FNV_OFFSET_BASIS;
    for &byte in a.iter().chain(b.iter()) {
        hash ^= byte as u64;
        hash = hash.wrapping_mul(FNV_PRIME);
    }
    hash
}

// --- Tests ---

run_tests! {
    "Hash Functions (FNV-1a)",

    "simple_hash deterministic" => {
        let h1 = simple_hash(b"hello");
        let h2 = simple_hash(b"hello");
        assert_eq!(h1, h2);
    },

    "simple_hash different inputs differ" => {
        let h1 = simple_hash(b"hello");
        let h2 = simple_hash(b"world");
        assert_ne!(h1, h2);
    },

    "simple_hash empty input" => {
        let h = simple_hash(b"");
        assert_eq!(h, FNV_OFFSET_BASIS);
    },

    "simple_hash single byte" => {
        let h = simple_hash(b"a");
        let expected = (FNV_OFFSET_BASIS ^ (b'a' as u64)).wrapping_mul(FNV_PRIME);
        assert_eq!(h, expected);
    },

    "hex_digest formats correctly" => {
        let hex = hex_digest(0x00000000deadbeef);
        assert_eq!(hex, "00000000deadbeef");
    },

    "hex_digest zero" => {
        assert_eq!(hex_digest(0), "0000000000000000");
    },

    "hash_string convenience" => {
        let hex = hash_string("hello");
        let expected = hex_digest(simple_hash(b"hello"));
        assert_eq!(hex, expected);
    },

    "hash_bytes_pair combines both" => {
        let pair = hash_bytes_pair(b"hello", b"world");
        let separate = simple_hash(b"helloworld");
        assert_eq!(pair, separate);
    },
}
