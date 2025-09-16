use std::sync::atomic::{AtomicU64, Ordering};
use std::time::Instant;

use tracing::info;

pub struct RunStats {
    pub files_created: AtomicU64,
    pub files_verified: AtomicU64,
    pub bytes_written: AtomicU64,
    pub bytes_read: AtomicU64,
    pub start_time: Instant,
}

impl Default for RunStats {
    fn default() -> Self {
        Self::new()
    }
}

impl RunStats {
    pub fn new() -> Self {
        Self {
            files_created: AtomicU64::new(0),
            files_verified: AtomicU64::new(0),
            bytes_written: AtomicU64::new(0),
            bytes_read: AtomicU64::new(0),
            start_time: Instant::now(),
        }
    }

    pub fn record_write(&self, bytes: u64) {
        self.files_created.fetch_add(1, Ordering::Relaxed);
        self.bytes_written.fetch_add(bytes, Ordering::Relaxed);
    }

    pub fn record_verify(&self, bytes: u64) {
        self.files_verified.fetch_add(1, Ordering::Relaxed);
        self.bytes_read.fetch_add(bytes, Ordering::Relaxed);
    }

    pub fn print_summary(&self) {
        let elapsed = self.start_time.elapsed();
        let files_created = self.files_created.load(Ordering::Relaxed);
        let files_verified = self.files_verified.load(Ordering::Relaxed);
        let bytes_written = self.bytes_written.load(Ordering::Relaxed);
        let bytes_read = self.bytes_read.load(Ordering::Relaxed);

        info!("=== Summary ===");
        info!("Elapsed: {:.2}s", elapsed.as_secs_f64());
        info!("Files created: {files_created}");
        info!("Files verified: {files_verified}");
        info!(
            "Bytes written: {:.2} GB",
            bytes_written as f64 / 1024.0 / 1024.0 / 1024.0
        );
        info!(
            "Bytes read: {:.2} GB",
            bytes_read as f64 / 1024.0 / 1024.0 / 1024.0
        );
        info!(
            "Write throughput: {:.2} GB/s",
            (bytes_written as f64 / 1024.0 / 1024.0 / 1024.0) / elapsed.as_secs_f64()
        );
        if bytes_read > 0 {
            info!(
                "Read throughput: {:.2} GB/s",
                (bytes_read as f64 / 1024.0 / 1024.0 / 1024.0) / elapsed.as_secs_f64()
            );
        }
    }
}
