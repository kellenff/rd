# `rd` — Read files with optional line ranges

**Date:** 2026-06-27
**Status:** Approved — pending implementation

## Purpose

A general-purpose CLI utility that reads a file (or stdin) and prints selected line ranges. Positions `rd` as a `sed -n` / `head` replacement: pipe-friendly, predictable, single-purpose.

## Surface

```
rd [OPTIONS] [FILE]

Arguments:
  [FILE]    File to read. If FILE is "-", or if FILE is omitted, read from stdin.

Options:
  -n, --lines <RANGES>    Line ranges, comma-separated.
                          Forms: 5, 5-, -20, 5-20
                          1-indexed, inclusive.
                          Examples: -n 10-20
                                    -n 5
                                    -n 5-
                                    -n -20
                                    -n 10-20,30-40
      --help              Print help
      --version           Print version
```

Single positional arg. `-n` accepts one or more comma-separated range specs.

## Architecture

Two files, two roles:

| Unit | Where | Role |
|------|-------|------|
| `Range` + `RangeSet` | `src/range.rs` | Pure: parse, query |
| `Cli` + `process` + `main` | `src/main.rs` | Impure: argv, IO, exit codes |

The split is the pure/impure boundary. `range.rs` has no IO and no `clap`; it can be unit-tested without any process or filesystem work. `main.rs` is the thin impure shell that wires clap, range parsing, and IO together.

`RangeSet` wraps `Vec<Range>` so `process` calls a single `contains(line_num)` and the inner representation can be swapped (e.g., a sorted `Vec` + binary search) without changing call sites.

## Data Types

```rust
// src/range.rs

/// 1-indexed, inclusive line range. `end = None` means "to EOF".
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Range {
    pub start: usize,
    pub end: Option<usize>,
}

/// One or more `Range`s. Answers `contains(line_num)` for a 1-indexed line.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct RangeSet(Vec<Range>);
```

```rust
// src/main.rs

#[derive(Parser)]
#[command(name = "rd", about = "Read files with optional line ranges")]
struct Cli {
    /// File to read. If omitted, read from stdin.
    file: Option<PathBuf>,

    /// Line ranges, 1-indexed inclusive. Comma-separated.
    #[arg(short = 'n', long = "lines", value_delimiter = ',')]
    lines: Vec<String>,
}
```

### Range parsing rules

| Input | Result |
|-------|--------|
| `"5"` | `Range { start: 5, end: Some(5) }` |
| `"5-"` | `Range { start: 5, end: None }` |
| `"-20"` | `Range { start: 1, end: Some(20) }` |
| `"5-20"` | `Range { start: 5, end: Some(20) }` |
| `""`, `"abc"`, `"-5-"` | `Err(String)` (malformed) |
| `"20-5"`, `"5-0"` | `Err(String)` (start > end) |
| `"0"`, `"0-5"` | `Err(String)` (line numbers are 1-indexed) |

`RangeSet::parse_many(&["10-20,30-40".into()])` splits on `,` first, then parses each piece. Empty pieces (`"10,,20"`) are errors.

`Range::contains(n)` is `n >= self.start && self.end.map_or(true, |e| n <= e)`.

## Data Flow

```text
Cli::parse()
   │
   ▼
RangeSet::parse_many(&cli.lines)
   │           │
   │           └─ Err → eprintln, exit 2
   ▼ Ok
match cli.file {
    Some(ref p) if p == &PathBuf::from("-") =>
        process(io::stdin().lock(), &ranges)
    Some(p) =>
        process(BufReader::new(File::open(p)?), &ranges)
    None =>
        process(io::stdin().lock(), &ranges)
}
                │           │
                │           └─ Err → eprintln, exit 1
                ▼ Ok
              exit 0
```

### `process<R: BufRead>(reader, ranges) -> io::Result<()>`

```rust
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
```

Single pass. `BufRead::lines()` strips the trailing `\n` or `\r\n`; we re-emit `\n` so output line endings are normalized regardless of input.

## Error Handling

| Failure | Exit | Stderr |
|---------|------|--------|
| Bad range string | 2 | `rd: invalid range '<input>': <reason>` |
| File open failure | 1 | `rd: <path>: <reason>` |
| IO during read/write | 1 | `rd: <source>: <reason>` |

Exit 2 distinguishes "you used me wrong" from "the data failed me." Matches the convention used by `grep`, `sed`, `awk`.

### Deliberate non-errors

- Range beyond file length → silent no-op (matches `sed`: `sed -n '99999p'` prints nothing on a short file)
- Empty file with ranges → no output, exit 0
- Stdin with no data → no output, exit 0

## Testing

### Unit tests in `src/range.rs`

`Range::parse`: all 10 cases from the parsing rules table above.

`Range::contains`:
- Bounded: `.contains(7) == true`; `.contains(4) == false`; `.contains(11) == false`
- Open-ended: `Range { 5, None }.contains(usize::MAX) == true`
- Open-start: `Range { 1, Some(20) }.contains(1) == true`; `.contains(0) == false`

`RangeSet::parse_many` + `contains`:
- `"10-20,30-40"` → contains 15 (true), 25 (false), 35 (true)
- Empty input `[]` → contains nothing

### Integration tests in `tests/cli.rs`

Uses `std::process::Command` against the built binary. No additional dev-deps.

| # | Command | Expect |
|---|---------|--------|
| 1 | `rd Cargo.toml` | stdout == file contents; exit 0 |
| 2 | `rd Cargo.toml -n 1-1` | stdout == first line; exit 0 |
| 3 | `rd Cargo.toml -n 1-` | stdout == full file; exit 0 |
| 4 | `rd Cargo.toml -n 9999-10000` | stdout empty; exit 0 |
| 5 | `printf 'a\nb\nc\n' \| rd -n 2` | stdout == "b\n"; exit 0 |
| 5b | `printf 'a\nb\nc\n' \| rd - -n 2` | stdout == "b\n"; exit 0 (explicit stdin) |
| 6 | `seq 1 10 \| rd -n 2-3,7` | stdout == "2\n3\n7\n"; exit 0 |
| 7 | `rd Cargo.toml -n abc` | stderr contains "invalid range"; exit 2 |
| 8 | `rd /no/such/file` | stderr contains the path; exit 1 |
| 9 | `rd < /dev/null` | stdout empty; exit 0 |

## Dependencies

```toml
[dependencies]
clap = { version = "4", features = ["derive"] }
```

One dep. `clap` with the `derive` feature. No other runtime deps.

## Out of Scope (YAGNI)

- Multiple file arguments
- Line numbers in output (`-N`)
- File headers between files
- Byte ranges, regex filtering
- Reverse ranges, step expressions (`2-10/2`)
- Glob expansion (`rd *.txt`)
- Configuration files, env vars

Each of these is a one-line `clap` field or a small range-parser extension away if/when needed.

## Files

```
Cargo.toml              # +clap derive
src/main.rs             # Cli, process, main
src/range.rs            # Range, RangeSet
tests/cli.rs            # integration tests
```

Four files total. No `lib.rs` — `rd` is a single binary.