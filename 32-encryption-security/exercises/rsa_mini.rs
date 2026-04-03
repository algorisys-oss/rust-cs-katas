/// # RSA Mini Kata
///
/// Implement simplified RSA encryption with small numbers. This builds the
/// mathematical foundations: GCD, modular exponentiation, modular inverse.
///
/// ## Functions to implement:
/// - `gcd(a: u64, b: u64) -> u64` -- greatest common divisor (Euclidean algorithm)
/// - `mod_pow(base: u64, exp: u64, modulus: u64) -> u64` -- modular exponentiation
/// - `mod_inverse(a: u64, m: u64) -> Option<u64>` -- modular multiplicative inverse
/// - `rsa_encrypt(message: u64, e: u64, n: u64) -> u64`
/// - `rsa_decrypt(cipher: u64, d: u64, n: u64) -> u64`
///
/// ## Hints:
/// - GCD: use Euclidean algorithm: gcd(a, b) = gcd(b, a % b), base case b == 0
/// - mod_pow: use repeated squaring to avoid overflow
/// - mod_inverse: use extended Euclidean algorithm
/// - RSA encrypt = message^e mod n, decrypt = cipher^d mod n
///
/// ## Test values: p=61, q=53, n=3233, e=17, d=2753
///
/// ## Tests: 8

use kata_harness::run_tests;

/// Greatest common divisor using the Euclidean algorithm.
fn gcd(_a: u64, _b: u64) -> u64 {
    // TODO: if b == 0, return a; otherwise gcd(b, a % b)
    todo!()
}

/// Modular exponentiation: compute base^exp mod modulus efficiently.
/// Uses repeated squaring to avoid integer overflow.
fn mod_pow(_base: u64, _exp: u64, _modulus: u64) -> u64 {
    // TODO: use repeated squaring:
    // result = 1
    // base = base % modulus
    // while exp > 0:
    //   if exp is odd: result = result * base % modulus
    //   exp >>= 1
    //   base = base * base % modulus
    todo!()
}

/// Modular multiplicative inverse: find x such that (a * x) % m == 1.
/// Returns None if no inverse exists (when gcd(a, m) != 1).
fn mod_inverse(_a: u64, _m: u64) -> Option<u64> {
    // TODO: use extended Euclidean algorithm
    // Track coefficients to find x where a*x + m*y = gcd(a, m)
    // If gcd != 1, return None
    todo!()
}

/// RSA encryption: ciphertext = message^e mod n.
fn rsa_encrypt(_message: u64, _e: u64, _n: u64) -> u64 {
    // TODO: use mod_pow
    todo!()
}

/// RSA decryption: message = ciphertext^d mod n.
fn rsa_decrypt(_cipher: u64, _d: u64, _n: u64) -> u64 {
    // TODO: use mod_pow
    todo!()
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
        assert_eq!(mod_pow(3, 5, 13), 9); // 243 % 13 = 9
    },

    "mod_pow rsa values" => {
        // 65^17 mod 3233 = 2790
        assert_eq!(mod_pow(65, 17, 3233), 2790);
    },

    "mod_inverse basic" => {
        // 17 * 2753 mod 3120 = 1
        assert_eq!(mod_inverse(17, 3120), Some(2753));
    },

    "mod_inverse no inverse" => {
        assert_eq!(mod_inverse(6, 9), None); // gcd(6,9) = 3 != 1
    },

    "rsa_encrypt and decrypt" => {
        let n: u64 = 3233;  // 61 * 53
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
