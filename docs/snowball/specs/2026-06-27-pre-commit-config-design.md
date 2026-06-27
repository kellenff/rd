# Pre-commit configuration

**Date:** 2026-06-27
**Status:** Approved — pending implementation

## Purpose

Wire [pre-commit.com](https://pre-commit.com/) into the `rd` repo so every commit runs:

- `cargo fmt --check`
- `cargo clippy --all-targets --all-features -- -D warnings`
- `cargo test`
- markdownlint-cli2 on `.md` files
- The standard pre-commit-hooks (trailing whitespace, EOF newline, large files, merge markers, etc.)
- YAML syntax validation

## Surface

Two new tracked files at the repo root, plus a small addition to `README.md`:

| File | Status | Purpose |
|------|--------|---------|
| `.pre-commit-config.yaml` | new | Hook definitions |
| `.markdownlint.jsonc` | new | markdownlint-cli2 rule overrides |
| `README.md` | edit | Add a "Development" subsection documenting the install steps |

## Architecture

### Hook list

`repos:` block in `.pre-commit-config.yaml` defines three `repo:` entries:

1. **`local`** — three `language: system` hooks that shell out to the system `cargo`:
   - `cargo-fmt`: `cargo fmt --all -- --check`
   - `cargo-clippy`: `cargo clippy --all-targets --all-features -- -D warnings`
   - `cargo-test`: `cargo test`

   All three use `pass_filenames: false` (cargo operates on the whole crate, not per-file) and `types: [rust]` (skip when no Rust files are staged).

2. **`DavidAnson/markdownlint-cli2`** — one hook, `markdownlint-cli2`, runs on staged `.md` files.

3. **`pre-commit/pre-commit-hooks`** — eight hooks grouped under one repo, run on every commit regardless of file type:
   - `trailing-whitespace`
   - `end-of-file-fixer`
   - `check-added-large-files`
   - `check-merge-conflict`
   - `check-case-conflict`
   - `mixed-line-ending` with `args: [--fix=lf]`
   - `check-yaml`
   - `detect-private-key`

### Why three local hooks instead of one shell script

Each hook produces its own pass/fail line in pre-commit's output. If `cargo fmt` fails, the developer sees that one failure — they don't get a wall of test output to scroll past before finding the real issue. The three separate cargo invocations are absorbed by cargo's incremental build cache.

## Configuration

### `.pre-commit-config.yaml`

```yaml
# See https://pre-commit.com for usage and config reference
repos:
  # ---- Rust toolchain ----
  - repo: local
    hooks:
      - id: cargo-fmt
        name: cargo fmt --check
        entry: cargo fmt --all -- --check
        language: system
        pass_filenames: false
        types: [rust]

      - id: cargo-clippy
        name: cargo clippy
        entry: cargo clippy --all-targets --all-features -- -D warnings
        language: system
        pass_filenames: false
        types: [rust]

      - id: cargo-test
        name: cargo test
        entry: cargo test
        language: system
        pass_filenames: false
        types: [rust]

  # ---- Markdown ----
  - repo: https://github.com/DavidAnson/markdownlint-cli2
    rev: <pin at install time>
    hooks:
      - id: markdownlint-cli2

  # ---- Standard pre-commit-hooks ----
  - repo: https://github.com/pre-commit/pre-commit-hooks
    rev: <pin at install time>
    hooks:
      - id: trailing-whitespace
      - id: end-of-file-fixer
      - id: check-added-large-files
      - id: check-merge-conflict
      - id: check-case-conflict
      - id: mixed-line-ending
        args: [--fix=lf]
      - id: check-yaml
      - id: detect-private-key
```

`<pin at install time>` placeholders are filled with the latest stable tag at implementation time (markdownlint-cli2 ~v0.18+; pre-commit-hooks v5+).

### `.markdownlint.jsonc`

```jsonc
{
  // Start from the sensible-default rule set
  "default": true,

  // Relax rules that fight typical docs prose
  "MD013": false,  // line length — long URLs and tables shouldn't wrap
  "MD041": false   // first line top-level heading — front matter often sits there
}
```

MD033 (no inline HTML) stays enabled. The rule excludes HTML inside fenced code blocks, indented code blocks, and inline code spans — only HTML rendered as actual markdown content is flagged. If a future need arises to allow a specific inline HTML element (e.g. `<details>` for callouts), add it via `allowed_elements` rather than disabling the rule.

## Installation

Documented in the README "Development" section:

```
pipx install pre-commit
pre-commit install
```

`pipx` is recommended because it isolates the tool from system Python. Alternatives: `brew install pre-commit` (macOS) and `pip install --user pre-commit`.

`pre-commit install` is run once per fresh clone. It writes `.git/hooks/pre-commit`. The hook config itself is versioned, so subsequent clones get the same behavior.

Run all hooks on demand (against the whole tree, not just staged files) with `pre-commit run --all-files`. This is also the command CI would invoke.

The `pre-commit` tool is treated as a developer-machine dependency, like `cargo` or `rustup`. If a developer skips the install, git commits proceed with no checks. The README documents the install; we do not auto-install or fall back to a hand-written `.githooks/` path.

## Bypass policy

`git commit --no-verify` skips all pre-commit hooks. This is git's built-in behavior; pre-commit.com cannot disable it.

Policy:

- `--no-verify` is allowed.
- Use for WIP commits, fix-ups that will be squashed, and emergencies.
- Do not use to land a commit that fails `cargo fmt` or `cargo test` — fix the underlying issue.
- Not enforced programmatically; trust the developer and PR review.

## Edge cases

| Case | Behavior |
|------|----------|
| Developer hasn't run `pre-commit install` | Commits proceed with no checks. README documents the install. |
| `cargo` missing from PATH | `cargo-fmt` / `cargo-clippy` / `cargo-test` fail with `cargo: command not found`. pre-commit exits non-zero, commit is blocked. Error is self-explanatory. |
| Large binary accidentally staged | `check-added-large-files` (default 500KB threshold) blocks the commit. Tunable via `args: [--maxkb=1024]` if needed. |
| Stale hook environments | `pre-commit` auto-detects a new `rev:` in the config on next run and re-clones. |
| Mixed line endings in a Windows checkout | `mixed-line-ending` with `--fix=lf` normalizes on commit. |
| Merge markers in a file | `check-merge-conflict` blocks the commit. |
| Markdown with HTML inside a code block | Passes — MD033 excludes code-block content by design. |
| CI | Not in scope here, but `pre-commit run --all-files` is the same command CI would run. Future CI work reuses the hook list. |

## What we are explicitly NOT doing

- **No custom `.githooks/` fallback path.** If `pre-commit` isn't installed, no checks run. (We chose "document, don't auto-install.")
- **No CI configuration.** Separate decision. The hook list is designed to be reusable when CI is added.
- **No hook timeouts.** `cargo test` on `rd` is fast enough that hangs aren't a realistic concern. Add a timeout only if it bites.
- **No `pre-commit autoupdate` automation.** Version bumps happen when a developer chooses to update a `rev:`.
- **No `allowed_elements` for markdownlint yet.** YAGNI — add when a real need arises, not pre-emptively.