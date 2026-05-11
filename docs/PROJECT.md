# Always Forward

## Goal
To build my perfect goal and task management system, optimized for me.

## Methodology
We will use an alignment system based on a rule of 3s. 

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
There is one more task list, and this is the "Burn List", and this is meant to handle one-off todos, not necessarily aligned with goals, but everyday tasks that must be handled. These should also be encouraged to have true/false success criteria, but not necessary.

### Ideas List
This is a list of ideas to store. This is a simple list of subject and notes. 

## Architecture
This is me-first, and I am a developer. I live in the terminal, so this will start as a CLI. 

- CLI using `clap` and `console`.
- TUI using `ratatui`.
- SQLite database with `rusqlite` (and typed Structs for models).
- Data will be synced using `git`, which we may use `git2` to handle this programmatically. 

### Config Folder
- Located at `$HOME/.config/alwaysforward/`
- Folder is git-backed.

```alwaysforward/
├── alwaysforward.db # sqlite database
├── db.json # JSON-export of sqlite database, handled by sync queue, git-backed
├── .git # git repo tracking db.json and .gitignore
├── .gitignore
```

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
- CLI runs immediately
- We use a git-tracked db.json copy of the db. 
- Sync status is handled by `git status` checks.
- On DB update
  - Spawns detached background sync worker.
  - SQLite database is read and exported to `db.json`: 
  - If `git status` returns changes in working tree:
  	- Runs the `git2` equivalent: 
    	- `git add .`
    	- `git commit -m "Automated commit"`
    	- `git pull` (merge, not rebase)
    	- `git push`
  - Else noop
  - Sync complete. 


### Database
- All tables will **use ULID ids, not autoincrements**
- We will use sqlite using `rusqlite`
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
	type
	properties # JSON
	created_at
	updated_at