/// # Ciphers Kata -- Solution
///
/// Caesar cipher, XOR cipher, and ROT13 implemented from first principles.

use kata_harness::run_tests;

fn caesar_encrypt(text: &str, shift: u8) -> String {
    text.chars()
        .map(|ch| {
            if ch.is_ascii_lowercase() {
                (b'a' + (ch as u8 - b'a' + shift) % 26) as char
            } else if ch.is_ascii_uppercase() {
                (b'A' + (ch as u8 - b'A' + shift) % 26) as char
            } else {
                ch
            }
        })
        .collect()
}

fn caesar_decrypt(text: &str, shift: u8) -> String {
    caesar_encrypt(text, 26 - (shift % 26))
}

fn xor_encrypt(data: &[u8], key: &[u8]) -> Vec<u8> {
    data.iter()
        .enumerate()
        .map(|(i, &byte)| byte ^ key[i % key.len()])
        .collect()
}

fn xor_decrypt(data: &[u8], key: &[u8]) -> Vec<u8> {
    xor_encrypt(data, key)
}

fn rot13(text: &str) -> String {
    caesar_encrypt(text, 13)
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
