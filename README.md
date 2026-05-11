# Always Forward

A personal, terminal-first goal alignment CLI.

Always Forward stores your planning data in SQLite and mirrors it to a git-tracked `db.json` file so your state can be shared across machines.

## Core model

The system enforces a 3-tier structure:

- Goals (long horizon, top-level)
- Milestones (linked to goals)
- Actions (linked to goals, optional milestone link)

Supporting lists:

- Burns (quick one-off tasks, not linked)
- Ideas (future possibilities, `ACTIVE` / `ARCHIVED`)

## Rule set enforced by the CLI

- Max 3 concurrent `ACTIVE` goals.
- Goal success criteria is required.
- Goal due date defaults to `today + 90 days`.
- Goal due date cannot be changed after creation.
- Milestone due date defaults to `today + 14 days`, must stay in `14..=28` days.
- Action due date defaults to `today + 3 days`, must stay in `1..=3` days.
- Burn due date defaults to `today + 1 day`, must stay in `0..=3` days.
- Completion is always manual.

Dates are provided in `YYYY-MM-DD`.

## Tech stack

- Rust (edition 2024)
- `clap` for CLI parsing
- `sqlx` + SQLite for persistence
- `tokio` async runtime
- `serde`/`serde_json` for `db.json` export
- `ulid` for ids

## Project layout

- `src/main.rs` - CLI command routing
- `src/schema.rs` - table definitions and constraints
- `src/models/` - CRUD and business rules per entity
- `src/sync.rs` - JSON export + git sync worker
- `tests/` - CLI integration tests and rule coverage
- `docs/PROJECT.md` - product and behavior specification

## Configuration and data directory

By default the app stores data in:

`$HOME/.config/alwaysforward/`

Override with:

`ALWAYSFORWARD_HOME=/custom/path`

Directory contents:

- `alwaysforward.db` - SQLite database
- `db.json` - exported snapshot used for git sync
- `.git/` - local git repository
- `.gitignore`

## Quick start

Build:

```bash
cargo build
```

Initialize storage:

```bash
cargo run -- init
```

Create a goal:

```bash
cargo run -- goals add \
  --title "Ship CLI v1" \
  --success-criteria "All acceptance tests pass"
```

List goals:

```bash
cargo run -- goals list
```

Create a milestone:

```bash
cargo run -- milestones add \
  --goal-id <GOAL_ID> \
  --title "Stabilize core flows" \
  --success-criteria "CRUD and sync paths verified"
```

Create an action:

```bash
cargo run -- actions add \
  --goal-id <GOAL_ID> \
  --milestone-id <MILESTONE_ID> \
  --title "Write integration tests" \
  --success-criteria "All tests green"
```

Create a burn item:

```bash
cargo run -- burns add --title "Refactor helper functions"
```

Capture an idea:

```bash
cargo run -- ideas add --title "Add TUI mode"
```

Set a setting:

```bash
cargo run -- settings set --key editor --value nvim --type string
```

## Command groups

- `alwaysforward init`
- `alwaysforward sync-worker`
- `alwaysforward goals <add|update|complete|delete|list>`
- `alwaysforward milestones <add|update|complete|delete|list>`
- `alwaysforward actions <add|update|complete|delete|list>`
- `alwaysforward burns <add|update|complete|delete|list>`
- `alwaysforward ideas <add|update|archive|delete|list>`
- `alwaysforward settings <set|delete|list>`

Use `--help` at any level for full flag details.

## Sync behavior

For mutating commands, the CLI spawns a detached background worker that:

1. Exports database tables to `db.json` (atomic rename).
2. Checks git status in the config directory.
3. If dirty, runs:
   - `git add db.json`
   - `git commit --no-verify -m "sync"`
   - `git pull --rebase`
   - `git push`

On rebase conflict, the worker writes `db.json.conflict-<ulid>`. On the next run, the CLI prints:

`Sync conflict detected – manual merge required`

## Development

Run quality checks:

```bash
cargo fmt
cargo clippy
cargo test
```

## Status values

- Goal status: `ACTIVE`, `ABORTED`, `FAILED`, `COMPLETED`
- Task status (milestones/actions/burns): `BACKLOG`, `IN_PROGRESS`, `ON_HOLD`, `BLOCKED`, `ABORTED`, `COMPLETED`
- Idea status: `ACTIVE`, `ARCHIVED`
