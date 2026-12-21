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

Run from the repository root:

```powershell
cargo run --release --manifest-path RandomX/animation/Cargo.toml
cargo run --release --manifest-path RandomX/animation/Cargo.toml -- "test key 000" "This is a test" fast
```

Arguments are `[key] [input] [speed]`. The defaults match the RandomX CLI.
Speeds are `normal` (default), `fast`, `enter` (advance with Enter), and
`nodelay`. The final hash and measured stage telemetry are printed after
the walkthrough.
