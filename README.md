# Hash Algorithms

Educational hashing implementations built using BDD (Behavior-Driven
Development), with stage-level scenarios and end-to-end tests. SHA-256 and
Scrypt are implemented in Rust for learning; RandomX uses a reference
backend for complete hashes alongside independently implemented stages.

## Algorithms

- [**RandomX**](RandomX/) — the memory-hard, CPU-friendly proof-of-work
  hash algorithm used by Monero, with a working light-mode implementation
  and CPU/memory telemetry. See [RandomX/README.md](RandomX/README.md).
- [**SHA-256**](SHA256/) — an educational, from-scratch implementation of
  the standard SHA-256 pipeline, with stage-level and end-to-end tests.
- [**Scrypt**](Scrypt/) — an educational implementation of the memory-hard
  password-based key derivation function used by Litecoin and other coins.

More algorithms will be added here over time, each in their own top-level
directory.
