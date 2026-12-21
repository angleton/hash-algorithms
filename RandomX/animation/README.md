# RandomX Animation

![Looping RandomX light-mode pipeline walkthrough](images/randomx-animation.gif)

A terminal walkthrough of the RandomX light-mode hash pipeline, followed by
one real hash using the parent project's `randomx` library. The animation
explains the stages; the backend currently exposes timings for Cache
initialization, VM initialization, and hash execution, not live progress
through individual VM instructions.

GitHub plays the looping GIF above when this folder is opened. It is an
illustrative preview; run the terminal program below to calculate a real
hash.

## How RandomX generates and runs VM programs

RandomX has two distinct kinds of generated programs. **Superscalar
programs** are key-derived instruction sequences used to construct Dataset
items. The **VM programs** described here are generated for each hash and run
against the scratchpad and Dataset.

The input is hashed with Blake2b-512 to seed `AesGenerator1R`, which fills
the 2 MiB scratchpad. The generator's final state initializes
`AesGenerator4R`, the deterministic byte stream used to program the VM. For
each program, the stream supplies 128 bytes of configuration followed by
`8 × RANDOMX_PROGRAM_SIZE` bytes of instructions. In this project's v1
configuration, that is 128 bytes of configuration plus 2,048 bytes for 256
64-bit instructions.

These are VM bytecode words, not x86 or other host CPU instructions. Each
64-bit word encodes an opcode, register selections, modifiers, and (where
needed) a 32-bit immediate. Every possible opcode byte maps to an operation,
so random bytes decode directly as instructions. The v1 instruction set has
29 operations represented by 256 opcode values, which weights their
frequency: 17 integer operations use 120 opcode values, 9 floating-point
operations use 94, 2 control-flow operations use 26, and the store operation
uses 16. For example, `IADD_RS` and `IMUL_R` do integer arithmetic, `FADD_R`
and `FMUL_R` do floating-point arithmetic, `CBRANCH` changes control flow,
and `ISTORE` writes to the scratchpad. `_M` variants use scratchpad values
as operands. Branch offsets and conditions prevent infinite loops.

The separate 128-byte configuration initializes constant floating-point
registers and memory registers, selects integer registers for address
formation, sets a Dataset offset, and provides floating-point register
masks. Thus each program has both its own instruction bytes and the VM
configuration used to execute them.

RandomX chains **eight** programs. The first uses the input-derived
`AesGenerator4R` state. After each of the first seven programs, Blake2b-512
hashes the 256-byte VM register file; that digest becomes the generator
state for the next program. The scratchpad persists and changes throughout
the chain. In the v1 configuration, each 256-instruction program is reused
for 2,048 VM loop iterations rather than regenerated on every iteration.
Those iterations mix registers with scratchpad data and read 64-byte
Dataset items. A backend may interpret the bytecode or translate it to
native instructions without changing the program's meaning.

For the parameter values used here, see [`../src/params.rs`](../src/params.rs)
and the [upstream RandomX specification](https://github.com/tevador/RandomX/blob/master/doc/specs.md#4-virtual-machine).

Run from the repository root:

```powershell
cargo run --release --manifest-path RandomX/animation/Cargo.toml
cargo run --release --manifest-path RandomX/animation/Cargo.toml -- "test key 000" "This is a test" fast
```

Arguments are `[key] [input] [speed]`. The defaults match the RandomX CLI.
Speeds are `normal` (default), `fast`, `enter` (advance with Enter), and
`nodelay`. The final hash and measured stage telemetry are printed after
the walkthrough.
