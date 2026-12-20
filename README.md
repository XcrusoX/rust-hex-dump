# rust-hex-dump

Zero-dependency hex and ASCII dump utility written in Rust.

## Usage

Reads from a file path or `stdin`:

```bash
cargo test
cargo run --release -- Cargo.toml
printf "MAGI-01\n" | cargo run --release
```

## Build

```bash
git clone https://github.com/XcrusoX/rust-hex-dump.git
cd rust-hex-dump
cargo build --release
```

## Behavior

- Reads 16-byte lines (handling short pipe/stdin reads cleanly until EOF).
- Outputs 8-digit hex offsets, two 8-byte hex columns, and printable ASCII (substituting `.` for non-printable bytes).
