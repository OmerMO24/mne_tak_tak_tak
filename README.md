# qz

## Building

Requires Rust 1.77+ and a processor supporting AVX2 + FMA (Intel Haswell / AMD Zen or later). Linux x86_64 only.

```sh
cargo build --release
```

## Running

```sh
cargo run --release -- [OPTIONS]
```

## Options

| Flag | Long | Default | Values / Format | Description |
|------|------|---------|-----------------|-------------|
| `-m` | `--mode` | `a` | `a`, `b`, `c` | Selects the primary operating mode. |
| `-l` | `--length` | `3.0` | float (seconds) | Duration of the output in seconds. |
| `-r` | `--rate` | `44100` | integer (Hz) | Processing rate. |
| | `--resolution` | `256` | integer | Internal table resolution. Higher values increase fidelity. |
| `-o` | `--output` | `output.wav` | file path | Output file path. |
| `-t` | `--transform` | `off` | `off`, `x`, `y`, `z` | Applies a second-order transform to the signal. |
| | `--threshold` | `1000.0` | float (Hz) | Frequency parameter for the transform. |
| | `--intensity` | `0.707` | float | Sharpness parameter for the transform. Range ~0.1 to 20.0. |
| `-c` | `--channel` | *(see below)* | `a:b:c` | Defines an input channel. Can be repeated. |

## Channels

Channels are specified as colon-separated triples: `a:b:c`

- `a` — float, primary parameter (Hz)
- `b` — float, gain (0.0 to 1.0)
- `c` — float, spatial position (-1.0 to 1.0)

If no channels are specified, four default channels are used.

## Examples

```sh
# Default configuration
cargo run --release

# Mode B with transform X applied
cargo run --release -- --mode b --transform x --threshold 800 --intensity 5.0

# Custom channels
cargo run --release -- -c 261:0.2:-0.5 -c 330:0.2:0.0 -c 392:0.2:0.5

# Six channels with high intensity transform
cargo run --release -- -c 261:0.15:0 -c 330:0.15:0 -c 392:0.15:0 -c 523:0.15:0 -c 659:0.15:0 -c 784:0.15:0 --transform x --threshold 600 --intensity 12

# Extended duration, high resolution
cargo run --release -- --length 10 --resolution 1024 --rate 48000
```

## Project Structure

```
.
├── Cargo.toml
├── build.rs
├── asm/
│   └── k.s
└── src/
    ├── main.rs
    ├── k.rs
    ├── h.rs
    └── g.rs
```


