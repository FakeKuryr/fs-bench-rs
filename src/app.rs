use std::fs;
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::time::Instant;

use anyhow::{Context, Result};
use chrono::Local;
use tracing::{error, info, warn};

use crate::cli::{Args, VerifyMode};
use crate::config::RunConfig;
use crate::modes::{run_create_phase, run_immediate_mode, run_read_only_mode, run_verify_phase};
use crate::pipeline::WorkerPool;
use crate::stats::RunStats;

pub fn run(args: Args) -> Result<()> {
    let config = RunConfig::from_args(args);

    if let Some(read_only) = &config.read_only {
        if config.loops > 1 {
            warn!("Read-only mode does not support multiple loops; skipping repeat cycles");
        }
        return run_read_only(&config, read_only);
    }

    for cycle in 1..=config.loops {
        if config.loops > 1 {
            info!("Starting test cycle {cycle} of {}", config.loops);
        }

        if cycle > 1 {
            cleanup_previous_test_directories()?;
        }

        match run_single_cycle(&config, cycle) {
            Ok(_) => {
                if config.loops > 1 {
                    info!("Test cycle {cycle} completed successfully");
                }
            }
            Err(err) => {
                error!("Test cycle {cycle} failed: {err}");
                if config.loops > 1 {
                    error!("Halting remaining cycles after MD5 verification failure");
                }
                return Err(err);
            }
        }
    }

    if config.loops > 1 {
        info!("All {} test cycles completed successfully", config.loops);
    }

    Ok(())
}

fn run_read_only(config: &RunConfig, directory: &Path) -> Result<()> {
    info!("=== Disk integrity check (read-only mode) ===");
    info!("Verification directory: {:?}", directory);
    info!("Worker threads: {}", config.threads);

    let start = Instant::now();
    let stats = Arc::new(RunStats::new());
    let pool = WorkerPool::new(config.threads);

    run_read_only_mode(config, &pool, directory, stats.clone())?;

    info!("=== Run complete ===");
    info!("Elapsed: {:.2}s", start.elapsed().as_secs_f64());
    stats.print_summary();

    Ok(())
}

fn run_single_cycle(config: &RunConfig, cycle: u32) -> Result<()> {
    let test_dir = create_test_directory(config, cycle)?;
    let start = Instant::now();
    let stats = Arc::new(RunStats::new());
    let pool = WorkerPool::new(config.threads);

    info!("=== Disk performance & integrity test ===");
    info!("Test directory: {:?}", test_dir);
    info!("File count: {}", config.file_count);
    info!("File size: {} MB", config.file_size_bytes / 1024 / 1024);
    info!("Worker threads: {}", config.threads);
    info!(
        "Total data: {:.2} GB",
        config.total_bytes() as f64 / 1024.0_f64.powi(3)
    );
    info!("Verification mode: {:?}", config.verify_mode);

    match config.verify_mode {
        VerifyMode::Immediate => run_immediate_mode(config, &pool, &test_dir, stats.clone())?,
        VerifyMode::Batch => {
            run_create_phase(config, &pool, &test_dir, stats.clone())?;
            if config.skip_verify {
                warn!("Verification phase skipped");
            } else {
                run_verify_phase(config, &pool, &test_dir, stats.clone())?;
            }
        }
    }

    info!("MD5 processing completed for all files");
    info!("=== Run complete ===");
    info!("Elapsed: {:.2}s", start.elapsed().as_secs_f64());
    stats.print_summary();

    Ok(())
}

fn create_test_directory(config: &RunConfig, cycle: u32) -> Result<PathBuf> {
    let dir_name = if let Some(base) = &config.dir_override {
        if config.loops > 1 {
            format!("{}_{}", base, cycle)
        } else {
            base.clone()
        }
    } else {
        Local::now().format("%Y%m%d_%H%M%S").to_string()
    };

    let path = PathBuf::from(dir_name);
    fs::create_dir_all(&path)
        .with_context(|| format!("Failed to create test directory: {:?}", path))?;
    Ok(path)
}

fn cleanup_previous_test_directories() -> Result<()> {
    info!("Cleaning up directories from the previous test run");
    let current_dir = std::env::current_dir()?;

    let mut cleaned = 0;
    for entry in fs::read_dir(&current_dir)? {
        let entry = entry?;
        let path = entry.path();
        if path.is_dir() {
            if let Some(name) = path.file_name().and_then(|n| n.to_str()) {
                if is_timestamp_dir(name) {
                    if let Err(err) = fs::remove_dir_all(&path) {
                        warn!("Failed to remove directory {:?}: {}", path, err);
                    } else {
                        info!("Removed test directory: {:?}", path);
                        cleaned += 1;
                    }
                }
            }
        }
    }

    if cleaned == 0 {
        info!("No previous test directories to clean");
    } else {
        info!("Cleanup removed {} test directories", cleaned);
    }

    Ok(())
}

fn is_timestamp_dir(name: &str) -> bool {
    if name.len() != 15 {
        return false;
    }
    let mut parts = name.split('_');
    match (parts.next(), parts.next(), parts.next()) {
        (Some(date), Some(time), None) if date.len() == 8 && time.len() == 6 => {
            date.chars().all(|c| c.is_ascii_digit()) && time.chars().all(|c| c.is_ascii_digit())
        }
        _ => false,
    }
}
