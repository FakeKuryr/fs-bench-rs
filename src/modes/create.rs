use std::path::Path;
use std::sync::Arc;

use anyhow::Result;
use indicatif::{ProgressBar, ProgressStyle};
use tracing::debug;

use crate::config::RunConfig;
use crate::data::FileSeed;
use crate::io::{verify_streaming, write_streaming};
use crate::pipeline::{WorkerBuffer, WorkerPool};
use crate::stats::RunStats;

use super::verify::file_paths;

pub fn run_create_phase(
    config: &RunConfig,
    pool: &WorkerPool,
    test_dir: &Path,
    stats: Arc<RunStats>,
) -> Result<()> {
    debug!("Stage 1: create files & generate MD5");
    run_with_workers(
        config,
        pool,
        test_dir,
        stats,
        "{bar:40.cyan/blue}",
        "File creation complete",
        |cfg, dir, buffer, stats, progress, index| {
            create_single(cfg, dir, index, buffer, progress, stats)?;
            Ok(())
        },
    )
}

pub fn run_immediate_mode(
    config: &RunConfig,
    pool: &WorkerPool,
    test_dir: &Path,
    stats: Arc<RunStats>,
) -> Result<()> {
    debug!("Immediate verification: create & validate");
    run_with_workers(
        config,
        pool,
        test_dir,
        stats,
        "{bar:40.green/blue}",
        "File creation and verification complete",
        |cfg, dir, buffer, stats, progress, index| {
            create_single(cfg, dir, index, buffer, progress, stats)?;
            verify_single(cfg, dir, index, buffer, stats)?;
            Ok(())
        },
    )
}

fn create_single(
    config: &RunConfig,
    test_dir: &Path,
    index: u64,
    buffer: &mut crate::data::PatternBuffer,
    progress: &ProgressBar,
    stats: &Arc<RunStats>,
) -> Result<()> {
    let (data_path, md5_path) = file_paths(test_dir, index);
    let mut generator = FileSeed::new(index).into_generator();
    let outcome = write_streaming(
        &data_path,
        &md5_path,
        config.file_size_bytes,
        &mut generator,
        buffer,
    )?;
    stats.record_write(outcome.bytes_written);

    if config.verbose {
        debug!(
            file = ?data_path.file_name().unwrap_or_default(),
            md5 = %outcome.digest,
            "File created"
        );
    }

    progress.inc(1);
    Ok(())
}

fn verify_single(
    config: &RunConfig,
    test_dir: &Path,
    index: u64,
    buffer: &mut crate::data::PatternBuffer,
    stats: &Arc<RunStats>,
) -> Result<()> {
    let (data_path, md5_path) = file_paths(test_dir, index);
    let outcome = verify_streaming(&data_path, &md5_path, buffer)?;
    stats.record_verify(outcome.bytes_read);

    if config.verbose {
        debug!(
            file = ?data_path.file_name().unwrap_or_default(),
            md5 = %outcome.digest,
            "File verified"
        );
    }

    Ok(())
}

fn run_with_workers<F>(
    config: &RunConfig,
    pool: &WorkerPool,
    test_dir: &Path,
    stats: Arc<RunStats>,
    progress_template: &str,
    finish_message: &str,
    worker: F,
) -> Result<()>
where
    F: Fn(
            &RunConfig,
            &Path,
            &mut crate::data::PatternBuffer,
            &Arc<RunStats>,
            &ProgressBar,
            u64,
        ) -> Result<()>
        + Send
        + Sync
        + 'static,
{
    let finish_message = finish_message.to_string();
    let progress = ProgressBar::new(config.file_count);
    progress
        .set_style(
            ProgressStyle::default_bar()
                .template(&format!(
                    "{{spinner:.green}} [{{elapsed_precise}}] {} {{pos}}/{{len}} files ({{per_sec}}, {{eta}})",
                    progress_template
                ))
                .unwrap()
                .progress_chars("##-"),
        );
    progress.enable_steady_tick(std::time::Duration::from_millis(100));

    let tasks: Vec<u64> = (0..config.file_count).collect();
    let test_dir = test_dir.to_path_buf();
    let config = config.clone();
    let progress = Arc::new(progress);
    let worker = Arc::new(worker);

    pool.execute_with_state(
        tasks,
        {
            let chunk_size = config.chunk_size;
            move || WorkerBuffer::new(chunk_size)
        },
        {
            let progress = Arc::clone(&progress);
            let stats = Arc::clone(&stats);
            let worker = Arc::clone(&worker);
            move |state, index, cancel| {
                if cancel.is_cancelled() {
                    return Ok(());
                }
                worker(&config, &test_dir, state.buffer(), &stats, &progress, index)?;
                Ok(())
            }
        },
    )?;

    progress.finish_with_message(finish_message);
    Ok(())
}
