# fs-bench Project Overview

`fs-bench` is a Rust command-line tool for stress-testing disks and validating data integrity. It creates large batches of files, streams deterministic content into each file, records MD5 hashes, and verifies those hashes in immediate or batch mode.

## Highlights
- **Language**: Rust 2021 edition
- **Execution model**: synchronous worker threads coordinated by a cancellation-aware queue
- **CLI**: powered by `clap`, with options for file count, size, thread count, verification mode, and read-only validation
- **Observability**: `tracing`-based logs plus `indicatif` progress bars and aggregated run statistics
- **Portability**: builds cleanly on macOS, Linux, and Windows without OS-specific code paths

## Capabilities
- Deterministic pseudo-random data generation to guarantee unique MD5 values per file without excessive CPU cost
- Streaming writes and reads with shared buffers to keep memory usage stable regardless of file count
- Three execution flows: create-only, create-with-immediate-verify, and read-only verification of an existing dataset
- Fail-fast cancellation: all workers stop as soon as any checksum mismatch or I/O error is detected

## Module Layout
- `cli`: argument parsing and enumeration of verification modes
- `config`: normalized settings (`RunConfig`) derived from CLI flags
- `data`: deterministic content generator and reusable buffer wrapper
- `io`: streaming readers/writers and MD5 helpers
- `modes`: orchestration for creation, verification, and read-only runs
- `pipeline`: worker pool and cancellation token infrastructure
- `stats`: `RunStats` accumulator and summary reporting

## Testing & Tooling
- `cargo fmt`, `cargo check`, and `cargo test` are wired into the minimal `justfile`
- Integration-style verification is performed manually by running `cargo run` with different thread and mode combinations
