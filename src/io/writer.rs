use std::fs::File;
use std::io::{BufWriter, Write};
use std::path::Path;

use anyhow::{Context, Result};

use crate::data::{PatternBuffer, PatternGenerator};

use super::{Md5Digest, Md5Sink};

pub struct WriteOutcome {
    pub digest: Md5Digest,
    pub bytes_written: u64,
}

pub fn write_streaming(
    data_path: &Path,
    md5_path: &Path,
    file_size_bytes: u64,
    generator: &mut PatternGenerator,
    buffer: &mut PatternBuffer,
) -> Result<WriteOutcome> {
    let file = File::create(data_path)
        .with_context(|| format!("Failed to create file: {:?}", data_path))?;
    let mut writer = BufWriter::new(file);
    let mut hash = Md5Sink::new();

    let mut remaining = file_size_bytes;
    let mut total_written = 0u64;
    let chunk_size = buffer.capacity().max(1024 * 1024);
    buffer.ensure_capacity(chunk_size);

    while remaining > 0 {
        let to_write = remaining.min(chunk_size as u64) as usize;
        let chunk = buffer.as_mut(to_write);
        generator.fill_bytes(chunk);
        writer
            .write_all(chunk)
            .with_context(|| format!("Failed to write file: {:?}", data_path))?;
        hash.update(chunk);
        total_written += to_write as u64;
        remaining -= to_write as u64;
    }

    writer
        .flush()
        .with_context(|| format!("Failed to flush file: {:?}", data_path))?;

    let digest = hash.finalize();
    std::fs::write(md5_path, digest.as_str())
        .with_context(|| format!("Failed to write MD5 file: {:?}", md5_path))?;

    Ok(WriteOutcome {
        digest,
        bytes_written: total_written,
    })
}
