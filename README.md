# Always Forward

A terminal-first goal alignment system that keeps you focused on what matters.

**Why Always Forward?** Most task managers let you create unlimited tasks and goals, leading to scattered focus and forgotten priorities. Always Forward enforces a disciplined structure: max 3 concurrent goals, mandatory success criteria, and immutable deadlines that keep you accountable to your original commitments.

## Features

- **3-tier alignment**: Goals → Milestones → Actions
- **Enforced constraints**: Max 3 active goals, required success criteria, date validation
- **Priority levels**: LOW, MEDIUM, HIGH for all work items
- **AI memory store**: Key/value memory with tags and recall search
- **Git-backed sync**: Automatic version control of your data
- **Offline-first**: All data stored locally in SQLite

## Installation

```bash
git clone <repo-url>
cd alwaysforward
cargo build --release
```

The binary will be at `target/release/alwaysforward`.

## Getting Started

### 1. Initialize

```bash
alwaysforward init
```

This creates the data directory at `~/.config/alwaysforward/` with a SQLite database and git repository.

### 2. Create Your First Goal

```bash
alwaysforward goals add \
  --title "Learn Rust" \
  --success-criteria "Build and ship a CLI tool" \
  --priority HIGH
```

### 3. Break It Down

```bash
# List goals to get the ID
alwaysforward goals list

# Add a milestone (14-28 day horizon)
alwaysforward milestones add \
  --goal-id <GOAL_ID> \
  --title "Complete Rust book" \
  --success-criteria "Finish all 20 chapters" \
  --priority MEDIUM

# Add an action (1-3 day horizon)
alwaysforward actions add \
  --goal-id <GOAL_ID> \
  --title "Read chapters 1-3" \
  --success-criteria "Complete exercises" \
  --priority HIGH
```

## Core Concepts

### The Three Tiers

| Type | Horizon | Requirements |
|------|---------|--------------|
| **Goals** | 3 months | Max 3 active, required success criteria, immutable due date |
| **Milestones** | 2-4 weeks | Linked to goal, required success criteria |
| **Actions** | 1-3 days | Linked to goal, optional milestone link |

### Supporting Lists

- **Burns** — Quick tasks that don't fit your goals (inbox zero, errands)
- **Ideas** — Capture future possibilities without commitment

### Priorities

All items (goals, milestones, actions, burns) support three priority levels:
- `HIGH` — Critical, blocking, or time-sensitive
- `MEDIUM` — Normal priority (default)
- `LOW` — Nice to have, not urgent

## Command Reference

### Goals

```bash
alwaysforward goals add --title "..." --success-criteria "..." [--priority LOW|MEDIUM|HIGH] [--due YYYY-MM-DD]
alwaysforward goals list
alwaysforward goals update --id <ID> [--title "..."] [--priority ...] [--status ...]
alwaysforward goals complete --id <ID>
alwaysforward goals delete --id <ID>
```

### Milestones

```bash
alwaysforward milestones add --goal-id <ID> --title "..." --success-criteria "..." [--priority ...] [--due YYYY-MM-DD]
alwaysforward milestones list
alwaysforward milestones update --id <ID> [options]
alwaysforward milestones complete --id <ID>
alwaysforward milestones delete --id <ID>
```

### Actions

```bash
alwaysforward actions add --goal-id <ID> --title "..." --success-criteria "..." [--milestone-id <ID>] [--priority ...]
alwaysforward actions list
alwaysforward actions update --id <ID> [options]
alwaysforward actions complete --id <ID>
alwaysforward actions delete --id <ID>
```

### Burns & Ideas

```bash
alwaysforward burns add --title "..." --success-criteria "..." [--priority ...]
alwaysforward burns list
alwaysforward ideas add --title "..."
alwaysforward ideas archive --id <ID>
```

### Settings

```bash
alwaysforward settings set --key <KEY> --value <VALUE> --type <string|bool|int>
alwaysforward settings list
alwaysforward settings delete --key <KEY>
```

### Memory

```bash
alwaysforward memory store --key <KEY> --content "..." [--tag <tag>]...
alwaysforward memory recall --query "..." [--tag <tag>] [--limit 10]
alwaysforward memory get --key <KEY>
alwaysforward memory list [--tag <tag>]
alwaysforward memory delete --key <KEY>
```

Memory conventions:
- Keys are free-form (recommended shape: `namespace.category.name`)
- Keep keys readable and stable for AI reuse
- Tags must be lowercase alphanumeric (`a-z0-9`) and 1-30 chars
- Recall search is case-insensitive on key/content, with optional tag filter

## Enforced Rules

These constraints help maintain focus and prevent scope creep:

| Rule | Why It Exists |
|------|---------------|
| Max 3 active goals | Forces prioritization |
| Required success criteria | Makes goals measurable |
| Goal due dates are immutable | Prevents moving the goalposts |
| Milestones: 14-28 days | Medium-term planning horizon |
| Actions: 1-3 days | Near-term execution focus |
| Burns: 0-3 days | Keep side tasks small |

## Data & Sync

### Where Data Lives

```
~/.config/alwaysforward/
├── alwaysforward.db    # SQLite database (primary source)
├── db.json             # Exported snapshot (git-tracked)
└── .git/               # Version history
```

Override the default location:
```bash
export ALWAYSFORWARD_HOME=/custom/path
```

### Manual Sync

Sync runs only when you call it explicitly:

1. `alwaysforward push`
   - Exports database to `db.json`
   - Commits changes when snapshot changed
   - Pushes to remote when upstream tracking exists
2. `alwaysforward pull`
   - Pulls with rebase
   - Imports `db.json` into SQLite
   - Rewrites `db.json` from merged DB state

If a sync conflict occurs, you'll see:
```
Sync conflict detected – manual merge required
```

Check for `db.json.conflict-*` files in your data directory and resolve manually.

## Status Values

**Goals**: `ACTIVE` → `COMPLETED` | `ABORTED` | `FAILED`

**Milestones/Actions/Burns**: `BACKLOG` → `IN_PROGRESS` → `COMPLETED` (or `ON_HOLD`, `BLOCKED`, `ABORTED`)

**Ideas**: `ACTIVE` | `ARCHIVED`

## Development

```bash
# Format code
cargo fmt

# Lint
cargo clippy

# Run tests
cargo test

# Run locally
cargo run -- <args>
```

## License

MIT
