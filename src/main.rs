use anyhow::Result;
use clap::Parser;
use tracing::error;

use fs_bench::{app, logging, Args};

fn main() -> Result<()> {
    let args = Args::parse();
    logging::init(args.verbose)?;
    match app::run(args) {
        Ok(()) => Ok(()),
        Err(err) => {
            error!("Application failed: {err}");
            Err(err)
        }
    }
}
