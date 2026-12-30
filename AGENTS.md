# Horizon QoL — Project Rules

These rules apply to all work in `sssetheliss/horizon-qol`.

## Mandatory Development Workflow

For every code change, new feature, bugfix, documentation update, CI/tooling change, or repository configuration update, follow these four steps in order. (Pure read-only questions, research, or brainstorming that do not change the repository do not require an issue.)

### 1. Create a Properly Structured GitHub Issue First
Before implementing changes:
- Check existing open issues (`gh issue list`) to avoid duplicates; reuse an existing issue if the work is already tracked.
- Create an issue via `gh issue create` (or REST fallback `gh api -X POST repos/sssetheliss/horizon-qol/issues` if GraphQL writes are blocked) with:
  - A clear, concise title.
  - A structured body matching the templates in `.github/ISSUE_TEMPLATE/`:
    - **Summary / Context**: What is changing and why.
    - **Reproduction & Expected vs. Actual Behavior** (for bugs) or **Proposed Behavior & Config** (for features).
    - **Tasks / Acceptance Criteria**: GitHub Markdown task list (`- [ ] ...`).
    - **Technical Notes**: Affected files, settings/translation keys, or Horizon SDK impact.
  - **Labels**: Always apply at least one type label (`bug`, `enhancement`, `documentation`, `chore`, `refactor`, `ci`) plus area labels when relevant (`gameplay`, `config`, `horizon-sdk`). Create a new label if none fits cleanly.
  - **Milestones (when needed)**: Assign an existing milestone (or create one) when the work targets a planned release (e.g., `v0.2.0`) or multi-issue initiative. Leave unset for unscheduled standalone tasks.
  - **Assignee**: Assign `@me` when starting work immediately.

### 2. Use Useful GitHub Features
Actively leverage GitHub features wherever they improve clarity, tracking, and quality:
- **Issue & PR Task Lists** (`- [ ]`) to track progress on subtasks and verification checks.
- **Dedicated Branches** named `<type>/<issue-number>-<short-slug>` (for example, `feat/12-vein-miner`, `fix/15-leaf-decay-lag`, `docs/1-workflow-rules`, `chore/8-update-sdk`). Do not push directly to `main` unless explicitly asked.
- **Pull Requests** using `.github/pull_request_template.md`, linked to the issue with closing keywords (`Closes #<issue-number>` / `Fixes #<issue-number>`), carrying matching labels, assignee, and milestone (if any).
- **GitHub Actions CI** (`gh pr checks` / `gh run list`) to verify formatting, clippy, unit tests, and `.hmod` packaging before merging.
- **Comments & Cross-References** (`#<number>`) on issues/PRs to document design decisions, test results, blockers, or related work.
- **GitHub Releases** when shipping a versioned `.hmod` build (attaching `horizon_qol-<version>.hmod`).

### 3. Implement and Verify the Change
- Keep changes focused on the tracked issue; file a separate issue for unrelated improvements or bugs discovered along the way.
- When adding or changing settings or user-facing behavior, update `assets/horizon_qol/lang/en_us.json`, unit tests, and `README.md` as appropriate.
- Run applicable verification before committing:
  - Rust / mod code changes:
    - `cargo fmt -- --check`
    - `cargo clippy --all-targets -- -D warnings`
    - `cargo test`
    - `cargo horizon-mod build` and `cargo horizon-mod check target/horizon-mod/horizon_qol.hmod` (when `cargo-horizon-mod` and `.horizon/sdk/` are present)
  - Horizon SDK pin updates: `python3 tools/update_pin.py --check`
  - Docs / YAML / template changes: validate syntax and formatting.

### 4. Commit, Push, and Open a Pull Request on GitHub
- Create clean, atomic commits referencing the issue number (`#<issue-number>`).
- Push the branch to `origin` (`git push -u origin <branch>`).
- Open a Pull Request targeting `main` with `Closes #<issue-number>`, matching labels, and milestone if applicable.
- Check that CI triggered cleanly (`gh pr checks`) and report both the **Issue URL** and **Pull Request URL** back to the user. Leave the PR open for review unless explicitly asked to merge.

## Label Reference

| Category | Labels |
| :--- | :--- |
| **Type** | `bug`, `enhancement`, `documentation`, `chore`, `refactor`, `ci` |
| **Area** | `gameplay`, `config`, `horizon-sdk` |
| **Triage** | `good first issue`, `help wanted`, `question`, `duplicate`, `invalid`, `wontfix` |
