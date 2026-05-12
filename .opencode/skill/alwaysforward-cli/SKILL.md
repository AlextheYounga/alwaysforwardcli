---
name: alwaysforward-cli
description: Operate the Always Forward goal-setting CLI for planning workflows, rule-compliant item creation, updates, completion, deletion, settings management, and sync troubleshooting. Use when a user asks to manage goals, milestones, actions, burns, ideas, or settings through command-line actions, validate constraints, interpret CLI failures, or repair local data/sync state.
---

# Always Forward CLI Skill

Use this skill to execute user requests against the `alwaysforward` CLI safely and consistently.

## Use the CLI directly

- Run commands as `alwaysforward <group> <action> ...`.
- If the binary is not on PATH in development, run `cargo run -- <args>`.
- Initialize storage before first use: `alwaysforward init`.

## Command map

- `goals add|update|complete|delete|list`
- `milestones add|update|complete|delete|list`
- `actions add|update|complete|delete|list`
- `burns add|update|complete|delete|list`
- `ideas add|update|archive|delete|list`
- `settings set|delete|list`
- `sync-worker`

## Enforced model rules

Apply these rules when constructing commands and when explaining failures:

- Keep at most 3 `ACTIVE` goals.
- Require `--success-criteria` for goals, milestones, and actions.
- Treat goal due date as immutable after creation.
- Use date format `YYYY-MM-DD`.
- Keep due ranges:
  - goals: `0..=90` days from today (default `+90`)
  - milestones: `14..=28` days (default `+14`)
  - actions: `1..=3` days (default `+3`)
  - burns: `0..=3` days (default `+1`)
- Use priorities `LOW|MEDIUM|HIGH` (default `MEDIUM`) for goals, milestones, actions, and burns.
- Require `goal_id` for milestones and actions.
- Treat `milestone_id` for actions as optional.

## High-confidence command patterns

Create a goal:

```bash
alwaysforward goals add \
  --title "Ship v1" \
  --success-criteria "All acceptance tests pass" \
  --priority HIGH
```

Create a milestone:

```bash
alwaysforward milestones add \
  --goal-id <GOAL_ID> \
  --title "Stabilize scope" \
  --success-criteria "MVP checklist complete" \
  --priority MEDIUM
```

Create an action:

```bash
alwaysforward actions add \
  --goal-id <GOAL_ID> \
  --milestone-id <MILESTONE_ID> \
  --title "Write integration tests" \
  --success-criteria "All tests green" \
  --priority LOW
```

Create a burn:

```bash
alwaysforward burns add --title "Inbox zero" --priority MEDIUM
```

Update priority:

```bash
alwaysforward goals update --id <ID> --priority HIGH
alwaysforward milestones update --id <ID> --priority LOW
alwaysforward actions update --id <ID> --priority MEDIUM
alwaysforward burns update --id <ID> --priority HIGH
```

## Operational workflow

1. Run `list` for the relevant group.
2. Extract the first column as `id` for follow-up actions.
3. Run add/update/complete/delete command.
4. Re-run `list` to verify state.
5. If mutation happened, expect background sync worker spawn.

## Sync and conflict handling

- Expect sync to export SQLite into `db.json` and run git operations in app config directory.
- If CLI prints `Sync conflict detected – manual merge required`, inspect conflict markers named `db.json.conflict-<ulid>` in app home.
- Do not auto-resolve merge conflicts; report and guide manual merge.

## Troubleshooting guidance

- If command fails with input error, echo the violated rule and provide a corrected command.
- If IDs are unknown, run `list` and map IDs from tab-separated output.
- If app home must be isolated (tests/debug), set `ALWAYSFORWARD_HOME=<path>`.
- If first run fails due to missing layout, run `alwaysforward init`.

## Safety and intent

- Prefer explicit user intent before destructive actions (`delete`).
- Favor status transitions (`complete`, `archive`, `update --status`) when user intent is to preserve history.
