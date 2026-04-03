# Module 32: Encryption and Security

## Why Encryption Matters

Every time you visit a website, send a message, or make a payment, encryption
protects your data from being read by anyone other than the intended recipient.
Encryption transforms readable data (plaintext) into unreadable data (ciphertext)
using a key. Only someone with the correct key can reverse the process.

We'll build encryption from first principles, starting with ancient techniques
and working up to the math behind modern public-key cryptography.

## Caesar Cipher: The Oldest Trick

Julius Caesar encrypted military messages by shifting each letter forward in the
alphabet. With a shift of 3, A becomes D, B becomes E, and so on.

```
Plaintext:  HELLO WORLD
Shift = 3:  KHOOR ZRUOG

Alphabet:   A B C D E F G H I J K L M N O P Q R S T U V W X Y Z
Shifted:    D E F G H I J K L M N O P Q R S T U V W X Y Z A B C
                                                          ^ wraps around
```

- Encryption: `encrypted = (letter + shift) % 26`
- Decryption: `decrypted = (letter - shift + 26) % 26`
- Only 25 possible keys -- trivially breakable by trying all shifts

### ROT13: A Special Case

ROT13 is Caesar cipher with shift = 13. Because the English alphabet has 26
letters, applying ROT13 twice returns the original text:

```
ROT13(ROT13("HELLO")) = ROT13("URYYB") = "HELLO"
```

This makes ROT13 its own inverse -- the same function encrypts and decrypts.

## XOR Cipher: The Building Block of Modern Encryption

XOR (exclusive or) is a bitwise operation that returns 1 when the inputs differ:

```
XOR Truth Table:
  A | B | A XOR B
  --+---+--------
  0 | 0 |   0
  0 | 1 |   1
  1 | 0 |   1
  1 | 1 |   0
```

Key property: **XOR is self-inverse**. If you XOR data with a key, XORing the
result with the same key gives back the original data:

```
data:      01001000  (H = 72)
key:       11010011  (key byte)
XOR:       10011011  (encrypted)

encrypted: 10011011
key:       11010011  (same key)
XOR:       01001000  (H = 72, back to original!)
```

With a repeating key, XOR each byte of the data with the corresponding byte of
the key (cycling through the key):

```
data:   H   E   L   L   O
key:    K   E   Y   K   E   (key "KEY" repeats)
XOR:    03  00  35  27  0A  (encrypted bytes)
```

XOR encryption is the foundation of stream ciphers. Real ciphers like AES use
XOR combined with substitution and permutation for security.

## RSA: Public-Key Cryptography

The revolutionary idea: what if encryption and decryption used *different* keys?

- **Public key**: anyone can use it to encrypt messages to you
- **Private key**: only you can use it to decrypt those messages

This is like a mailbox -- anyone can drop a letter in (public key), but only you
have the key to open it (private key).

### RSA Key Generation Flow

```
1. Choose two prime numbers:        p = 61, q = 53

2. Compute n = p * q:               n = 3233
   (this is the modulus for both keys)

3. Compute totient:                  phi = (p-1)(q-1) = 60 * 52 = 3120

4. Choose public exponent e:        e = 17
   (must be coprime with phi)        gcd(17, 3120) = 1  checkmark

5. Compute private exponent d:      d = 2753
   (d * e = 1 mod phi)              2753 * 17 = 46801 = 15 * 3120 + 1

Public key:  (e=17, n=3233)
Private key: (d=2753, n=3233)
```

### Encryption and Decryption

```
Encrypt: ciphertext = message^e mod n
Decrypt: message = ciphertext^d mod n

Example with message = 65:
  Encrypt: 65^17 mod 3233 = 2790
  Decrypt: 2790^2753 mod 3233 = 65
```

### The Math That Makes It Work

- **Modular exponentiation**: computing `base^exp mod n` efficiently using
  repeated squaring (otherwise the numbers would be astronomically large)
- **Modular inverse**: finding `d` such that `d * e = 1 mod phi` using the
  extended Euclidean algorithm
- **Security**: breaking RSA requires factoring `n` back into `p * q`, which is
  computationally infeasible for large primes (2048+ bits)

### Diffie-Hellman Key Exchange (Concept)

Before RSA, Diffie and Hellman solved a related problem: how can two people
agree on a shared secret over a public channel?

```
Alice and Bob agree on public values: p (prime), g (generator)

Alice picks secret a, sends A = g^a mod p
Bob picks secret b, sends B = g^b mod p

Alice computes: B^a mod p = g^(b*a) mod p = shared secret
Bob computes:   A^b mod p = g^(a*b) mod p = shared secret

Eavesdropper sees g, p, A, B but cannot compute the shared secret
without knowing a or b (the discrete logarithm problem).
```

## Exercises

| Exercise | Binary | What you'll build |
|----------|--------|-------------------|
| `ciphers.rs` | `ex-ciphers` | Caesar cipher, XOR cipher, ROT13 |
| `rsa_mini.rs` | `ex-rsa-mini` | Simplified RSA with small primes |

Run an exercise:
```bash
cargo run --bin ex-ciphers -p kata-32-encryption-security
```

Run the solution:
```bash
cargo run --bin sol-ciphers -p kata-32-encryption-security
```
