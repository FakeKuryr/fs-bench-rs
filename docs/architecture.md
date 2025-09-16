# fs-bench Architecture & Performance Profile

**Current Status**: Production-ready validation tool with demonstrated scale to 200K+ files.

## Overview
`fs-bench` is a filesystem benchmarking and integrity verification CLI. It targets enterprise storage validation scenarios where bulk file creation, hashing, and verification are required as part of acceptance or diagnostic workflows.

### Core Features
- Multiple modes: create, create-and-verify immediately, or verify an existing dataset.
- Proven scalability from small smoke tests to very large runs (hundreds of thousands of files).
- Deterministic MD5 verification with fail-fast behavior on the first mismatch.
- Cross-platform binaries with identical semantics.
- Real-time progress bars coupled with structured logging and summary statistics.

## Design Highlights
- **Worker Queue Pattern**: a bounded number of worker threads pull file indices from a shared queue, eliminating scheduler overhead and excessive task creation.
- **Resource Matching**: default concurrency matches CPU threads; additional cancellation logic stops work as soon as a failure occurs.
- **Memory Efficiency**: workers reuse a streaming buffer, keeping memory usage O(1) relative to file count.
- **Visibility**: tracing logs capture lifecycle events while progress bars provide user feedback.

## Technology Stack
- Rust 2021
- `clap` for CLI, `tracing` for logging, `indicatif` for progress visualization
- `md5` crate for hashing and `anyhow` for error context
- `just` for lightweight developer workflows

## Example Usage
```bash
# Batch creation then verification
cargo run -- --count 1000 --size 10 --threads 8

# Immediate verification after each file
cargo run -- --count 500 --size 20 --threads 4 --verify-mode immediate

# Read-only validation of an existing dataset
cargo run -- --read-only /path/to/test_dir --threads 8
```
