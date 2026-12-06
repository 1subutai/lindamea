mod image;
mod scan;

use anyhow::Result;
use clap::{Parser, Subcommand};
use std::path::PathBuf;

#[derive(Parser)]
struct Cli {
    #[command(subcommand)]
    cmd: Cmd,
}

#[derive(Subcommand)]
enum Cmd {
    Bash { image: PathBuf },
}

fn main() -> Result<()> {
    match Cli::parse().cmd {
        Cmd::Bash { image } => {
            let img = image::Image::open(&image)?;
            for h in scan::bash::bash_history(img.raw()) {
                println!("{:#x}  {}  {}", h.off, h.ts, h.cmd);
            }
        }
    }
    Ok(())
}
