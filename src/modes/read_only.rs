use std::fs;
use std::path::Path;
use std::sync::Arc;

use anyhow::{anyhow, Context, Result};
use tracing::debug;

use super::verify::{file_paths, run_tasks};
use crate::config::RunConfig;
use crate::io::verify_streaming;
use crate::pipeline::WorkerPool;
use crate::stats::RunStats;

pub fn run_read_only_mode(
    config: &RunConfig,
    pool: &WorkerPool,
    directory: &Path,
    stats: Arc<RunStats>,
) -> Result<()> {
    debug!("Read-only mode: verify existing files");
    let indices = discover_indices(directory)?;
    if indices.is_empty() {
        return Err(anyhow!("No .dat files found in directory {:?}", directory));
    }

    debug!("Discovered {} test files", indices.len());
    run_tasks(
        config,
        pool,
        indices,
        directory.to_path_buf(),
        stats,
        "{bar:40.yellow/blue}",
        "All files verified (read-only)",
        |cfg, dir, index, buffer, stats, progress| {
            let (data_path, md5_path) = file_paths(dir, index);
            let outcome = verify_streaming(&data_path, &md5_path, buffer)?;
            stats.record_verify(outcome.bytes_read);

            if cfg.verbose {
                debug!(
                    file = ?data_path.file_name().unwrap_or_default(),
                    md5 = %outcome.digest,
                    "File verified"
                );
            }

            progress.inc(1);
            Ok(())
        },
    )
}
fn discover_indices(base_dir: &Path) -> Result<Vec<u64>> {
    let mut indices = Vec::new();
    for entry in fs::read_dir(base_dir)
        .with_context(|| format!("Failed to read directory: {:?}", base_dir))?
    {
        let entry = entry
            .with_context(|| format!("Failed to read entry from directory: {:?}", base_dir))?;
        if entry.file_type()?.is_file() {
            if let Some(name) = entry.file_name().to_str() {
                if let Some(index) = extract_file_index(name) {
                    indices.push(index);
                }
            }
        }
    }

    indices.sort_unstable();
    Ok(indices)
}

fn extract_file_index(file_name: &str) -> Option<u64> {
    if let Some(index_part) = file_name
        .strip_prefix("test_file_")
        .and_then(|s| s.strip_suffix(".dat"))
    {
        index_part.parse().ok()
    } else {
        None
    }
}
