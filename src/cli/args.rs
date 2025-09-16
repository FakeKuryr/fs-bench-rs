use clap::{Parser, ValueEnum};

/// Disk performance and integrity benchmark tool
#[derive(Parser)]
#[command(name = "fs-bench")]
#[command(about = "A disk performance and integrity testing tool")]
pub struct Args {
    /// Number of files to create
    #[arg(short, long, default_value = "100000")]
    pub count: u64,

    /// Size of each file in megabytes
    #[arg(short, long, default_value = "10")]
    pub size: u64,

    /// Number of worker threads
    #[arg(short, long, default_value = "4")]
    pub threads: usize,

    /// Output directory name (defaults to timestamp)
    #[arg(long)]
    pub dir_name: Option<String>,

    /// Skip the verification phase
    #[arg(long)]
    pub skip_verify: bool,

    /// Verbose logging
    #[arg(short, long)]
    pub verbose: bool,

    /// Verification mode: immediate (per file) or batch (after all writes)
    #[arg(long, value_enum, default_value = "batch")]
    pub verify_mode: VerifyMode,

    /// Read-only mode: verify existing files without creating new ones
    #[arg(long)]
    pub read_only: Option<String>,

    /// Number of times to repeat the test cycle
    #[arg(long, default_value = "1")]
    pub loops: u32,
}

/// MD5 verification mode
#[derive(ValueEnum, Clone, Debug, Copy, Eq, PartialEq)]
pub enum VerifyMode {
    /// Immediate verification after each write
    Immediate,
    /// Batch verification after all files are written
    Batch,
}
