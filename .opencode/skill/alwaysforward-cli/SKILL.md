---
name: alwaysforward-cli
description: Operate the Always Forward goal-setting CLI for planning workflows, rule-compliant item creation, updates, completion, deletion, timeblock scheduling, memory/settings management, and sync troubleshooting. Use when a user asks to manage goals, milestones, actions, burns, ideas, timeblocks, memory, or settings through command-line actions, validate constraints, interpret CLI failures, or repair local data/sync state.
---

# Always Forward CLI Skill

Use this skill to execute user requests against the `alwaysforward` CLI safely and consistently.

## Quick Start

```bash
# Run directly
alwaysforward <group> <action> ...

# In development
cargo run -- <args>

# Initialize before first use
alwaysforward init
```

## References

- [Commands](references/commands.md) — CLI syntax and examples
- [Rules](references/rules.md) — Enforced constraints and validations

## Operational Workflow

1. Run `list` for the relevant group to see current state.
2. Extract the first column as `id` for follow-up actions.
3. Run add/update/complete/delete command.
4. Re-run `list` to verify state.
5. If mutation happened and cross-machine sync is desired, run `alwaysforward push`.

## Sync and Conflict Handling

- Sync exports SQLite into `db.json` and runs git operations in app config directory.
- If CLI prints `Sync conflict detected – manual merge required`, inspect conflict markers named `db.json.conflict-<ulid>` in app home.
- Do not auto-resolve merge conflicts; report and guide manual merge.

## Troubleshooting

| Issue | Fix |
|-------|-----|
| Input validation error | Check [rules.md](references/rules.md) for constraint violations |
| `unexpected argument` on title text | Use `--title "..."`; add commands do not accept positional titles |
| `unexpected argument '000 ...'` with dollar amounts | Shell expanded `$...`; use single quotes around title or escape `$` as `\$` |
| Priority rejected | Use uppercase `LOW`, `MEDIUM`, or `HIGH` |
| Goals/milestones/actions/burns add rejected despite description | Include required `--success-criteria` |
| Timeblock rejected for bad relation type | `--entity-type` must be one of `GOAL`, `MILESTONE`, `ACTION`, `BURN`, `IDEA` |
| Timeblock rejected for bad time range | Ensure `--end-time` is after `--start-time` (`HH:MM`) |
| Timeblock billable rate rejected | `--billable-rate` requires `--is-billable` |
| Unknown IDs | Run `list` and map IDs from tab-separated output |
| Missing layout | Run `alwaysforward init` |
| Isolated testing | Set `ALWAYSFORWARD_HOME=<path>` |
| Memory tag rejected | Tag must be lowercase alphanumeric, length `1..=30` |

## Safety

- Prefer explicit user intent before destructive actions (`delete`).
- Favor status transitions (`complete`, `archive`, `update --status`) when user intent is to preserve history.
- For memory keys, prefer stable and readable names (for example `user.preferences.editor`) so AI can reliably reuse them.
