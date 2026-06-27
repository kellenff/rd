mod range;

use clap::Parser;
use range::RangeSet;
use std::fs::File;
use std::io::{self, BufRead, BufReader, Write};
use std::path::PathBuf;
use std::process::ExitCode;

/// Read files with optional line ranges.
#[derive(Parser)]
#[command(name = "rd", version, about = "Read files with optional line ranges")]
struct Cli {
    /// File to read. If FILE is "-", or if FILE is omitted, read from stdin.
    file: Option<PathBuf>,

    /// Line ranges, 1-indexed inclusive. Comma-separated.
    /// Forms: 5, 5-, -20, 5-20.
    #[arg(short = 'n', long = "lines", value_delimiter = ',')]
    lines: Vec<String>,
}

/// Stream `reader` line by line, write any line whose 1-indexed position is in
/// `ranges` to stdout. Output line endings are normalized to '\n'.
fn process<R: BufRead>(reader: R, ranges: &RangeSet) -> io::Result<()> {
    let stdout = io::stdout();
    let mut out = stdout.lock();
    for (i, line) in reader.lines().enumerate() {
        let line = line?;
        let n = i + 1;
        if ranges.contains(n) {
            out.write_all(line.as_bytes())?;
            out.write_all(b"\n")?;
        }
    }
    Ok(())
}

fn main() -> ExitCode {
    let cli = Cli::parse();

    // No `-n` flag means "match every line". Without this default, an empty
    // range list would match nothing.
    let default = [String::from("1-")];
    let line_specs: &[String] = if cli.lines.is_empty() {
        &default
    } else {
        &cli.lines
    };

    let ranges = match RangeSet::parse_many(line_specs) {
        Ok(rs) => rs,
        Err(e) => {
            eprintln!("rd: invalid range: {}", e);
            return ExitCode::from(2);
        }
    };

    let result = match &cli.file {
        // Explicit "-" — read stdin.
        Some(p) if p == &PathBuf::from("-") => process(io::stdin().lock(), &ranges),
        Some(p) => match File::open(p) {
            Ok(f) => process(BufReader::new(f), &ranges),
            Err(e) => {
                eprintln!("rd: {}: {}", p.display(), e);
                return ExitCode::from(1);
            }
        },
        None => process(io::stdin().lock(), &ranges),
    };

    match result {
        Ok(()) => ExitCode::SUCCESS,
        Err(e) => {
            eprintln!("rd: {}", e);
            ExitCode::from(1)
        }
    }
}
