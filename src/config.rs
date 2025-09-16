use std::path::PathBuf;

use crate::cli::{Args, VerifyMode};

pub const DEFAULT_CHUNK_SIZE: usize = 4 * 1024 * 1024; // 4 MiB

#[derive(Clone)]
pub struct RunConfig {
    pub file_count: u64,
    pub file_size_bytes: u64,
    pub threads: usize,
    pub verify_mode: VerifyMode,
    pub skip_verify: bool,
    pub verbose: bool,
    pub read_only: Option<PathBuf>,
    pub loops: u32,
    pub dir_override: Option<String>,
    pub chunk_size: usize,
}

impl RunConfig {
    pub fn from_args(args: Args) -> Self {
        let file_size_bytes = args.size * 1024 * 1024;
        let read_only = args.read_only.map(PathBuf::from);

        Self {
            file_count: args.count,
            file_size_bytes,
            threads: args.threads.max(1),
            verify_mode: args.verify_mode,
            skip_verify: args.skip_verify,
            verbose: args.verbose,
            read_only,
            loops: args.loops.max(1),
            dir_override: args.dir_name,
            chunk_size: DEFAULT_CHUNK_SIZE,
        }
    }

    pub fn total_bytes(&self) -> u64 {
        self.file_size_bytes.saturating_mul(self.file_count)
    }
}
