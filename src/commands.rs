use crate::cli::{
    ActionCommand, ActionSubcommand, Command, IdeaAction, IdeaCommand, ItemAction, ItemActionWithGoal, ItemCommand,
    ItemCommandWithGoal, MemoryAction, MemoryCommand, SettingsAction, SettingsCommand, TimeblockAction,
    TimeblockCommand,
};
use crate::error::AppError;
use crate::models::actions::{
    ActionAddInput, ActionUpdateInput, add_action, complete_action, delete_action, get_action, list as list_actions,
    update_action,
};
use crate::models::burns::{
    BurnAddInput, BurnUpdateInput, add_burn, complete_burn, delete_burn, get_burn, list as list_burns, update_burn,
};
use crate::models::goals::{
    GoalAddInput, GoalUpdateInput, add_goal, complete_goal, delete_goal, get_goal, list as list_goals, update_goal,
};
use crate::models::ideas::{
    IdeaAddInput, IdeaUpdateInput, add_idea, archive_idea, delete_idea, get_idea, list as list_ideas, update_idea,
};
use crate::models::memory::{delete as delete_memory, get as get_memory, list as list_memories, recall, store};
use crate::models::milestones::{
    MilestoneAddInput, MilestoneUpdateInput, add_milestone, complete_milestone, delete_milestone, get_milestone,
    list as list_milestones, update_milestone,
};
use crate::models::settings::{delete_setting, list as list_settings, set_setting};
use crate::models::timeblocks::{
    TimeblockAddInput, TimeblockUpdateInput, add_timeblock, current_time, delete_timeblock, list_by_date,
    list_rows_by_date, parse_date, render_day_schedule, today_date, update_timeblock,
};
use colored::Colorize;
use sqlx::SqliteConnection;
use std::fmt::Display;
use tabled::Table;
use tabled::settings::Style;

pub async fn handle_command(connection: &mut SqliteConnection, command: Command) -> Result<bool, AppError> {
    match command {
        Command::Goals(goal_command) => handle_goals(connection, goal_command).await,
        Command::Milestones(milestone_command) => handle_milestones(connection, milestone_command).await,
        Command::Actions(action_command) => handle_actions(connection, action_command).await,
        Command::Burns(burn_command) => handle_burns(connection, burn_command).await,
        Command::Ideas(idea_command) => handle_ideas(connection, idea_command).await,
        Command::Timeblocks(timeblock_command) => handle_timeblocks(connection, timeblock_command).await,
        Command::Settings(settings_command) => handle_settings(connection, settings_command).await,
        Command::Memory(memory_command) => handle_memory(connection, memory_command).await,
        Command::Init | Command::Import(_) | Command::Push | Command::Pull => Ok(false),
    }
}

#[expect(clippy::too_many_lines, reason = "single dispatch function keeps command behavior explicit")]
async fn handle_timeblocks(connection: &mut SqliteConnection, command: TimeblockCommand) -> Result<bool, AppError> {
    match command.action {
        TimeblockAction::Add(args) => {
            let id = add_timeblock(
                connection,
                TimeblockAddInput {
                    title: &args.title,
                    date: &args.date,
                    start_time: &args.start_time,
                    end_time: &args.end_time,
                    entity_type: &args.entity_type,
                    entity_id: &args.entity_id,
                    description: args.description,
                    notes: args.notes,
                    is_billable: args.is_billable,
                    billable_rate: args.billable_rate,
                },
            )
            .await?;
            println!("Created timeblock {id}");
            Ok(true)
        }
        TimeblockAction::Update(args) => {
            update_timeblock(
                connection,
                TimeblockUpdateInput {
                    id: &args.id,
                    title: args.title,
                    date: args.date,
                    start_time: args.start_time,
                    end_time: args.end_time,
                    entity_type: args.entity_type,
                    entity_id: args.entity_id,
                    description: args.description,
                    notes: args.notes,
                    is_billable: args.is_billable,
                    billable_rate: args.billable_rate,
                },
            )
            .await?;
            println!("Updated timeblock {}", args.id);
            Ok(true)
        }
        TimeblockAction::Delete(args) => {
            delete_timeblock(connection, &args.id).await?;
            println!("Deleted timeblock {}", args.id);
            Ok(true)
        }
        TimeblockAction::List(args) => {
            let date = if let Some(value) = args.date { parse_date(&value)? } else { today_date() };
            let rows = list_rows_by_date(connection, date).await?;
            print_table_or_empty(rows, "No timeblocks found.");
            Ok(false)
        }
        TimeblockAction::Show(args) => {
            let date = if let Some(value) = args.date { parse_date(&value)? } else { today_date() };
            let blocks = list_by_date(connection, date).await?;
            println!("{}", render_day_schedule(date, &blocks, current_time()));
            Ok(false)
        }
    }
}

#[expect(clippy::too_many_lines, reason = "single dispatch function keeps command behavior explicit")]
async fn handle_goals(connection: &mut SqliteConnection, command: ItemCommand) -> Result<bool, AppError> {
    match command.action {
        ItemAction::Add(args) => {
            let success_criteria = args
                .success_criteria
                .ok_or_else(|| AppError::InvalidInput("success_criteria is required".to_string()))?;
            let id = add_goal(
                connection,
                GoalAddInput {
                    title: &args.title,
                    description: args.description,
                    success_criteria,
                    due: args.due,
                    target_value: args.target_value,
                    target_units: args.target_units,
                    status: args.status,
                    notes: args.notes,
                    priority: args.priority,
                },
            )
            .await?;
            println!("Created goal {id}");
            Ok(true)
        }
        ItemAction::Update(args) => {
            if args.due.is_some() {
                return Err(AppError::InvalidInput("goal due date cannot be changed".to_string()));
            }
            update_goal(
                connection,
                GoalUpdateInput {
                    id: &args.id,
                    title: args.title,
                    description: args.description,
                    success_criteria: args.success_criteria,
                    target_value: args.target_value,
                    target_units: args.target_units,
                    status: args.status,
                    notes: args.notes,
                    priority: args.priority,
                },
            )
            .await?;
            println!("Updated goal {}", args.id);
            Ok(true)
        }
        ItemAction::Complete(args) => {
            complete_goal(connection, &args.id).await?;
            println!("Completed goal {}", args.id);
            Ok(true)
        }
        ItemAction::Delete(args) => {
            delete_goal(connection, &args.id).await?;
            println!("Deleted goal {}", args.id);
            Ok(true)
        }
        ItemAction::List => {
            print_table_or_empty(list_goals(connection).await?, "No goals found.");
            Ok(false)
        }
        ItemAction::Show(args) => {
            let goal = get_goal(connection, &args.id).await?;
            println!("{}", "Goal Details".bold().underline());
            print_detail("ID", goal.id);
            print_detail("Title", goal.title.green());
            print_detail("Status", goal.status.blue());
            print_detail("Priority", goal.priority);
            print_detail("Due Date", goal.due_date.yellow());
            print_detail("Description", goal.description);
            print_detail("Success Criteria", goal.success_criteria);
            print_detail("Target Value", format!("{:?}", goal.target_value));
            print_detail("Target Units", format!("{:?}", goal.target_units));
            print_detail("Completed Date", format!("{:?}", goal.completed_date));
            print_detail("Notes", goal.notes);
            print_detail("Created At", goal.created_at);
            print_detail("Updated At", goal.updated_at);
            Ok(false)
        }
    }
}

#[expect(clippy::too_many_lines, reason = "single dispatch function keeps command behavior explicit")]
async fn handle_milestones(connection: &mut SqliteConnection, command: ItemCommandWithGoal) -> Result<bool, AppError> {
    match command.action {
        ItemActionWithGoal::Add(args) => {
            let success_criteria = args
                .success_criteria
                .ok_or_else(|| AppError::InvalidInput("success_criteria is required".to_string()))?;
            let id = add_milestone(
                connection,
                MilestoneAddInput {
                    goal_id: &args.goal_id,
                    title: &args.title,
                    description: args.description,
                    success_criteria,
                    due: args.due,
                    target_value: args.target_value,
                    target_units: args.target_units,
                    status: args.status,
                    notes: args.notes,
                    priority: args.priority,
                },
            )
            .await?;
            println!("Created milestone {id}");
            Ok(true)
        }
        ItemActionWithGoal::Update(args) => {
            update_milestone(
                connection,
                MilestoneUpdateInput {
                    id: &args.id,
                    title: args.title,
                    description: args.description,
                    success_criteria: args.success_criteria,
                    due: args.due,
                    target_value: args.target_value,
                    target_units: args.target_units,
                    status: args.status,
                    notes: args.notes,
                    priority: args.priority,
                },
            )
            .await?;
            println!("Updated milestone {}", args.id);
            Ok(true)
        }
        ItemActionWithGoal::Complete(args) => {
            complete_milestone(connection, &args.id).await?;
            println!("Completed milestone {}", args.id);
            Ok(true)
        }
        ItemActionWithGoal::Delete(args) => {
            delete_milestone(connection, &args.id).await?;
            println!("Deleted milestone {}", args.id);
            Ok(true)
        }
        ItemActionWithGoal::List => {
            print_table_or_empty(list_milestones(connection).await?, "No milestones found.");
            Ok(false)
        }
        ItemActionWithGoal::Show(args) => {
            let milestone = get_milestone(connection, &args.id).await?;
            println!("{}", "Milestone Details".bold().underline());
            print_detail("ID", milestone.id);
            print_detail("Goal ID", milestone.goal_id);
            print_detail("Title", milestone.title.green());
            print_detail("Status", milestone.status.blue());
            print_detail("Priority", milestone.priority);
            print_detail("Due Date", milestone.due_date.yellow());
            print_detail("Description", milestone.description);
            print_detail("Success Criteria", milestone.success_criteria);
            print_detail("Target Value", format!("{:?}", milestone.target_value));
            print_detail("Target Units", format!("{:?}", milestone.target_units));
            print_detail("Completed Date", format!("{:?}", milestone.completed_date));
            print_detail("Notes", milestone.notes);
            print_detail("Created At", milestone.created_at);
            print_detail("Updated At", milestone.updated_at);
            Ok(false)
        }
    }
}

#[expect(clippy::too_many_lines, reason = "single dispatch function keeps command behavior explicit")]
async fn handle_actions(connection: &mut SqliteConnection, command: ActionCommand) -> Result<bool, AppError> {
    match command.action {
        ActionSubcommand::Add(args) => {
            let success_criteria = args
                .success_criteria
                .ok_or_else(|| AppError::InvalidInput("success_criteria is required".to_string()))?;
            let id = add_action(
                connection,
                ActionAddInput {
                    goal_id: &args.goal_id,
                    milestone_id: args.milestone_id.as_deref(),
                    title: &args.title,
                    description: args.description,
                    success_criteria,
                    due: args.due,
                    target_value: args.target_value,
                    target_units: args.target_units,
                    status: args.status,
                    notes: args.notes,
                    priority: args.priority,
                },
            )
            .await?;
            println!("Created action {id}");
            Ok(true)
        }
        ActionSubcommand::Update(args) => {
            update_action(
                connection,
                ActionUpdateInput {
                    id: &args.id,
                    title: args.title,
                    description: args.description,
                    success_criteria: args.success_criteria,
                    due: args.due,
                    target_value: args.target_value,
                    target_units: args.target_units,
                    status: args.status,
                    notes: args.notes,
                    priority: args.priority,
                },
            )
            .await?;
            println!("Updated action {}", args.id);
            Ok(true)
        }
        ActionSubcommand::Complete(args) => {
            complete_action(connection, &args.id).await?;
            println!("Completed action {}", args.id);
            Ok(true)
        }
        ActionSubcommand::Delete(args) => {
            delete_action(connection, &args.id).await?;
            println!("Deleted action {}", args.id);
            Ok(true)
        }
        ActionSubcommand::List => {
            print_table_or_empty(list_actions(connection).await?, "No actions found.");
            Ok(false)
        }
        ActionSubcommand::Show(args) => {
            let action = get_action(connection, &args.id).await?;
            println!("{}", "Action Details".bold().underline());
            print_detail("ID", action.id);
            print_detail("Goal ID", action.goal_id);
            print_detail("Milestone ID", format!("{:?}", action.milestone_id));
            print_detail("Title", action.title.green());
            print_detail("Status", action.status.blue());
            print_detail("Priority", action.priority);
            print_detail("Due Date", action.due_date.yellow());
            print_detail("Description", action.description);
            print_detail("Success Criteria", action.success_criteria);
            print_detail("Target Value", format!("{:?}", action.target_value));
            print_detail("Target Units", format!("{:?}", action.target_units));
            print_detail("Completed Date", format!("{:?}", action.completed_date));
            print_detail("Notes", action.notes);
            print_detail("Created At", action.created_at);
            print_detail("Updated At", action.updated_at);
            Ok(false)
        }
    }
}

#[expect(clippy::too_many_lines, reason = "single dispatch function keeps command behavior explicit")]
async fn handle_burns(connection: &mut SqliteConnection, command: ItemCommand) -> Result<bool, AppError> {
    match command.action {
        ItemAction::Add(args) => {
            let id = add_burn(
                connection,
                BurnAddInput {
                    title: &args.title,
                    description: args.description,
                    success_criteria: args.success_criteria,
                    due: args.due,
                    target_value: args.target_value,
                    target_units: args.target_units,
                    status: args.status,
                    notes: args.notes,
                    priority: args.priority,
                },
            )
            .await?;
            println!("Created burn {id}");
            Ok(true)
        }
        ItemAction::Update(args) => {
            update_burn(
                connection,
                BurnUpdateInput {
                    id: &args.id,
                    title: args.title,
                    description: args.description,
                    success_criteria: args.success_criteria,
                    due: args.due,
                    target_value: args.target_value,
                    target_units: args.target_units,
                    status: args.status,
                    priority: args.priority,
                    notes: args.notes,
                },
            )
            .await?;
            println!("Updated burn {}", args.id);
            Ok(true)
        }
        ItemAction::Complete(args) => {
            complete_burn(connection, &args.id).await?;
            println!("Completed burn {}", args.id);
            Ok(true)
        }
        ItemAction::Delete(args) => {
            delete_burn(connection, &args.id).await?;
            println!("Deleted burn {}", args.id);
            Ok(true)
        }
        ItemAction::List => {
            print_table_or_empty(list_burns(connection).await?, "No burn items found.");
            Ok(false)
        }
        ItemAction::Show(args) => {
            let burn = get_burn(connection, &args.id).await?;
            println!("{}", "Burn Item Details".bold().underline());
            print_detail("ID", burn.id);
            print_detail("Title", burn.title.green());
            print_detail("Status", burn.status.blue());
            print_detail("Priority", burn.priority);
            print_detail("Due Date", burn.due_date.yellow());
            print_detail("Description", burn.description);
            print_detail("Success Criteria", format!("{:?}", burn.success_criteria));
            print_detail("Target Value", format!("{:?}", burn.target_value));
            print_detail("Target Units", format!("{:?}", burn.target_units));
            print_detail("Completed Date", format!("{:?}", burn.completed_date));
            print_detail("Notes", burn.notes);
            print_detail("Created At", burn.created_at);
            print_detail("Updated At", burn.updated_at);
            Ok(false)
        }
    }
}

async fn handle_ideas(connection: &mut SqliteConnection, command: IdeaCommand) -> Result<bool, AppError> {
    match command.action {
        IdeaAction::Add(args) => {
            let id = add_idea(
                connection,
                IdeaAddInput {
                    title: &args.title,
                    description: args.description,
                    status: args.status,
                    notes: args.notes,
                },
            )
            .await?;
            println!("Created idea {id}");
            Ok(true)
        }
        IdeaAction::Update(args) => {
            update_idea(
                connection,
                IdeaUpdateInput {
                    id: &args.id,
                    title: args.title,
                    description: args.description,
                    status: args.status,
                    notes: args.notes,
                },
            )
            .await?;
            println!("Updated idea {}", args.id);
            Ok(true)
        }
        IdeaAction::Archive(args) => {
            archive_idea(connection, &args.id).await?;
            println!("Archived idea {}", args.id);
            Ok(true)
        }
        IdeaAction::Delete(args) => {
            delete_idea(connection, &args.id).await?;
            println!("Deleted idea {}", args.id);
            Ok(true)
        }
        IdeaAction::List => {
            print_table_or_empty(list_ideas(connection).await?, "No ideas found.");
            Ok(false)
        }
        IdeaAction::Show(args) => {
            let idea = get_idea(connection, &args.id).await?;
            println!("{}", "Idea Details".bold().underline());
            print_detail("ID", idea.id);
            print_detail("Title", idea.title.green());
            print_detail("Status", idea.status.blue());
            print_detail("Description", idea.description);
            print_detail("Notes", idea.notes);
            print_detail("Created At", idea.created_at);
            print_detail("Updated At", idea.updated_at);
            Ok(false)
        }
    }
}

async fn handle_settings(connection: &mut SqliteConnection, command: SettingsCommand) -> Result<bool, AppError> {
    match command.action {
        SettingsAction::Set(args) => {
            set_setting(connection, &args.key, &args.value, &args.value_type).await?;
            println!("Set setting {}", args.key);
            Ok(true)
        }
        SettingsAction::Delete(args) => {
            delete_setting(connection, &args.key).await?;
            println!("Deleted setting {}", args.key);
            Ok(true)
        }
        SettingsAction::List => {
            print_table_or_empty(list_settings(connection).await?, "No settings found.");
            Ok(false)
        }
    }
}

async fn handle_memory(connection: &mut SqliteConnection, command: MemoryCommand) -> Result<bool, AppError> {
    match command.action {
        MemoryAction::Store(args) => {
            store(connection, &args.key, &args.content, &args.tags).await?;
            println!("Stored memory {}", args.key);
            Ok(true)
        }
        MemoryAction::Recall(args) => {
            let memories = recall(connection, &args.query, args.tag.as_deref(), args.limit).await?;
            print_table_or_empty(memories, "No memories found.");
            Ok(false)
        }
        MemoryAction::Get(args) => {
            let memory = get_memory(connection, &args.key).await?;
            println!("{}", "Memory Details".bold().underline());
            print_detail("ID", memory.id);
            print_detail("Key", memory.key);
            print_detail("Content", memory.content);
            print_detail("Tags", memory.tags.join(","));
            print_detail("Created At", memory.created_at);
            print_detail("Updated At", memory.updated_at);
            Ok(false)
        }
        MemoryAction::List(args) => {
            let memories = list_memories(connection, args.tag.as_deref()).await?;
            print_table_or_empty(memories, "No memories found.");
            Ok(false)
        }
        MemoryAction::Delete(args) => {
            delete_memory(connection, &args.key).await?;
            println!("Deleted memory {}", args.key);
            Ok(true)
        }
    }
}

fn print_table_or_empty<T>(rows: Vec<T>, empty_message: &str)
where
    T: tabled::Tabled,
{
    if rows.is_empty() {
        println!("{}", empty_message.yellow());
        return;
    }

    println!("{}", Table::new(rows).with(Style::blank()));
}

fn print_detail(label: &str, value: impl Display) {
    println!("{label:<20} : {value}");
}
