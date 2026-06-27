mod range;

use clap::Parser;
use std::path::PathBuf;

/// Read files with optional line ranges.
#[derive(Parser)]
#[command(name = "rd", about = "Read files with optional line ranges")]
struct Cli {
    /// File to read. If FILE is "-", or if FILE is omitted, read from stdin.
    file: Option<PathBuf>,

    /// Line ranges, 1-indexed inclusive. Comma-separated.
    /// Forms: 5, 5-, -20, 5-20.
    #[arg(short = 'n', long = "lines", value_delimiter = ',')]
    lines: Vec<String>,
}

fn main() {
    let cli = Cli::parse();
    println!("file={:?} lines={:?}", cli.file, cli.lines);
}
