use std::path::{Path, PathBuf};
use std::sync::Arc;

use anyhow::Result;
use indicatif::{ProgressBar, ProgressStyle};
use tracing::debug;

use crate::config::RunConfig;
use crate::io::verify_streaming;
use crate::pipeline::{WorkerBuffer, WorkerPool};
use crate::stats::RunStats;

pub fn file_paths(base: &Path, index: u64) -> (PathBuf, PathBuf) {
    let file_name = format!("test_file_{index:08}.dat");
    let data_path = base.join(&file_name);
    let md5_path = base.join(format!("{file_name}.md5"));
    (data_path, md5_path)
}

pub fn run_verify_phase(
    config: &RunConfig,
    pool: &WorkerPool,
    test_dir: &Path,
    stats: Arc<RunStats>,
) -> Result<()> {
    debug!("Stage 2: verify file MD5");
    run_tasks(
        config,
        pool,
        (0..config.file_count).collect(),
        test_dir.to_path_buf(),
        stats,
        "{bar:40.yellow/blue}",
        "All files verified",
        |cfg, dir, index, buffer, stats, progress| {
            verify_single(cfg, dir, index, buffer, progress, stats)
        },
    )
}

fn verify_single(
    config: &RunConfig,
    test_dir: &Path,
    index: u64,
    buffer: &mut crate::data::PatternBuffer,
    progress: &ProgressBar,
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

    progress.inc(1);
    Ok(())
}

pub(super) fn run_tasks<F>(
    config: &RunConfig,
    pool: &WorkerPool,
    tasks: Vec<u64>,
    test_dir: PathBuf,
    stats: Arc<RunStats>,
    template: &str,
    finish_message: &str,
    worker: F,
) -> Result<()>
where
    F: Fn(
            &RunConfig,
            &Path,
            u64,
            &mut crate::data::PatternBuffer,
            &Arc<RunStats>,
            &ProgressBar,
        ) -> Result<()>
        + Send
        + Sync
        + 'static,
{
    let finish_message = finish_message.to_string();
    let progress = ProgressBar::new(tasks.len() as u64);
    progress
        .set_style(
            ProgressStyle::default_bar()
                .template(&format!(
                    "{{spinner:.green}} [{{elapsed_precise}}] {} {{pos}}/{{len}} files ({{per_sec}}, {{eta}})",
                    template
                ))
                .unwrap()
                .progress_chars("##-"),
        );
    progress.enable_steady_tick(std::time::Duration::from_millis(100));

    let config = config.clone();
    let test_dir = Arc::new(test_dir);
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
            let test_dir = Arc::clone(&test_dir);
            let stats = Arc::clone(&stats);
            let worker = Arc::clone(&worker);
            move |state, index, cancel| {
                if cancel.is_cancelled() {
                    return Ok(());
                }
                worker(
                    &config,
                    test_dir.as_ref(),
                    index,
                    state.buffer(),
                    &stats,
                    &progress,
                )?;
                Ok(())
            }
        },
    )?;

    progress.finish_with_message(finish_message);
    Ok(())
}
