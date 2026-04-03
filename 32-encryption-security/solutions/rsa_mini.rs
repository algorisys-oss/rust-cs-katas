/// # RSA Mini Kata -- Solution
///
/// Simplified RSA encryption with small numbers.

use kata_harness::run_tests;

fn gcd(a: u64, b: u64) -> u64 {
    if b == 0 {
        a
    } else {
        gcd(b, a % b)
    }
}

fn mod_pow(mut base: u64, mut exp: u64, modulus: u64) -> u64 {
    if modulus == 1 {
        return 0;
    }
    let mut result: u64 = 1;
    base %= modulus;
    while exp > 0 {
        if exp % 2 == 1 {
            result = (result as u128 * base as u128 % modulus as u128) as u64;
        }
        exp >>= 1;
        base = (base as u128 * base as u128 % modulus as u128) as u64;
    }
    result
}

fn mod_inverse(a: u64, m: u64) -> Option<u64> {
    if gcd(a, m) != 1 {
        return None;
    }
    // Extended Euclidean algorithm
    let mut old_r: i64 = a as i64;
    let mut r: i64 = m as i64;
    let mut old_s: i64 = 1;
    let mut s: i64 = 0;

    while r != 0 {
        let quotient = old_r / r;
        let temp_r = r;
        r = old_r - quotient * r;
        old_r = temp_r;
        let temp_s = s;
        s = old_s - quotient * s;
        old_s = temp_s;
    }

    // Make sure result is positive
    let result = ((old_s % m as i64) + m as i64) % m as i64;
    Some(result as u64)
}

fn rsa_encrypt(message: u64, e: u64, n: u64) -> u64 {
    mod_pow(message, e, n)
}

fn rsa_decrypt(cipher: u64, d: u64, n: u64) -> u64 {
    mod_pow(cipher, d, n)
}

// --- Tests ---

run_tests! {
    "RSA Mini",

    "gcd basic" => {
        assert_eq!(gcd(12, 8), 4);
        assert_eq!(gcd(17, 13), 1);
    },

    "gcd with zero" => {
        assert_eq!(gcd(5, 0), 5);
        assert_eq!(gcd(0, 7), 7);
    },

    "mod_pow basic" => {
        assert_eq!(mod_pow(2, 10, 1000), 24); // 1024 % 1000 = 24
        assert_eq!(mod_pow(3, 5, 13), 9);
    },

    "mod_pow rsa values" => {
        assert_eq!(mod_pow(65, 17, 3233), 2790);
    },

    "mod_inverse basic" => {
        assert_eq!(mod_inverse(17, 3120), Some(2753));
    },

    "mod_inverse no inverse" => {
        assert_eq!(mod_inverse(6, 9), None);
    },

    "rsa_encrypt and decrypt" => {
        let n: u64 = 3233;
        let e: u64 = 17;
        let d: u64 = 2753;
        let message: u64 = 65;
        let cipher = rsa_encrypt(message, e, n);
        assert_eq!(cipher, 2790);
        let decrypted = rsa_decrypt(cipher, d, n);
        assert_eq!(decrypted, message);
    },

    "rsa roundtrip multiple messages" => {
        let n: u64 = 3233;
        let e: u64 = 17;
        let d: u64 = 2753;
        for msg in [42, 100, 200, 1000, 3000] {
            let cipher = rsa_encrypt(msg, e, n);
            let decrypted = rsa_decrypt(cipher, d, n);
            assert_eq!(decrypted, msg, "roundtrip failed for message {}", msg);
        }
    },
}
