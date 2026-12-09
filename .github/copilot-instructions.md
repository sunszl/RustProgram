# Project instructions

* This is a small Cargo binary crate named `hello_cargo`, using the Rust 2024 edition. Keep the entry point in `src/main.rs` unless a change explicitly introduces a larger module structure.
* Use standard Rust and Cargo conventions: follow `rustfmt` output, run `cargo fmt --check`, and resolve `cargo clippy --all-targets --all-features -- -D warnings` before completing code changes.
* Use `cargo test --all-targets --all-features` as the primary validation command. There are currently no unit tests, so also run `cargo run` for interactive behavior changes and verify stdin, prompt flushing, newline trimming, and SHA3-512 output.
* Prefer `cargo check --all-targets --all-features` for quick compile validation. Use `cargo build` only when a built executable is required.
* The SHA3 implementation is provided by `sha3 = "0.10"` in `Cargo.toml`; use the existing `sha3::{Digest, Sha3_512}` API and `digest(input.as_bytes())` pattern. Add or update dependencies only when required, and update `Cargo.lock` through Cargo.
* Preserve interactive CLI behavior unless the task requests a change: write prompts to stdout, flush stdout before reading input, read UTF-8 text with `read_line`, trim only the trailing `\r` and `\n`, and print the hash in lower hexadecimal form.
* Use `expect` or another explicit failure path for I/O and library operations; do not introduce silent fallbacks. Prefer focused tests for new behavior and place test modules next to the code they cover.
* Do not edit or remove files under `target/`; it is generated build output and is ignored by Git. Keep `.github/`, `src/`, and dependency files as the source-of-truth locations.
* Make surgical changes and preserve unrelated uncommitted work. Before editing, inspect `Cargo.toml`, `src/main.rs`, and the relevant diff; do not revert existing dependency or source changes.
