# BLAKE3 Educational Implementation

A from-scratch Rust implementation with numbered unit tests and Cucumber BDD
scenarios, following the educational approach of the other algorithm folders.
The official `blake3` crate is used **only as a test oracle**, not as the hashing
backend.

## Background

BLAKE3 was introduced in 2020 by Jack O'Connor, Jean-Philippe Aumasson,
Samuel Neves, and Zooko Wilcox-O'Hearn. It builds on BLAKE2 and the Bao tree
construction. It is a fast general-purpose cryptographic hash, not a
memory-hard password derivation function like Scrypt or a CPU-oriented mining
algorithm like RandomX. Some cryptocurrencies use BLAKE3, but their block
formats and proof-of-work rules are separate from this hash implementation.

## Pipeline

1. **Block parsing** (`src/chunk.rs`): split input into 64-byte blocks and
   read sixteen little-endian words. Partial blocks are zero-filled; their
   actual lengths are retained. There is no SHA-256-style padding suffix.
2. **Compression** (`src/compression.rs`): mix sixteen state words through
   seven rounds of wrapping addition, XOR, and rotation, with a message
   permutation between rounds. Counters, block lengths, and flags separate
   different uses of compression.
3. **Chunk chaining** (`src/chunk.rs`): chain up to sixteen blocks per
   1024-byte chunk using its chunk counter and `CHUNK_START`/`CHUNK_END`
   flags. Empty input is one zero-length chunk.
4. **Tree reduction** (`src/tree.rs`): combine pairs of eight-word chaining
   values with the `PARENT` flag. The left subtree has the largest
   power-of-two chunk count strictly below the total chunk count.
5. **Root output** (`src/lib.rs`): retain the final node's compression
   inputs, add the `ROOT` flag, and serialize little-endian output.
   Additional 64-byte output blocks use successive output counters.
   The standard digest is the first 32 bytes.

For `abc`, a single block contains the first word `00636261`, has length
3, and carries both chunk boundary flags. Root compression produces:

```text
6437b3ac38465133ffb63b75273a8db548c558465d79db03fd359c6cd5bd9d85
```

## Scope

The library provides `digest(&[u8]) -> [u8; 32]` and
`extend(&[u8], usize) -> Vec<u8>` for **unkeyed** BLAKE3. This version processes
the tree sequentially with logarithmic recursion depth; it does not implement
SIMD, parallel execution, streaming updates, keyed hashing, or key derivation.
It does not include mining logic or telemetry. Use an established library for
production cryptography.

## Running

From this directory:

```powershell
cargo test
cargo run -- "abc"
cargo run -- ""
```

The CLI hashes UTF-8 arguments joined by spaces, defaults to `abc` when there
are no arguments, and prints a hexadecimal digest. An explicit empty argument
hashes the empty message.

BDD features cover each stage and full hashes. Known-answer scenarios use the
upstream byte pattern `input[i] = i % 251` at block and chunk boundaries, and
include uneven trees and 131-byte extendable output. Unit tests additionally
compare boundary cases and output lengths against the official crate.
Undefined or skipped BDD steps and scenario failures cause a nonzero exit.

References:

- [BLAKE3 project](https://github.com/BLAKE3-team/BLAKE3)
- [Specification](https://github.com/BLAKE3-team/BLAKE3-specs/blob/master/blake3.pdf)
- [Official test vectors](https://github.com/BLAKE3-team/BLAKE3/blob/master/test_vectors/test_vectors.json)
