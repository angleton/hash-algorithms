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

## Stage-level BDD coverage

The implementation exposes the existing stages in separate Rust modules, with
acceptance scenarios for each step:

1. **Parameter validation**: accept supported costs and reject invalid `N`,
   zero `r`, or zero `p` before memory-hard work.
   See [parameters](features/parameters/parameters.feature).
2. **Input expansion**: single-iteration PBKDF2-HMAC-SHA256 produces
   `128 * r * p` bytes, split into independent lanes.
   See [HMAC](features/hmac/hmac.feature),
   [PBKDF2](features/pbkdf2/pbkdf2.feature), and
   [expansion](features/expansion/expansion.feature).
3. **Salsa20/8**: apply eight rounds and add the original state.
   See [Salsa20/8](features/salsa20/salsa20.feature).
4. **BlockMix**: XOR and mix blocks, then reorder even blocks before odd ones.
   See [BlockMix](features/block_mix/block_mix.feature).
5. **Integerify**: read a little-endian 64-bit value from the last block.
   See [Integerify](features/integerify/integerify.feature).
6. **ROMix**: fill the state table, then revisit entries at data-dependent
   indices. Each lane is processed sequentially.
   See [ROMix](features/romix/romix.feature).
7. **Finalization**: a second single-iteration PBKDF2 pass uses the mixed lanes
   as its salt and emits the requested derived-key length.
   See [finalization](features/finalization/finalization.feature).

[End-to-end scenarios](features/full_hash/scrypt_hash.feature) verify known keys,
larger blocks, multiple lanes, partial output, and the intermediate values
through an entire derivation. Stage known answers come from RFC 7914 sections
8-12 and RFC 4231 (HMAC). Additional small end-to-end vectors and the long-password
unit vector were independently calculated using Python's `hashlib`.

Numbered unit tests cover boundary output lengths, long passwords, Integerify's
high bits, and invalid stage inputs. The BDD runner discovers every feature
folder and exits unsuccessfully for failed, undefined, or skipped steps.

The public `derive_key` API and CLI behavior are unchanged. Stage helpers are
available for educational use; invalid dimensions or costs panic, while
`validate_parameters` returns an explicit error. PBKDF2 is deliberately limited
to Scrypt's **one iteration**, not a general-purpose password-storage API.
Zero-byte output requests remain supported as before, although RFC 7914 specifies
a positive derived-key length.

This crate is for learning and testing, not for production password storage or
cryptocurrency mining.

From this directory, run the example or the tests:

```text
cargo run
cargo test
```

Run only the ROMix known-answer scenario using the runner's name filter:

```powershell
cargo test --test cucumber -- --name 'RFC 7914 section 10'
```

See [RFC 7914](https://www.rfc-editor.org/rfc/rfc7914) for the full Scrypt
specification and [RFC 4231](https://www.rfc-editor.org/rfc/rfc4231) for the
HMAC-SHA256 test vectors.
