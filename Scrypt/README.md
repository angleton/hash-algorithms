# Scrypt

An educational, BDD-first implementation of the Scrypt password-based key
derivation function. Scrypt was used by Litecoin and several other
proof-of-work cryptocurrencies, including what was formerly the BitConnect Coin
before it was revealed as wholly a scam.

Scrypt takes a password, a salt, cost parameters, and a desired output
length, and produces a derived key. Unlike a fast general-purpose hash,
it is designed to require substantial memory as well as computation for
each guess.

The implementation follows the standard pipeline:

1. PBKDF2-HMAC-SHA256 expands the password and salt into `p` blocks.
2. ROMix processes each block. It repeatedly applies BlockMix, storing
   intermediate states in a table, then revisits table entries at
   data-dependent indices and mixes them into the current state.
3. BlockMix uses Salsa20/8 to mix each part of a block; ROMix's table makes
   retaining or recomputing those intermediate states costly.
4. A final PBKDF2-HMAC-SHA256 pass combines the password and mixed blocks
   to produce the requested number of bytes.

## Parameters and password guessing

- **`N`** controls the number of ROMix iterations and table entries; it
  must be a power of two greater than one.
- **`r`** controls the block size. A ROMix table uses approximately
  `128 * N * r` bytes.
- **`p`** controls the number of independent blocks processed, increasing
  the work. This implementation processes them sequentially.
- **Output length** specifies the number of derived-key bytes.

Increasing the costs makes both legitimate derivation and each password
guess more expensive. A failed guess does not indicate which password to
try next. A salt should be unique per password record and generated with
a secure random number generator; it is stored alongside the parameters
and derived key and is not secret. It prevents identical passwords from
normally producing identical stored keys and limits reuse of precomputed
guessing work across records.

The binary uses `password`, `salt`, `N = 16`, `r = 1`, `p = 1`, and a
32-byte output as a small demonstration. Its ROMix table is only 2 KiB
(`128 * 16 * 1` bytes). These fixed inputs and low cost are **not suitable
for password storage**. Production password storage requires an established
library and parameters chosen for the deployment.

The Cucumber feature contains end-to-end known-answer tests. This crate is for
learning and testing, not for production password storage or cryptocurrency
mining.

From this directory, run the example or the tests:

```text
cargo run
cargo test
```

See [RFC 7914](https://www.rfc-editor.org/rfc/rfc7914) for the full Scrypt
specification.
