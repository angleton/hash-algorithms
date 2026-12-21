# RandomX Miner and Profiler

An educational Rust interface to **RandomX**, the proof-of-work hash
algorithm Monero has used since November 2019. Complete hashes use the
maintained RandomX reference backend, while independently useful stages
remain implemented in Rust and checked against official vectors.

Development follows **BDD** (Behavior-Driven Development): each stage of
the algorithm is first described as a Gherkin scenario with a known,
official expected result, and only then implemented until that scenario
goes green.

## Why RandomX?

RandomX was designed to make general-purpose CPUs competitive for
proof-of-work, rather than make hashing a fixed sequence of operations that
can be reproduced efficiently in specialized hardware (ASICs). Its approach
combines **dynamic CPU work** with **memory-hardness**: each hash runs
deterministically generated programs in a CPU-oriented virtual machine and
repeatedly accesses a large working set. Specialized hardware is still
possible; the goal is to reduce its efficiency advantage, not to promise that
ASICs can never be built.

### Dynamic work for general-purpose CPUs

A conventional hash has a fixed computation: its data changes, but the
operations are always the same. RandomX also feeds the VM a generated
program. Its instruction set mixes integer and floating-point arithmetic,
branches, and memory operations, so hashing exercises CPU execution units
and their memory hierarchy. CPU targeting is deliberate: CPUs are broadly
available, and their documented instruction sets share a useful common
subset across vendors. The reference implementation can compile VM programs
to native machine code at runtime, avoiding the overhead of interpreting
every instruction.

The program stream is pseudorandom but deterministic: the same key and input
always produce the same hash and program sequence. RandomX chains eight
programs, deriving each later program from the previous program's register
state. A miner cannot compute a candidate's final hash without completing
the chain, even if an intermediate program happens to be unusually costly.

### Memory-hard work and verification

The key initializes a 256 MiB Argon2d Cache. From this, RandomX derives a
Dataset of about 2,080 MiB. A fast-mode miner keeps the Dataset in memory;
light mode keeps the Cache and derives Dataset items as they are needed.
Both modes produce the same hash, while light mode trades lower memory use
for more computation.

The Dataset is deliberately larger than typical on-chip cache and is
accessed throughout VM execution. This makes memory latency and capacity
part of the work, rather than allowing a design to rely only on a small,
fast computation core. The 256 MiB light-mode option lets verifiers validate
proofs without storing the full Dataset, while preserving the same result.

## History: CryptoNight to RandomX

RandomX was **not a renamed CryptoNight**. They are different proof-of-work
algorithms. CryptoNight was designed around 2013 as part of CryptoNote, and
Monero inherited it when the Monero chain began on April 18, 2014.
CryptoNight's design used AES, 64-bit multiplication, and a memory-hard
scratchpad sized to fit CPU cache. Monero later changed the algorithm to
break compatibility with known mining ASICs, but efficient CryptoNight ASICs
were developed anyway; its original ASIC-resistance goal ultimately failed.

Monero's proof-of-work timeline makes the transition clear:

| Monero activation | Proof-of-work |
|---|---|
| Block 0 — April 18, 2014 | CryptoNight v0 |
| Block 1,546,000 — April 6, 2018 | CryptoNight v1 |
| Block 1,685,555 — October 18, 2018 | CryptoNight v2 |
| Block 1,788,000 — March 9, 2019 | CryptoNight-R |
| Block 1,978,433 — November 30, 2019 | RandomX |

The switch replaced CryptoNight-R with a different algorithm. Rather than
relying mainly on a memory-hard fixed hash and revisions intended to break
ASIC compatibility, RandomX makes the work depend on a changing CPU program
as well as a large memory working set.

There was no earlier proof-of-work algorithm in Monero's own chain: it
started with CryptoNight. In the broader history of cryptocurrency mining,
proof-of-work algorithms such as Bitcoin's SHA-256 predate CryptoNight.

## Hashing Versus Brute-Force Mining

RandomX itself is deterministic: for a fixed `key` and `input`, it always
returns the same 256-bit digest. It does not search for a result internally.
The brute-force search happens outside the hash function. For each candidate
nonce, a miner changes the block header supplied as `input`, runs RandomX, and
checks whether the digest satisfies the network target:

```text
header with nonce 0 -> RandomX -> digest 0 -> target check
header with nonce 1 -> RandomX -> digest 1 -> target check
header with nonce 2 -> RandomX -> digest 2 -> target check
...
```

RandomX makes each trial expensive in general-purpose CPU resources and
memory. Since the digest behaves pseudorandomly, a miner cannot infer a
successful nonce from nearby failures. If one candidate has probability $p$ of
meeting the target, the expected search effort is $1/p$ hashes. A verifier
performs the same deterministic calculation once for the claimed block.

The `key` is held constant across many candidate inputs. Its Cache and other
key-derived state can be reused, while input-dependent VM execution is
repeated for each nonce.

## Project status

The light-mode hash pipeline is complete and passes the official RandomX
hash vectors. Cache initialization, AES generation, dataset register
seeding, and reciprocal arithmetic also have stage-level vector tests.
Telemetry reports wall time, process CPU time, CPU share, and attributed
memory for cache initialization, VM initialization, and hash execution.

The full VM, superscalar generator, Dataset expansion, and JIT are supplied
by `randomx-rs`, which builds the maintained RandomX C++ implementation.

## How a single RandomX hash is computed

`calculate_hash(key, input) -> [u8; 32]` is the entire algorithm, and it
takes exactly two byte strings in:

- **`key`** — in Monero, the hash of a designated "key block" from the
  chain. It changes rarely (roughly every 2048 blocks, ~2.8 days), and
  everything derived from it alone (Cache, superscalar programs, Dataset)
  is expensive to (re)compute but can be reused across millions of hashes.
  It's an input to the algorithm, not a secret — anyone verifying a block
  recomputes the same Cache from the same public key block.
- **`input`** — the actual thing being hashed on each attempt: in Monero,
  the block header ("blob") with a candidate `nonce` value plugged in. This
  is what changes on *every single guess* in the brute-force mining loop —
  the miner holds `key`'s derived state fixed and changes the nonce,
  computing a fresh hash for each candidate and checking the result
  against the difficulty target.

A real miner reuses the expensive `key`-derived state (the Cache/Dataset)
across all those `input` values; this project starts by treating the whole
thing as one call so the mechanics are clear, before optimizing reuse.

### From input to output: how the pieces connect

Each stage below both *consumes* something from the stage before it and
*produces* something the next stage needs — nothing is computed in
isolation. At a glance:

```mermaid
flowchart TD
    K["key"] -->|Argon2d| C["Cache (256 MiB)"]
    C -->|SuperscalarHash| D["Dataset items, derived on demand"]
    I["input"] -->|Blake2b-512| S["64-byte seed"]
    S -->|AesGenerator1R| SP["initial 2 MiB scratchpad"]
    S -->|AesGenerator1R state, then AesGenerator4R| P["generate and execute VM program"]
    D --> P
    SP --> P
    P -->|Blake2b-512 of register file, between programs| P
    P -->|after 8 programs| F["fingerprint final scratchpad"]
    F --> R["place fingerprint in register file"]
    R -->|Blake2b-256| OUT["32-byte RandomX hash"]
```

The `key` determines the Cache and Dataset; the `input` determines the
initial seed and scratchpad. Each of the first seven programs leaves a
register file that is hashed to seed the next program. The scratchpad
persists and is modified throughout the chain. After the eighth program,
a fingerprint of the final scratchpad is placed into the register file
before the final Blake2b hash.

### What makes one trial CPU- and memory-heavy

- **Argon2d Cache initialization** uses 256 MiB and data-dependent memory
  accesses. It is key-dependent and normally reused across many trials.
- **Dataset access** derives 64-byte items from the Cache in light mode. This
  saves the roughly 2 GiB fast-mode Dataset but spends more CPU time per
  access.
- **Generated programs** create different integer, floating-point, branch,
  and memory instructions from the changing input state.
- **Scratchpad execution** repeatedly accesses a 2 MiB per-hash scratchpad
  for 8 chained programs, each containing 256 instructions and running for
  2048 loop iterations in the v1 configuration described here.

The result is a deliberately costly trial with latency-sensitive CPU work and
a substantial memory footprint. The CLI telemetry shows measured wall time,
process CPU time, CPU share, and attributed memory for cache initialization,
VM initialization, and hash execution.

### 1. Cache — turning the key into 256 MiB of noise

*Module: [`src/cache.rs`](src/cache.rs)* — **consumes:** `key`. **produces:** the Cache.

RandomX runs [Argon2d](https://en.wikipedia.org/wiki/Argon2) (the
data-dependent variant of the password-hashing function Argon2) over the
key to produce a 256 MiB block of pseudo-random bytes called the **Cache**.
Argon2d itself is memory-hard and slow by design, which is exactly why
RandomX reuses this result across many hashes rather than recomputing it
every time.

Fixed parameters (see [`src/params.rs`](src/params.rs)):
- password = the key `K`
- salt = the literal bytes `"RandomX\x03"`
- 3 iterations, 1 lane (no parallelism), 262144 KiB (256 MiB) of memory

### 2. SuperscalarHash — expanding the Cache into a Dataset on demand

**Native RandomX backend** — **consumes:** the Cache (indirectly, `key`). **produces:** Dataset items, computed one at a time whenever step 4c asks for one.

The *real* memory-hard structure RandomX wants you to have is the
**Dataset**: over 2 GiB of pseudo-random data. Keeping all 2 GiB resident
is called **fast mode** — it's what a real miner uses because it's fast.
But requiring 2 GiB just to *verify* one hash would be unfriendly to
lightweight nodes, so RandomX also defines **light mode**: instead of
storing the Dataset, each 64-byte Dataset item is derived on the fly from
the 256 MiB Cache. Both modes are required to produce identical hashes.

The derivation isn't just "hash a chunk of the Cache" (too cheap to be
memory-hard on its own) — it combines 8 pseudo-random reads from the Cache
with a sequence of 8 generated **superscalar programs**: short, fixed
sequences of integer instructions (multiply, add, xor, rotate...) designed
by RandomX's authors to require significant *latency* (dependent
instruction chains) to compute, not just memory bandwidth. This is what
makes light mode slow but low-memory, and fast mode fast but memory-hungry
— both arrive at the same answer.

This project uses the reference backend in **light mode**. It needs the
256 MiB Cache rather than the full Dataset, at the cost of slower hashing.

### 3. Seeding the scratchpad and first program

**Consumes:** `input`. **Produces:** the initialized scratchpad and the
generator state used for program #0.

Blake2b-512 hashes `input` to a 64-byte seed. `AesGenerator1R`, initialized
with that seed, fills the 2 MiB scratchpad. Its final state initializes
`AesGenerator4R`, which supplies the bytes for the first program and its
configuration.

### 4. Running 8 chained programs

**Native RandomX VM** — **consumes:** generator state, the scratchpad, and
Dataset items. **Produces:** updated registers and scratchpad contents.

RandomX executes `RANDOMX_PROGRAM_COUNT` = **8** programs in sequence.
For each program:

**a. Generate the program.** `AesGenerator4R` supplies 128 bytes of
configuration and 256 instructions of 8 bytes each in the v1 configuration.
Instructions include integer and floating-point arithmetic, conditional
branches, and scratchpad accesses. The generated program changes as the
generator state changes.

**b. Configure the VM.** The generated configuration sets up the program
and VM state. The register file includes eight 64-bit integer registers
(`r0..r7`) and floating-point registers grouped as `f0..f3`, `e0..e3`,
and `a0..a3`.

**c. Execute.** The 2 MiB **scratchpad** (the
VM's private, per-hash working memory — much smaller than the Cache/
Dataset, and addressed at three granularities: 16 KiB / 256 KiB / 2 MiB
windows, `L1`/`L2`/`L3` in [`src/params.rs`](src/params.rs)) is used
throughout execution. The VM runs the program loop for
`RANDOMX_PROGRAM_ITERATIONS` = **2048** iterations, accessing the scratchpad
and mixing in Dataset items.

**d. Chain the next program.** After each of the first seven programs,
Blake2b-512 hashes the register file to seed `AesGenerator4R` for the
next program. The eighth program proceeds to finalization instead.

### 5. Finalizing the hash

**Consumes:** the final register file and scratchpad. **Produces:** the
final output.

`AesHash1R` fingerprints the final scratchpad into 64 bytes. Those bytes
replace the last 64 bytes of the register file, and Blake2b-256 hashes the
resulting 256-byte register file. The 32-byte digest is the RandomX hash
that a miner compares against the network difficulty target.

## Repository layout

```
src/
  lib.rs             Top-level calculate_hash() and the full pipeline walkthrough
  params.rs          Fixed RandomX constants (from the official spec)
  cache.rs           Stage 1: Argon2d-derived Cache
  dataset.rs          Dataset-item register seeding helper
  reciprocal.rs        The IMUL_RCP reciprocal helper (pure integer math)
  aes_generator.rs    AesGenerator1R / AesGenerator4R helpers
  telemetry.rs        Wall time, CPU time, CPU share, and memory reporting
  main.rs             CLI entry point (prints one hash and telemetry)
features/
  reciprocal/          Per-step: the IMUL_RCP reciprocal function
  cache/               Per-step: Argon2d cache spot-checks
  dataset/             Per-step: Dataset item register seeding
  aes_generator/       Per-step: AesGenerator1R
  full_hash/           Integration: the whole pipeline combined
tests/
  cucumber_reciprocal.rs    Step definitions for features/reciprocal/
  cucumber_cache.rs         Step definitions for features/cache/
  cucumber_dataset.rs       Step definitions for features/dataset/
  cucumber_aes_generator.rs Step definitions for features/aes_generator/
  cucumber.rs               Step definitions for features/full_hash/
```

Each exposed stage gets its own feature folder and matching test binary, with
known-good input/output values. This follows the same
each-step-then-the-whole-thing approach used when testing a hash block by
block before testing the full digest.

## Running the tests

Building `randomx-rs` requires CMake and a C++ compiler. On Windows, install
CMake and the Desktop development with C++ workload for Visual Studio.

Run the default vector and print its telemetry:

```powershell
cargo run --release
cargo run --release -- "test key 000" "This is a test"
```

```powershell
cargo test                          # every suite, step-level and full-hash
cargo test --test cucumber_reciprocal
cargo test --test cucumber_cache
cargo test --test cucumber_dataset
cargo test --test cucumber_aes_generator
cargo test --test cucumber          # full end-to-end hash (features/full_hash/)
```

Each suite runs the Gherkin scenarios in its `features/<stage>/` folder
against the corresponding module. Expected values are the official
reference test vectors from the upstream
[RandomX repository](https://github.com/tevador/RandomX)'s test suite
(`src/tests/tests.cpp`) wherever those exist; the Dataset register-seeding
scenarios were instead computed independently from the documented formula
(`doc/specs.md` section 7.3), as a cross-check on the constants themselves.
A fully correct implementation should make every scenario pass without any
test changes.

## Running the binary

```powershell
cargo run
```

The binary computes the default reference hash and prints its telemetry. You
can provide a key and input explicitly:

```powershell
cargo run --release -- "test key 000" "This is a test"
```

For an animated terminal walkthrough of the light-mode pipeline followed by
a real hash calculation, see [animation/](animation/):

```powershell
cargo run --release --manifest-path animation/Cargo.toml
```

The walkthrough illustrates conceptual stages; live backend timings are
available only for Cache initialization, VM initialization, and hash
execution.

To model a mining loop, vary the nonce in the input and call the hash function
for each candidate, then compare each digest with a target. This educational
CLI exposes the single-trial computation; it does not implement a nonce range
or network difficulty target.

## References

- [RandomX repository (tevador/RandomX)](https://github.com/tevador/RandomX) — the reference C++ implementation and specification (`doc/specs.md`, `doc/design.md`)
- [RandomX design document](https://github.com/tevador/RandomX/blob/master/doc/design.md) — rationale for dynamic programs, CPU targeting, chained execution, and memory-hardness
- [Monero Docs: CryptoNight](https://docs.getmonero.org/proof-of-work/cryptonight/) — CryptoNight's origins, design goals, ASIC history, and replacement
- [Monero technical specifications](https://docs.getmonero.org/technical-specs/) — PoW versions, block heights, and activation dates
- [Bitcoin whitepaper](https://bitcoin.org/bitcoin.pdf) — an earlier SHA-256 proof-of-work design
- [Monero's RandomX proof-of-work documentation](https://www.getmonero.org/resources/moneropedia/randomx.html)
