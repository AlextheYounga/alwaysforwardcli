# Enforced Model Rules

Apply these rules when constructing commands and when explaining failures.

## Active Goal Limit

- Keep at most **3 `ACTIVE` goals**.
- Attempting to add or reactivate beyond this limit fails.

## Success Criteria

- **Required** for goals, milestones, actions, and burns.
- Must describe a clear, measurable pass/fail condition.
- Ideas do not use success criteria.

## Due Date Ranges

| Item | Min | Max | Default |
|------|-----|-----|---------|
| Goals | 0 days | 90 days | +90 |
| Milestones | 14 days | 28 days | +14 |
| Actions | 1 day | 3 days | +3 |
| Burns | 0 days | 3 days | +1 |

- Date format: `YYYY-MM-DD`.
- Goal due dates are **immutable** after creation.

## Priorities

- Values: `LOW`, `MEDIUM`, `HIGH`
- Default: `MEDIUM`
- Applies to goals, milestones, actions, and burns.
- Case-sensitive: lowercase values like `medium` are rejected.

## Relationships

- **Milestones** require a `goal_id`.
- **Actions** require a `goal_id`; `milestone_id` is optional.
- **Burns** and **ideas** are standalone (no parent).
- **Timeblocks** require `entity_type` + `entity_id` and use polymorphic links.
- Valid timeblock entity types: `GOAL`, `MILESTONE`, `ACTION`, `BURN`, `IDEA`.

## Timeblock Rules

- Required fields on add: `--title`, `--date`, `--start-time`, `--end-time`, `--entity-type`, `--entity-id`.
- `date` must be `YYYY-MM-DD`.
- `start_time` and `end_time` must be `HH:MM`.
- `end_time` must be strictly after `start_time`.
- `is_billable` defaults to `false`.
- `billable_rate` is optional, but requires `is_billable=true`.

## Statuses

| Item | Possible Statuses |
|------|-------------------|
| Goals | `ACTIVE`, `COMPLETED` |
| Milestones | `BACKLOG`, `ACTIVE`, `COMPLETED` |
| Actions | `BACKLOG`, `ACTIVE`, `COMPLETED` |
| Burns | `BACKLOG`, `ACTIVE`, `COMPLETED` |
| Ideas | `ACTIVE`, `ARCHIVED` |

## Optional Fields

- `description` - freeform context
- `notes` - running log
- `target_value` / `target_units` - for measurable targets (e.g., "run 5 miles")

## Memory Rules

- Memory key is free-form; prefer stable keys like `namespace.category.name`.
- Memory tags are optional and repeatable (`--tag` can be passed multiple times).
- Tag validation is strict:
  - lowercase only
  - alphanumeric only (`a-z0-9`)
  - length `1..=30`
- Recall search is case-insensitive on `key` and `content`.
- Recall/list can be filtered by a single tag via `--tag`.

## CLI Argument Shape

- `add` flows require named flags for fields (for example, `--title`), not positional values.
- For goals, milestones, actions, and burns, `--success-criteria` is mandatory and `--description` is optional.
- Timeblock day schedule is rendered via `timeblocks show`; defaults to current day unless `--date` is provided.
