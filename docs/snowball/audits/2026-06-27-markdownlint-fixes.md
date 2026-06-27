# Markdownlint Audit — Fix Patterns

**Date:** 2026-06-27
**Source:** `/tmp/mdl-violations.txt` (output of `markdownlint-cli2 $(git ls-files '*.md')`)
**Total violations:** 190 across 8 files

## Summary by rule

| Rule | Count | Files affected |
|------|-------|----------------|
| MD013/line-length | 100 | pre-commit-config.md, rd-cli.md, pre-commit-config-design.md, rd-cli-design.md |
| MD060/table-column-style | 48 | pre-commit-config.md, rd-cli.md, pre-commit-config-design.md, rd-cli-design.md |
| MD032/blanks-around-lists | 16 | pre-commit-config.md, rd-cli.md, pre-commit-config-design.md, rd-cli-design.md |
| MD031/blanks-around-fences | 12 | pre-commit-config.md, rd-cli.md, pre-commit-config-design.md, rd-cli-design.md |
| MD040/fenced-code-language | 6 | pre-commit-config.md, pre-commit-config-design.md, rd-cli-design.md |
| MD025/single-title | 4 | 4x `*free-text-operator-approval*.md` (line 19) |
| MD047/single-trailing-newline | 3 | rd-cli.md, pre-commit-config-design.md, rd-cli-design.md |
| MD033/no-inline-html | 1 | rd-cli.md (line 497) |

## Summary by file

| File | Count |
|------|-------|
| `docs/snowball/plans/2026-06-27-pre-commit-config.md` | 61 |
| `docs/snowball/plans/2026-06-27-rd-cli.md` | 46 |
| `docs/snowball/specs/2026-06-27-pre-commit-config-design.md` | 39 |
| `docs/snowball/specs/2026-06-27-rd-cli-design.md` | 36 |
| `docs/snowball/decisions/2026-06-27T1807-free-text-operator-approval.md` | 2 |
| `docs/snowball/decisions/2026-06-27T1759-free-text-operator-approval.md` | 2 |
| `docs/snowball/decisions/2026-06-27T1759-free-text-operator-approval-03hw.md` | 2 |
| `docs/snowball/decisions/2026-06-27T1755-free-text-operator-approval.md` | 2 |

> **Note:** the task description listed only 3 files, but `git ls-files '*.md'`
> returns 8 (4 decision MADRs in addition to the 3 plans/specs). All 8 are
> included in the audit since the task says "all tracked `.md` files".

## Fix patterns (per rule)

| Rule | Fix |
|------|-----|
| MD013 (line-length) | Default cap is 80. Wrap long lines at a natural break (end of sentence / list-item label). For tables and code blocks that cannot wrap, set `MD013/code_blocks: false` and `MD013/tables: false` in `.markdownlint.jsonc`; for the remaining long lines, wrap to ≤80 cols. |
| MD031 (blanks-around-fences) | Insert a blank line immediately before and after every ```` ``` ```` fence. |
| MD032 (blanks-around-lists) | Insert a blank line immediately before and after every list (ordered or unordered). |
| MD033 (no-inline-html) | Wrap the offending element in backticks to render it as inline code (e.g. `<RANGES>` → `` `<RANGES>` ``). |
| MD040 (fenced-code-language) | Add a language identifier to each bare fence (`` ``` `` → `` ```text `` for prose, `` ```rust `` for Rust, `` ```bash `` for shell, `` ```toml `` for TOML, etc.). |
| MD047 (single-trailing-newline) | Append a single `\n` to the end of the file. |
| MD060 (table-column-style) | Add a single space on each side of every `\|` inside markdown tables (`compact` style). |
| MD025 (single-title) | Promote the first H1 to the document title; demote the duplicate H1 at line 19 to H2 (`##`). |

## Suggested order for Task 2 (apply fixes)

1. MD047 / MD040 / MD033 — single-line, mechanical edits.
2. MD031 / MD032 — blank-line insertions around fences and lists.
3. MD060 — table column spacing.
4. MD025 — one heading demotion per file (4 files).
5. MD013 — manual wrapping last (most invasive, may need paragraph rewording).

## Carry-forward to Task 2 (config)

If a `MD013`/line-length rule is causing friction in code-block content (e.g.
file paths, shell commands), disable it for code blocks and tables via
`.markdownlint.jsonc`:

```jsonc
{
  "MD013": {
    "code_blocks": false,
    "tables": false
  }
}
```

This is the only place MD013 should be relaxed. All other rules stay enforced.
