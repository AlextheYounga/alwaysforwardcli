# Always Forward

## Description 
Always Forward is a personal, terminal-first goal and task alignment system.  
It enforces a strict 3-tier hierarchy (Goals → Milestones → Actions) plus lightweight supporting lists (Burn List, Ideas, and Timeblocks). All core work is stored in a local SQLite database that is automatically kept in sync via git.

## Methodology
We follow a strict 3-tier alignment system (the “rule of 3s”):
- at most 3 concurrent Goals (3-month horizon)
- each Goal broken into Milestones (2–4 weeks)
- each Milestone/Action broken into 1–3 day Actions

**Goal**: A goal is an objective with a 3-month timeframe. This due date can never be changed. This is a fixed point of reference to track through time. This is the longest-term goal I can have, and every other task-item is aimed in the direction of this goal. There can only be, at max, 3 simultaneous goals. A goal must have a measurable objective, true/false success criteria. 

**Milestone**: These are medium-term objectives associated with an existing goal, aimed at getting closer to that goal. These are more concrete stepping stones, and should have a minimum due-date of 2 weeks, but may also stretch upwards to 4 weeks. Every milestone must have an associated goal.

**Action**: An action can have anywhere from a 1-3 day due date. These must also be associated with a goal, but an associated milestone is not a hard requirement. 

### Rules
- All items must have a true/false success criteria.
- Milestones and actions are associated with goals.
- Goals are top-level.
- All three levels must have associated due-dates.
- No goal can ever have a longer due-date than 3 months. 
- Milestones have a range of 2-4 week due dates.
- Actions have a range of 1-3 day due date.
- Completion is always a manual process, goals do not autocomplete

### Burn List
A lightweight list for one-off, everyday tasks that do **not** need to be aligned with any Goal.  
Burn items are optional for true/false success criteria and have no mandatory due date.  
They intentionally have no `goal_id` or `milestone_id`.

### Ideas List
A simple capture list for future possibilities.  
Each idea has a title, optional description and target, plus an `ACTIVE`/`ARCHIVED` status.  
Ideas have no due date and are not linked to Goals.

### Timeblocks
A daily planning list for scheduled work windows.  
Each timeblock stores a date, start time, and end time, and can be linked polymorphically to an existing `GOAL`, `MILESTONE`, `ACTION`, `BURN`, or `IDEA` via `entity_type` + `entity_id`.  
Timeblocks support optional billing metadata with `is_billable` (default `false`) and optional `billable_rate`.

Timeblocks are shown with a vertical day schedule in CLI (`timeblocks show`) including a real-time `NOW` marker.

## Architecture
This is a personal, terminal-centric tool. The first implementation is a CLI (using `clap` + `console`).  
A full-screen TUI (`ratatui`) is planned as a second interface. All data lives in SQLite (`sqlx` with SQLite driver) and is kept in sync across machines via a git-backed `db.json` export.

- CLI using `clap` and `console`.
- TUI using `ratatui`.
- SQLite database with `sqlx` (SQLite driver) and async query execution.
- Data will be synced using `git`, which we may use `git2` to handle this programmatically. 
- All CRUD logic should be stored in a models/ folder with an individual model for each table.
- We want a dedicated `schema.rs` file to handle the db schema so we have a centralized location for db shape.

### Config Folder
- Located at `$HOME/.config/alwaysforward/`
- Folder is git-backed.

```alwaysforward/
├── alwaysforward.db # sqlite database
├── db.json # JSON-export of sqlite database, handled by sync worker, git-backed
├── .git # git repo tracking db.json and .gitignore
├── .gitignore

```.gitignore
.DS_Store
*DS_Store
Thumbs.db
Desktop.ini
*.db
*.sqlite
*.sqlite3
__trash__
.Trashes
*.log
*.tmp
*.temp
*.bak
*~
*.swp
*.swo
*.jsonl
```

### Data Syncing
- Sync is designed to feel instantaneous and completely non-blocking.
- Every CLI command that mutates the database triggers a background sync.
- The main process immediately spawns a detached child process (via std::process::Command::spawn) and returns control to the user.
- The child never attaches to the terminal (stdout and stderr are null).
- The worker performs the following steps:
  1. Exports the SQLite database to db.json (atomic rename).
  2. Runs git status --porcelain.
  3. If the working tree is dirty, run the `git2` equivalent commands:
     - git add db.json
      - git commit --no-verify -m "bot: automated sync"
     - git pull --rebase
     - git push
  4. On rebase conflict: writes db.json.conflict-<ulid> and exits. The CLI surfaces the message “Sync conflict detected – manual merge required” on the next invocation. The application never resolves conflicts automatically.
- No file locks, no queue file, and no dedicated sync log are used. The decision to perform git work is driven solely by git status after the export.
- The child process continues independently after the parent CLI exits and cleans up on its own.


### Database
- All tables will **use ULID ids, not autoincrements**
- We will use sqlite using `sqlx` (SQLite driver)
- Database lives in app folder at `$HOME/.config/alwaysforward/alwaysforward.db`

**Enums**:
- GoalStatus:
	ACTIVE
	ABORTED
	FAILED
	COMPLETED
- TaskStatus:
	BACKLOG
    IN_PROGRESS
    ON_HOLD
	BLOCKED
	ABORTED
    COMPLETED
- IdeaStatus
	ACTIVE
	ARCHIVED


**Target fields** (`target_value` + `target_units`) are optional numeric goals (e.g. “read 12 books”, “run 100 km”).  
They are purely informational; completion is **always** a manual user action—nothing auto-completes.

**Tables**:
- `goals`:
	id
	title
	description
	due_date # default 3 months future
	completed_date
	target_value
	target_units
	status # enum GoalStatus
	notes
	created_at
	updated_at
- `milestones`
	id
	goal_id # FK
	title
	description
	due_date # default 2 weeks future
	completed_date
	target_value
	target_units
	status # enum TaskStatus
	notes
	created_at
	updated_at
- `actions`
	id
	goal_id # FK
	milestone_id # FK
	title
	description
	due_date # default 3 days future
	completed_date
	target_value
	target_units
	status # enum TaskStatus
	notes
	created_at
	updated_at
- `burns`
	id
	title
	description
	due_date # default 1 days future
	completed_date
	target_value
	target_units
	status # enum TaskStatus
	notes
	created_at
	updated_at
- `ideas`
	id
	title
	description
	target_value
	target_units
	status # enum IdeaStatus
	notes
	created_at
	updated_at
- `settings`
	id
	key
	value
	type               # e.g. "string", "bool", "int"
	properties         # arbitrary JSON for complex settings
	created_at
	updated_at
- `timeblocks`
	id
	title
	date              # YYYY-MM-DD
	start_time        # HH:MM
	end_time          # HH:MM (must be after start_time)
	entity_type       # GOAL | MILESTONE | ACTION | BURN | IDEA
	entity_id
	description
	notes
	is_billable       # default false
	billable_rate     # optional numeric hourly rate
	created_at
	updated_at
