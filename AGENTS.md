# AGENTS.md

Rules for coding agents working on syspad.

## Project

syspad is a notepad for system administrators.

## Repository layout

- `internal/`: private. Never commit, push or publish anything from it. It is listed in `.gitignore`.
- `internal/docs/`: specs, plans and design notes.
- `internal/responses/`: one report per task, written with the `kb4itdoc` and `nonia` skills.

## Git workflow

- Never work on `main` directly. Create a branch with a meaningful name, such as `feat/note-search` or `fix/save-crash`.
- You may commit and push your branches.
- Commit messages follow Conventional Commits: one short line, such as `feat: add note search`.

## Roles

- Tomás Vírseda: project lead. Sets goals, makes decisions, approves every commit.
- Claude: developer and technical writer. Proposes changes and shows the commit
  message before committing.

## Task reports

After each task, write a report in `internal/responses/`:

- Filename: `YYYYmmdd_hhmmss_<meaningful_title>.md`.
- Format: KB4IT Markdown, following the `kb4itdoc` skill.
- Author: Tomás Vírseda.

## KB4IT

syspad follows the techdoc theme of KB4IT: its properties, templates, Markdown and metadata rules. KB4IT decides.

- `tests/fixtures/kb4it/contract.json` is a copy of what KB4IT publishes. Never edit it.
- `src/contract.rs` tests syspad against it. A difference is a failing test.
- `scripts/update-contract.sh` refreshes the copy. Run it when KB4IT changes, then fix what fails.

## Writing rules

These apply to docs, reports, commit messages and code comments.

- Never use the em dash character. Use a comma, colon, period, or rewrite the sentence.
- Plain, direct, concise language. One idea per sentence.
- Code comments: one line, simple words. No decorative separator lines.
- Stay technically accurate and complete.
