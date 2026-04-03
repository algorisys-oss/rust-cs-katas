/// # Ciphers Kata
///
/// Implement classic ciphers from first principles: Caesar cipher (shift letters
/// through the alphabet), XOR cipher (bitwise encryption with a repeating key),
/// and ROT13 (a special case of Caesar).
///
/// ## Functions to implement:
/// - `caesar_encrypt(text: &str, shift: u8) -> String`
/// - `caesar_decrypt(text: &str, shift: u8) -> String`
/// - `xor_encrypt(data: &[u8], key: &[u8]) -> Vec<u8>`
/// - `xor_decrypt(data: &[u8], key: &[u8]) -> Vec<u8>` -- same as encrypt
/// - `rot13(text: &str) -> String` -- Caesar with shift 13
///
/// ## Hints:
/// - Caesar: only shift ASCII letters (a-z, A-Z), leave other chars unchanged
/// - Use modular arithmetic: (ch - b'a' + shift) % 26 + b'a'
/// - XOR: cycle through the key bytes using index % key.len()
/// - ROT13 is self-inverse: rot13(rot13(x)) == x
///
/// ## Tests: 10

use kata_harness::run_tests;

/// Encrypt text using Caesar cipher: shift each letter forward by `shift` positions.
/// Only shifts ASCII letters (a-z, A-Z). Other characters are unchanged.
fn caesar_encrypt(_text: &str, _shift: u8) -> String {
    // TODO: iterate over chars, shift letters by `shift` positions
    // Use modular arithmetic to wrap around the alphabet
    todo!()
}

/// Decrypt text using Caesar cipher: shift each letter backward by `shift` positions.
fn caesar_decrypt(_text: &str, _shift: u8) -> String {
    // TODO: shifting backward is the same as shifting forward by (26 - shift)
    todo!()
}

/// XOR each byte of `data` with the corresponding byte of `key` (repeating).
fn xor_encrypt(_data: &[u8], _key: &[u8]) -> Vec<u8> {
    // TODO: for each byte in data, XOR with key[i % key.len()]
    todo!()
}

/// XOR decryption is identical to encryption (XOR is self-inverse).
fn xor_decrypt(_data: &[u8], _key: &[u8]) -> Vec<u8> {
    // TODO: same operation as xor_encrypt
    todo!()
}

/// ROT13: Caesar cipher with shift = 13. Applying twice returns the original.
fn rot13(_text: &str) -> String {
    // TODO: use caesar_encrypt with shift 13
    todo!()
}

// --- Tests ---

run_tests! {
    "Ciphers",

    "caesar_encrypt basic" => {
        assert_eq!(caesar_encrypt("HELLO", 3), "KHOOR");
    },

    "caesar_encrypt with wrap" => {
        assert_eq!(caesar_encrypt("XYZ", 3), "ABC");
    },

    "caesar_encrypt preserves non-letters" => {
        assert_eq!(caesar_encrypt("Hello, World!", 5), "Mjqqt, Btwqi!");
    },

    "caesar_decrypt reverses encrypt" => {
        assert_eq!(caesar_decrypt("KHOOR", 3), "HELLO");
    },

    "caesar_encrypt_decrypt roundtrip" => {
        let original = "The quick brown fox jumps over 13 lazy dogs!";
        let encrypted = caesar_encrypt(original, 7);
        let decrypted = caesar_decrypt(&encrypted, 7);
        assert_eq!(decrypted, original);
    },

    "xor_encrypt basic" => {
        let data = b"HELLO";
        let key = b"KEY";
        let encrypted = xor_encrypt(data, key);
        assert_ne!(&encrypted, data);
    },

    "xor_decrypt reverses encrypt" => {
        let data = b"HELLO WORLD";
        let key = b"SECRET";
        let encrypted = xor_encrypt(data, key);
        let decrypted = xor_decrypt(&encrypted, key);
        assert_eq!(decrypted, data);
    },

    "xor_encrypt single byte key" => {
        let data = b"AAAA";
        let key = b"\xff";
        let encrypted = xor_encrypt(data, key);
        assert_eq!(encrypted, vec![0xBE, 0xBE, 0xBE, 0xBE]);
    },

    "rot13 basic" => {
        assert_eq!(rot13("HELLO"), "URYYB");
        assert_eq!(rot13("hello"), "uryyb");
    },

    "rot13 is self-inverse" => {
        let original = "The Quick Brown Fox!";
        assert_eq!(rot13(&rot13(original)), original);
    },
}
