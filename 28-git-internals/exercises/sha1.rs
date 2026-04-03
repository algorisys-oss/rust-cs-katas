/// # Hash Functions Kata
///
/// Implement simple hash functions to understand how git identifies objects.
/// We use FNV-1a (not real SHA-1, which is too complex for a kata) to learn
/// the principles: determinism, uniform distribution, avalanche effect.
///
/// ## Functions to implement:
/// - `simple_hash(data: &[u8]) -> u64` -- FNV-1a hash
/// - `hex_digest(hash: u64) -> String` -- format hash as hex string
/// - `hash_string(s: &str) -> String` -- convenience: hash string -> hex
/// - `hash_bytes_pair(a: &[u8], b: &[u8]) -> u64` -- hash two byte slices together
///
/// ## Hints:
/// - FNV-1a: start with offset basis 14695981039346656037u64,
///   for each byte: hash ^= byte as u64, hash = hash.wrapping_mul(1099511628211)
/// - hex_digest: use format!("{:016x}", hash) for 16-char hex
/// - hash_bytes_pair: hash all bytes of a, then all bytes of b (continuing the state)
///
/// ## Tests: 8

use kata_harness::run_tests;

// FNV-1a constants
const FNV_OFFSET_BASIS: u64 = 14695981039346656037;
const FNV_PRIME: u64 = 1099511628211;

/// Compute the FNV-1a hash of the given byte slice.
/// FNV-1a: start with offset basis, for each byte XOR then multiply by prime.
fn simple_hash(_data: &[u8]) -> u64 {
    // TODO: initialize hash to FNV_OFFSET_BASIS
    // TODO: for each byte: hash ^= byte as u64; hash = hash.wrapping_mul(FNV_PRIME)
    todo!()
}

/// Format a u64 hash as a 16-character lowercase hex string.
fn hex_digest(_hash: u64) -> String {
    // TODO: use format! with {:016x}
    todo!()
}

/// Convenience function: hash a string and return its hex digest.
fn hash_string(_s: &str) -> String {
    // TODO: call simple_hash on s.as_bytes(), then hex_digest on the result
    todo!()
}

/// Hash two byte slices together by continuing the FNV-1a state.
/// First processes all bytes of `a`, then all bytes of `b`.
fn hash_bytes_pair(_a: &[u8], _b: &[u8]) -> u64 {
    // TODO: start with FNV_OFFSET_BASIS, process a then b
    todo!()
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
        assert_eq!(h, FNV_OFFSET_BASIS); // no bytes processed = offset basis
    },

    "simple_hash single byte" => {
        // FNV_OFFSET_BASIS ^ b'a' then * FNV_PRIME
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
