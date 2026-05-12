# CLI Commands

Run commands as `alwaysforward <group> <action> ...`.  
In development: `cargo run -- <args>`.

## Parsing Gotchas (Important)

- `add` commands do not accept positional titles. Always pass `--title "..."`.
- For all `add` commands (`goals`, `milestones`, `actions`, `burns`, `ideas`), `--success-criteria` is required.
- `--description` is optional context and does not replace success criteria.
- Priorities are uppercase only: `LOW`, `MEDIUM`, `HIGH`.
- If your title contains `$`, quote safely with single quotes (`'...'`) or escape (`\$`) to avoid shell expansion.

```bash
# Wrong: positional title
alwaysforward goals add "Monthly Income Goal" --priority MEDIUM

# Correct
alwaysforward goals add \
  --title "Monthly Income Goal" \
  --success-criteria "Earn at least $3000 in one month for 2 consecutive months" \
  --priority HIGH

# Safer when title includes a dollar sign
alwaysforward goals add \
  --title '$3000 monthly income goal' \
  --success-criteria "First month with >= $3000 income" \
  --priority HIGH
```

## Groups

| Group | Actions |
|-------|---------|
| `goals` | `add`, `update`, `complete`, `delete`, `list` |
| `milestones` | `add`, `update`, `complete`, `delete`, `list` |
| `actions` | `add`, `update`, `complete`, `delete`, `list` |
| `burns` | `add`, `update`, `complete`, `delete`, `list` |
| `ideas` | `add`, `update`, `archive`, `delete`, `list` |
| `memory` | `store`, `recall`, `get`, `list`, `delete` |
| `settings` | `set`, `delete`, `list` |
| `sync-worker` | (runs background sync) |

## Add Commands

```bash
# Goal
alwaysforward goals add \
  --title "Ship v1" \
  --success-criteria "All acceptance tests pass" \
  --priority HIGH

# Milestone (requires --goal-id)
alwaysforward milestones add \
  --goal-id <GOAL_ID> \
  --title "Stabilize scope" \
  --success-criteria "MVP checklist complete" \
  --priority MEDIUM

# Action (requires --goal-id, optional --milestone-id)
alwaysforward actions add \
  --goal-id <GOAL_ID> \
  --milestone-id <MILESTONE_ID> \
  --title "Write integration tests" \
  --success-criteria "All tests green" \
  --priority LOW

# Burn (standalone urgent task)
alwaysforward burns add --title "Inbox zero" --success-criteria "All inboxes at zero" --priority MEDIUM

# Idea (uncommitted thought)
alwaysforward ideas add --title "Explore WebAssembly backend" --success-criteria "Document feasibility and risks"

# Memory (AI-readable context)
alwaysforward memory store \
  --key "user.preferences.editor" \
  --content "Prefers VS Code for Rust" \
  --tag preference \
  --tag dev
```

## Memory Commands

```bash
alwaysforward memory recall --query "editor" --limit 10
alwaysforward memory recall --query "rust" --tag dev
alwaysforward memory get --key "user.preferences.editor"
alwaysforward memory list
alwaysforward memory list --tag preference
alwaysforward memory delete --key "user.preferences.editor"
```

## Update Commands

```bash
alwaysforward goals update --id <ID> --priority HIGH
alwaysforward milestones update --id <ID> --priority LOW
alwaysforward actions update --id <ID> --priority MEDIUM
alwaysforward burns update --id <ID> --priority HIGH
alwaysforward ideas update --id <ID> --description "..."
```

## Status Transitions

```bash
alwaysforward goals complete --id <ID>
alwaysforward milestones complete --id <ID>
alwaysforward actions complete --id <ID>
alwaysforward burns complete --id <ID>
alwaysforward ideas archive --id <ID>
```

## List Commands

```bash
alwaysforward goals list
alwaysforward milestones list
alwaysforward actions list
alwaysforward burns list
alwaysforward ideas list
alwaysforward memory list
```

## Delete Commands

```bash
alwaysforward goals delete --id <ID>
alwaysforward milestones delete --id <ID>
alwaysforward actions delete --id <ID>
alwaysforward burns delete --id <ID>
alwaysforward ideas delete --id <ID>
alwaysforward memory delete --key <KEY>
```
