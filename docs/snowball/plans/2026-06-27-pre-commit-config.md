# Pre-commit Configuration Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use snowball:subagent-driven-development (recommended) or snowball:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** Wire pre-commit.com into the `rd` repo so every commit runs cargo fmt/clippy/test, markdownlint-cli2, and the standard pre-commit-hooks.

**Architecture:** Two new tracked config files (`.pre-commit-config.yaml`, `.markdownlint.jsonc`), one new tracked doc (`README.md` — did not exist), and minimal fixups to existing `.md` files so they pass markdownlint. Six hook families: 3 cargo (local), 1 markdown (community), 8 standard pre-commit-hooks (community).

**Tech Stack:** pre-commit.com 4.6+ (Python), markdownlint-cli2 v0.22+ (Node), cargo (Rust toolchain), git.

---

## File Structure

| File | Status | Purpose |
| ------ | -------- | --------- |
| `docs/snowball/specs/2026-06-27-rd-cli-design.md` | edit | Add blank lines around code fences/lists; add languages to fenced blocks; pad compact tables with spaces; add trailing newline if missing. |
| `docs/snowball/plans/2026-06-27-rd-cli.md` | edit | Same fixes as above. Also escape `<RANGES>` inline-HTML-flag as `` `<RANGES>` ``. |
| `docs/snowball/specs/2026-06-27-pre-commit-config-design.md` | edit | Add trailing newline (likely the only issue — file is recent). |
| `.markdownlint.jsonc` | new | markdownlint-cli2 config: disable MD013 (line length) and MD041 (front-matter heading). |
| `.pre-commit-config.yaml` | new | Hook definitions for cargo-fmt, cargo-clippy, cargo-test, markdownlint-cli2, and 8 standard pre-commit-hooks. |
| `README.md` | new | Top-level project README with a "Development" section documenting pre-commit install. |

---

## Task 1: Audit existing markdown files and produce a fix list

**Files:** none (read-only audit)

- [ ] **Step 1: Run markdownlint against all tracked `.md` files and capture violations**

Run from repo root:

```bash
markdownlint-cli2 $(git ls-files '*.md')
```

Expected: a list of violations across the three docs (`2026-06-27-rd-cli-design.md`, `2026-06-27-pre-commit-config-design.md`, `2026-06-27-rd-cli.md`). Capture the full output to a scratch file:

```bash
markdownlint-cli2 $(git ls-files '*.md') > /tmp/mdl-violations.txt 2>&1
```

- [ ] **Step 2: Group violations by rule and by file**

```bash
grep -oE 'MD[0-9]+/[a-z-]+' /tmp/mdl-violations.txt | sort | uniq -c | sort -rn
grep -E '^[^:]+\.md:[0-9]+' /tmp/mdl-violations.txt | awk -F: '{print $1}' | sort | uniq -c | sort -rn
```

Expected: counts per rule (MD031, MD032, MD040, MD047, MD060, MD033 are likely) and counts per file. This tells you the scale of fix work.

- [ ] **Step 3: Categorize each violation type and pick a fix pattern**

For each unique rule, write the fix pattern to `/tmp/mdl-fixes.md`:

| Rule | Fix |
| ------ | ----- |
| MD031 (blanks-around-fences) | Insert a blank line immediately before and after every ` ``` ` fence. |
| MD032 (blanks-around-lists) | Insert a blank line immediately before and after every list. |
| MD033 (no-inline-html) | Wrap the offending element in backticks to render it as inline code (e.g. `<RANGES>` → `` `<RANGES>` ``). |
| MD040 (fenced-code-language) | Add a language identifier to each bare fence (` ``` ` → ` ```text ` for prose, ` ```rust ` for Rust, etc.). |
| MD047 (single-trailing-newline) | Append a single `\n` to the end of the file. |
| MD060 (table-column-style) | Add a single space on each side of every `\|` inside markdown tables. |

(If other rules surface, append them.)

- [ ] **Step 4: Commit the audit notes (no other changes in this commit)**

```bash
git add /tmp/mdl-violations.txt /tmp/mdl-fixes.md
git commit -m "docs: markdownlint audit notes for pre-commit migration"
```

If the audit files are intentionally ephemeral, omit this commit and proceed.

---

## Task 2: Fix existing markdown files to comply with markdownlint defaults

**Files:**

- Modify: `docs/snowball/specs/2026-06-27-rd-cli-design.md`
- Modify: `docs/snowball/plans/2026-06-27-rd-cli.md`
- Modify: `docs/snowball/specs/2026-06-27-pre-commit-config-design.md`

- [ ] **Step 1: Apply fix patterns from Task 1 to each file**

For each violation group identified in Task 1, edit the affected file to apply the fix pattern. Use the `mcp__idea__replace_text_in_file` tool (or your editor's find-and-replace) for each fix.

Common bulk patterns (use with care; preview before applying):

```bash
# MD031/MD032: insert blank line before a list or fence preceded by prose
# Manual edit per occurrence — there is no safe regex for prose boundaries.

# MD040: add `text` to bare fences
# Manual edit per occurrence — pick the right language per block.

# MD047: ensure final line ends with \n
# Append a newline if missing:
for f in docs/snowball/specs/2026-06-27-rd-cli-design.md \
         docs/snowball/plans/2026-06-27-rd-cli.md \
         docs/snowball/specs/2026-06-27-pre-commit-config-design.md; do
  [ -n "$(tail -c 1 "$f")" ] && printf '\n' >> "$f"
done
```

- [ ] **Step 2: Handle the `<RANGES>` inline-HTML case in `2026-06-27-rd-cli.md:497`**

Open `docs/snowball/plans/2026-06-27-rd-cli.md` and locate line 497 (or whatever line MD033 reports). Change:

```markdown
-n, --lines <RANGES>
```

to:

```markdown
-n, --lines `<RANGES>`
```

- [ ] **Step 3: Run markdownlint again and confirm the existing-docs pass under our future config**

Before adding the config file, run markdownlint with only `--strict` defaults (no overrides):

```bash
markdownlint-cli2 $(git ls-files '*.md')
```

Expected: zero violations. If any remain, repeat the relevant fix and re-run. Do not proceed until the docs are clean.

- [ ] **Step 4: Commit the doc fixes**

```bash
git add docs/snowball/specs/2026-06-27-rd-cli-design.md \
        docs/snowball/plans/2026-06-27-rd-cli.md \
        docs/snowball/specs/2026-06-27-pre-commit-config-design.md
git commit -m "docs: fix markdownlint violations in existing spec/plan files"
```

---

## Task 3: Create `.markdownlint.jsonc` with the spec-approved overrides

**Files:**

- Create: `.markdownlint.jsonc`

- [ ] **Step 1: Write the config**

Create `.markdownlint.jsonc` at the repo root with the following content (the two disabled rules come from the spec):

```jsonc
{
  // Start from the sensible-default rule set
  "default": true,

  // Relax rules that fight typical docs prose
  "MD013": false,  // line length — long URLs and tables shouldn't wrap
  "MD041": false   // first line top-level heading — front matter often sits there
}
```

- [ ] **Step 2: Verify the config is valid JSONC**

```bash
# JSONC supports comments, so a strict JSON parser will fail.
# Use node/python or markdownlint-cli2 itself:
markdownlint-cli2 $(git ls-files '*.md')
```

Expected: exit 0, no violations.

- [ ] **Step 3: Commit**

```bash
git add .markdownlint.jsonc
git commit -m "chore: add markdownlint config (relax MD013, MD041)"
```

---

## Task 4: Create `.pre-commit-config.yaml`

**Files:**

- Create: `.pre-commit-config.yaml`

- [ ] **Step 1: Resolve latest stable upstream tags (if not already pinned)**

```bash
git ls-remote --tags --sort=-v:refname https://github.com/DavidAnson/markdownlint-cli2 | head -1
git ls-remote --tags --sort=-v:refname https://github.com/pre-commit/pre-commit-hooks | head -1
```

Expected (as of June 2026):

- markdownlint-cli2 → `refs/tags/v0.22.1`
- pre-commit-hooks → `refs/tags/v6.0.0`

Use the most recent stable tag. If a newer tag has shipped since this plan was written, prefer it.

- [ ] **Step 2: Write `.pre-commit-config.yaml`**

Create `.pre-commit-config.yaml` at the repo root:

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
    rev: v0.22.1
    hooks:
      - id: markdownlint-cli2

  # ---- Standard pre-commit-hooks ----
  - repo: https://github.com/pre-commit/pre-commit-hooks
    rev: v6.0.0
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

- [ ] **Step 3: Validate the config**

```bash
pre-commit validate-config .pre-commit-config.yaml
```

Expected: exit 0, no output.

If you have not run `pre-commit install` yet, you can still validate and run hooks on demand:

```bash
pre-commit validate-config
```

- [ ] **Step 4: Run all hooks against the current codebase**

```bash
pre-commit run --all-files
```

Expected: every hook passes. If `cargo clippy` or `cargo fmt` fails on the current source, that is a pre-existing issue in the code (not the config). Fix the source and re-run — do not weaken the config to accommodate.

- [ ] **Step 5: Commit**

```bash
git add .pre-commit-config.yaml
git commit -m "ci: add pre-commit config (cargo fmt/clippy/test, markdownlint, standard hooks)"
```

---

## Task 5: Create `README.md`

**Files:**

- Create: `README.md`

- [ ] **Step 1: Confirm no README exists**

```bash
[ -f README.md ] && echo "EXISTS" || echo "MISSING"
```

Expected: `MISSING`.

- [ ] **Step 2: Write a minimal `README.md`**

Create `README.md` at the repo root with this content:

- An H1 title `# rd`
- A short description: "Read files with optional line ranges. A `sed -n` / `head` replacement."
- A `## Usage` section that mentions `rd [OPTIONS] [FILE]` and points to `rd --help` for full options
- A `## Development` section that:
  - States the repo uses pre-commit.com
  - Lists what runs on every commit: `cargo fmt --check`, `cargo clippy`, `cargo test`, markdownlint-cli2, standard pre-commit-hooks
  - Includes a `### Install` subsection with `pipx install pre-commit` and `pre-commit install`
  - Mentions `pipx` is recommended for Python isolation; lists `brew install pre-commit` (macOS) and `pip install --user pre-commit` as alternatives
  - Includes a `### Run hooks on demand` subsection showing `pre-commit run --all-files` and noting it's also the command CI would invoke

- [ ] **Step 3: Verify the README lints cleanly**

```bash
markdownlint-cli2 README.md
```

Expected: exit 0. If MD040 fires on the ` ``` ` fences in the README, add a language (` ```text ` or ` ```bash `).

- [ ] **Step 4: Commit**

```bash
git add README.md
git commit -m "docs: add README with pre-commit install instructions"
```

---

## Task 6: Smoke test — verify hooks reject bad inputs

**Files:** none (verification only)

- [ ] **Step 1: Test trailing-whitespace hook**

```bash
# Create a scratch file with trailing whitespace, stage it
printf 'line with trailing space   \n' > /tmp/ws-test.md
git add /tmp/ws-test.md  # Note: outside-repo file; pre-commit filters by tracked/staged
```

Better: use a tracked file. Append trailing whitespace to `README.md` in a throwaway way, stage, then run the hook only:

```bash
# Add trailing whitespace to a tracked file
printf '\n# trailing-space-test  \n' >> README.md
git add README.md
pre-commit run trailing-whitespace -- README.md
```

Expected: the `trailing-whitespace` hook fails with a clear error pointing at the new line.

- [ ] **Step 2: Revert the test edit**

```bash
git restore --staged README.md
git checkout -- README.md
```

- [ ] **Step 3: Test cargo-fmt hook**

```bash
# Insert a fmt violation into src/main.rs
echo "// unformatted    " >> src/main.rs
git add src/main.rs
pre-commit run cargo-fmt -- src/main.rs
```

Expected: the `cargo-fmt` hook fails, reporting the formatting drift.

- [ ] **Step 4: Revert the test edit**

```bash
git restore --staged src/main.rs
git checkout -- src/main.rs
cargo fmt  # belt-and-suspenders, in case the test edit left formatting drift
```

- [ ] **Step 5: Run the full hook suite one more time to confirm a clean baseline**

```bash
pre-commit run --all-files
```

Expected: every hook passes.

- [ ] **Step 6: Install the git hook (so future commits are protected)**

```bash
pre-commit install
```

Expected: `.git/hooks/pre-commit` is created. Verify:

```bash
ls -la .git/hooks/pre-commit
cat .git/hooks/pre-commit
```

Expected: a short shell script that calls `pre-commit`.

(No commit — this writes to `.git/hooks/`, which is not tracked.)

---

## Task 7: Commit the running configuration to git

**Files:** none (the install in Task 6 step 6 is local-only; this task records the work that was done)

- [ ] **Step 1: Verify the working tree is clean**

```bash
git status
```

Expected: only the files committed in Tasks 1–5 should be present. No uncommitted `.git/hooks/pre-commit` (that's gitignored/internal).

- [ ] **Step 2: Tag the milestone (optional)**

```bash
git log --oneline -10
```

Verify the chain of commits produced by Tasks 1–5 reads coherently:

1. `docs: markdownlint audit notes for pre-commit migration` (Task 1, if you kept it)
2. `docs: fix markdownlint violations in existing spec/plan files` (Task 2)
3. `chore: add markdownlint config (relax MD013, MD041)` (Task 3)
4. `ci: add pre-commit config ...` (Task 4)
5. `docs: add README with pre-commit install instructions` (Task 5)

No further commit is required. The plan is complete.
