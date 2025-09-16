# Original Requirements

The initial request for `fs-bench` was to build a cross-platform disk integrity tester with the following capabilities:

1. Implemented in Rust with attention to multithreading performance across macOS, Windows, and Linux.
2. Create a timestamped directory in the current working directory for each run.
3. Inside that directory generate 100k–1M files (default 10 MB each), with file count and size configurable via CLI, and produce an accompanying `.md5` checksum file for every data file.
4. Support configurable worker counts to exercise concurrent I/O paths.
5. After writing data, recompute MD5 hashes and panic immediately on any mismatch with a clear error message.
6. Provide a `justfile` for building and running the project.

Additional TODO items from the brief:
- Use `clap` for argument parsing.
- Offer a flag to select between immediate verification (per file) and batch verification (after all writes complete).
