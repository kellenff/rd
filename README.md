# rd

Read files with optional line ranges. A `sed -n` / `head` replacement.

## Usage

`rd [OPTIONS] [FILE]`. Run `rd --help` for the full option list.

## Development

This repo uses [pre-commit.com](https://pre-commit.com/) to run `cargo fmt --check`, `cargo clippy`, `cargo test`, markdownlint-cli2, and the standard pre-commit-hooks on every commit.

### Install

```bash
pipx install pre-commit
pre-commit install
```

`pipx` is recommended because it isolates the tool from system Python. Alternatives: `brew install pre-commit` (macOS) or `pip install --user pre-commit`.

### Run hooks on demand

```bash
pre-commit run --all-files
```

This is also the command CI would invoke.
