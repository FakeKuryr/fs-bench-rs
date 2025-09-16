use std::fs::File;
use std::io::{BufReader, Read};
use std::path::Path;

use anyhow::{anyhow, Context, Result};

use crate::data::PatternBuffer;

use super::{Md5Digest, Md5Sink};

pub struct ReadOutcome {
    pub digest: Md5Digest,
    pub bytes_read: u64,
}

pub fn verify_streaming(
    data_path: &Path,
    md5_path: &Path,
    buffer: &mut PatternBuffer,
) -> Result<ReadOutcome> {
    let expected_md5 = std::fs::read_to_string(md5_path)
        .with_context(|| format!("Failed to read MD5 file: {:?}", md5_path))?;
    let file =
        File::open(data_path).with_context(|| format!("Failed to open file: {:?}", data_path))?;
    let mut reader = BufReader::new(file);
    let mut hash = Md5Sink::new();

    let mut total_read = 0u64;
    let chunk_size = buffer.capacity().max(1024 * 1024);
    buffer.ensure_capacity(chunk_size);

    loop {
        let chunk = buffer.as_mut(chunk_size);
        let read_bytes = reader
            .read(chunk)
            .with_context(|| format!("Failed to read file: {:?}", data_path))?;
        if read_bytes == 0 {
            break;
        }
        hash.update(&chunk[..read_bytes]);
        total_read += read_bytes as u64;
    }

    let digest = hash.finalize();
    if digest.as_str().trim() != expected_md5.trim() {
        return Err(anyhow!(
            "MD5 mismatch for {:?}\nexpected: {}\nactual: {}",
            data_path,
            expected_md5.trim(),
            digest
        ));
    }

    Ok(ReadOutcome {
        digest,
        bytes_read: total_read,
    })
}
