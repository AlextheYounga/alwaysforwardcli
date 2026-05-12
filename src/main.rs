mod config;
mod db;
mod error;
mod models;
mod schema;
mod sync;

use clap::{Args, Parser, Subcommand};
use colored::Colorize;
use config::AppPaths;
use db::open_connection;
use error::AppError;
use models::actions::{
    ActionAddInput, ActionUpdateInput, add_action, complete_action, delete_action, get_action, list as list_actions,
    update_action,
};
use models::burns::{BurnUpdateInput, add_burn, complete_burn, delete_burn, get_burn, list as list_burns, update_burn};
use models::goals::{
    GoalAddInput, GoalUpdateInput, add_goal, complete_goal, delete_goal, get_goal, list as list_goals, update_goal,
};
use models::ideas::{IdeaUpdateInput, add_idea, archive_idea, delete_idea, get_idea, list as list_ideas, update_idea};
use models::milestones::{
    MilestoneAddInput, MilestoneUpdateInput, add_milestone, complete_milestone, delete_milestone, get_milestone,
    list as list_milestones, update_milestone,
};
use models::settings::{delete_setting, list as list_settings, set_setting};
use schema::ensure_schema;
use sqlx::SqliteConnection;
use std::process::exit;
use sync::{has_conflict, run_sync_worker, spawn_sync_worker};
use tabled::Table;
use tabled::settings::Style;

#[derive(Parser)]
#[command(name = "alwaysforward")]
struct Cli {
    #[command(subcommand)]
    command: Command,
}

#[derive(Subcommand)]
enum Command {
    Init,
    SyncWorker,
    Goals(ItemCommand),
    Milestones(ItemCommandWithGoal),
    Actions(ActionCommand),
    Burns(ItemCommand),
    Ideas(IdeaCommand),
    Settings(SettingsCommand),
}

#[derive(Subcommand)]
enum ItemAction {
    Add(ItemAddArgs),
    Update(ItemUpdateArgs),
    Complete(CompleteArgs),
    Delete(CompleteArgs),
    List,
    Show(CompleteArgs),
}

#[derive(Args)]
struct ItemCommand {
    #[command(subcommand)]
    action: ItemAction,
}

#[derive(Args)]
struct ItemCommandWithGoal {
    #[command(subcommand)]
    action: ItemActionWithGoal,
}

#[derive(Subcommand)]
enum ItemActionWithGoal {
    Add(ItemAddWithGoalArgs),
    Update(ItemUpdateArgs),
    Complete(CompleteArgs),
    Delete(CompleteArgs),
    List,
    Show(CompleteArgs),
}

#[derive(Args)]
struct ActionCommand {
    #[command(subcommand)]
    action: ActionSubcommand,
}

#[derive(Subcommand)]
enum ActionSubcommand {
    Add(ActionAddArgs),
    Update(ItemUpdateArgs),
    Complete(CompleteArgs),
    Delete(CompleteArgs),
    List,
    Show(CompleteArgs),
}

#[derive(Args)]
struct IdeaCommand {
    #[command(subcommand)]
    action: IdeaAction,
}

#[derive(Args)]
struct SettingsCommand {
    #[command(subcommand)]
    action: SettingsAction,
}

#[derive(Subcommand)]
#[expect(clippy::large_enum_variant, reason = "CLI enum payload sizes follow clap args structs")]
enum IdeaAction {
    Add(IdeaAddArgs),
    Update(ItemUpdateArgs),
    Archive(ArchiveArgs),
    Delete(CompleteArgs),
    List,
    Show(CompleteArgs),
}

#[derive(Subcommand)]
enum SettingsAction {
    Set(SettingsSetArgs),
    Delete(SettingsDeleteArgs),
    List,
}

#[derive(Args)]
struct ItemAddArgs {
    #[arg(long)]
    title: String,
    #[arg(long)]
    success_criteria: Option<String>,
    #[arg(long)]
    due: Option<String>,
    #[arg(long)]
    priority: Option<String>,
}

#[derive(Args)]
struct ItemAddWithGoalArgs {
    #[arg(long)]
    goal_id: String,
    #[arg(long)]
    title: String,
    #[arg(long)]
    success_criteria: String,
    #[arg(long)]
    due: Option<String>,
    #[arg(long)]
    priority: Option<String>,
}

#[derive(Args)]
struct ActionAddArgs {
    #[arg(long)]
    goal_id: String,
    #[arg(long)]
    milestone_id: Option<String>,
    #[arg(long)]
    title: String,
    #[arg(long)]
    success_criteria: String,
    #[arg(long)]
    due: Option<String>,
    #[arg(long)]
    priority: Option<String>,
}

#[derive(Args)]
struct ItemUpdateArgs {
    #[arg(long)]
    id: String,
    #[arg(long)]
    title: Option<String>,
    #[arg(long)]
    description: Option<String>,
    #[arg(long)]
    success_criteria: Option<String>,
    #[arg(long)]
    due: Option<String>,
    #[arg(long)]
    target_value: Option<f64>,
    #[arg(long)]
    target_units: Option<String>,
    #[arg(long)]
    status: Option<String>,
    #[arg(long)]
    notes: Option<String>,
    #[arg(long)]
    priority: Option<String>,
}

#[derive(Args)]
struct IdeaAddArgs {
    #[arg(long)]
    title: String,
}

#[derive(Args)]
struct CompleteArgs {
    #[arg(long)]
    id: String,
}

#[derive(Args)]
struct ArchiveArgs {
    #[arg(long)]
    id: String,
}

#[derive(Args)]
struct SettingsSetArgs {
    #[arg(long)]
    key: String,
    #[arg(long)]
    value: String,
    #[arg(long = "type")]
    value_type: String,
}

#[derive(Args)]
struct SettingsDeleteArgs {
    #[arg(long)]
    key: String,
}

#[tokio::main]
async fn main() {
    if let Err(err) = run().await {
        eprintln!("{err}");
        exit(1);
    }
}

async fn run() -> Result<(), AppError> {
    let cli = Cli::parse();
    let paths = AppPaths::resolve()?;

    if has_conflict(&paths)? {
        println!("Sync conflict detected – manual merge required");
    }

    match cli.command {
        Command::Init => init_command(&paths).await,
        Command::SyncWorker => run_sync_worker(&paths).await,
        command => app_command(&paths, command).await,
    }
}

async fn init_command(paths: &AppPaths) -> Result<(), AppError> {
    paths.init_layout()?;
    let mut connection = open_connection(paths).await?;
    ensure_schema(&mut connection).await?;
    Ok(())
}

async fn app_command(paths: &AppPaths, command: Command) -> Result<(), AppError> {
    paths.init_layout()?;
    let mut connection = open_connection(paths).await?;
    ensure_schema(&mut connection).await?;

    if handle_command(&mut connection, command).await? {
        let _ = spawn_sync_worker();
    }
    Ok(())
}

async fn handle_command(connection: &mut SqliteConnection, command: Command) -> Result<bool, AppError> {
    match command {
        Command::Goals(goal_command) => handle_goals(connection, goal_command).await,
        Command::Milestones(milestone_command) => handle_milestones(connection, milestone_command).await,
        Command::Actions(action_command) => handle_actions(connection, action_command).await,
        Command::Burns(burn_command) => handle_burns(connection, burn_command).await,
        Command::Ideas(idea_command) => handle_ideas(connection, idea_command).await,
        Command::Settings(settings_command) => handle_settings(connection, settings_command).await,
        Command::Init | Command::SyncWorker => Ok(false),
    }
}

#[expect(clippy::too_many_lines, reason = "single dispatch function keeps command behavior explicit")]
async fn handle_goals(connection: &mut SqliteConnection, command: ItemCommand) -> Result<bool, AppError> {
    match command.action {
        ItemAction::Add(args) => {
            let Some(success_criteria) = args.success_criteria.as_deref() else {
                return Err(AppError::InvalidInput("goal requires --success-criteria".to_string()));
            };
            add_goal(
                connection,
                GoalAddInput { title: &args.title, success_criteria, due: args.due, priority: args.priority },
            )
            .await?;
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
            Ok(true)
        }
        ItemAction::Complete(args) => {
            complete_goal(connection, &args.id).await?;
            Ok(true)
        }
        ItemAction::Delete(args) => {
            delete_goal(connection, &args.id).await?;
            Ok(true)
        }
        ItemAction::List => {
            let goals = list_goals(connection).await?;
            if goals.is_empty() {
                println!("{}", "No goals found.".yellow());
            } else {
                println!("{}", Table::new(goals).with(Style::blank()));
            }
            Ok(false)
        }
        ItemAction::Show(args) => {
            let goal = get_goal(connection, &args.id).await?;
            println!("{}", "Goal Details".bold().underline());
            println!("{:<20} : {}", "ID", goal.id);
            println!("{:<20} : {}", "Title", goal.title.green());
            println!("{:<20} : {}", "Status", goal.status.blue());
            println!("{:<20} : {}", "Priority", goal.priority);
            println!("{:<20} : {}", "Due Date", goal.due_date.yellow());
            println!("{:<20} : {}", "Description", goal.description);
            println!("{:<20} : {}", "Success Criteria", goal.success_criteria);
            println!("{:<20} : {:?}", "Target Value", goal.target_value);
            println!("{:<20} : {:?}", "Target Units", goal.target_units);
            println!("{:<20} : {:?}", "Completed Date", goal.completed_date);
            println!("{:<20} : {}", "Notes", goal.notes);
            println!("{:<20} : {}", "Created At", goal.created_at);
            println!("{:<20} : {}", "Updated At", goal.updated_at);
            Ok(false)
        }
    }
}

#[expect(clippy::too_many_lines, reason = "single dispatch function keeps command behavior explicit")]
async fn handle_milestones(connection: &mut SqliteConnection, command: ItemCommandWithGoal) -> Result<bool, AppError> {
    match command.action {
        ItemActionWithGoal::Add(args) => {
            add_milestone(
                connection,
                MilestoneAddInput {
                    goal_id: &args.goal_id,
                    title: &args.title,
                    success_criteria: &args.success_criteria,
                    due: args.due,
                    priority: args.priority,
                },
            )
            .await?;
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
            Ok(true)
        }
        ItemActionWithGoal::Complete(args) => {
            complete_milestone(connection, &args.id).await?;
            Ok(true)
        }
        ItemActionWithGoal::Delete(args) => {
            delete_milestone(connection, &args.id).await?;
            Ok(true)
        }
        ItemActionWithGoal::List => {
            let milestones = list_milestones(connection).await?;
            if milestones.is_empty() {
                println!("{}", "No milestones found.".yellow());
            } else {
                println!("{}", Table::new(milestones).with(Style::blank()));
            }
            Ok(false)
        }
        ItemActionWithGoal::Show(args) => {
            let milestone = get_milestone(connection, &args.id).await?;
            println!("{}", "Milestone Details".bold().underline());
            println!("{:<20} : {}", "ID", milestone.id);
            println!("{:<20} : {}", "Goal ID", milestone.goal_id);
            println!("{:<20} : {}", "Title", milestone.title.green());
            println!("{:<20} : {}", "Status", milestone.status.blue());
            println!("{:<20} : {}", "Priority", milestone.priority);
            println!("{:<20} : {}", "Due Date", milestone.due_date.yellow());
            println!("{:<20} : {}", "Description", milestone.description);
            println!("{:<20} : {}", "Success Criteria", milestone.success_criteria);
            println!("{:<20} : {:?}", "Target Value", milestone.target_value);
            println!("{:<20} : {:?}", "Target Units", milestone.target_units);
            println!("{:<20} : {:?}", "Completed Date", milestone.completed_date);
            println!("{:<20} : {}", "Notes", milestone.notes);
            println!("{:<20} : {}", "Created At", milestone.created_at);
            println!("{:<20} : {}", "Updated At", milestone.updated_at);
            Ok(false)
        }
    }
}

#[expect(clippy::too_many_lines, reason = "single dispatch function keeps command behavior explicit")]
async fn handle_actions(connection: &mut SqliteConnection, command: ActionCommand) -> Result<bool, AppError> {
    match command.action {
        ActionSubcommand::Add(args) => {
            add_action(
                connection,
                ActionAddInput {
                    goal_id: &args.goal_id,
                    milestone_id: args.milestone_id.as_deref(),
                    title: &args.title,
                    success_criteria: &args.success_criteria,
                    due: args.due,
                    priority: args.priority,
                },
            )
            .await?;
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
            Ok(true)
        }
        ActionSubcommand::Complete(args) => {
            complete_action(connection, &args.id).await?;
            Ok(true)
        }
        ActionSubcommand::Delete(args) => {
            delete_action(connection, &args.id).await?;
            Ok(true)
        }
        ActionSubcommand::List => {
            let actions = list_actions(connection).await?;
            if actions.is_empty() {
                println!("{}", "No actions found.".yellow());
            } else {
                println!("{}", Table::new(actions).with(Style::blank()));
            }
            Ok(false)
        }
        ActionSubcommand::Show(args) => {
            let action = get_action(connection, &args.id).await?;
            println!("{}", "Action Details".bold().underline());
            println!("{:<20} : {}", "ID", action.id);
            println!("{:<20} : {}", "Goal ID", action.goal_id);
            println!("{:<20} : {:?}", "Milestone ID", action.milestone_id);
            println!("{:<20} : {}", "Title", action.title.green());
            println!("{:<20} : {}", "Status", action.status.blue());
            println!("{:<20} : {}", "Priority", action.priority);
            println!("{:<20} : {}", "Due Date", action.due_date.yellow());
            println!("{:<20} : {}", "Description", action.description);
            println!("{:<20} : {}", "Success Criteria", action.success_criteria);
            println!("{:<20} : {:?}", "Target Value", action.target_value);
            println!("{:<20} : {:?}", "Target Units", action.target_units);
            println!("{:<20} : {:?}", "Completed Date", action.completed_date);
            println!("{:<20} : {}", "Notes", action.notes);
            println!("{:<20} : {}", "Created At", action.created_at);
            println!("{:<20} : {}", "Updated At", action.updated_at);
            Ok(false)
        }
    }
}

#[expect(clippy::too_many_lines, reason = "single dispatch function keeps command behavior explicit")]
async fn handle_burns(connection: &mut SqliteConnection, command: ItemCommand) -> Result<bool, AppError> {
    match command.action {
        ItemAction::Add(args) => {
            add_burn(connection, &args.title, args.due, args.priority).await?;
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
                    notes: args.notes,
                    priority: args.priority,
                },
            )
            .await?;
            Ok(true)
        }
        ItemAction::Complete(args) => {
            complete_burn(connection, &args.id).await?;
            Ok(true)
        }
        ItemAction::Delete(args) => {
            delete_burn(connection, &args.id).await?;
            Ok(true)
        }
        ItemAction::List => {
            let burns = list_burns(connection).await?;
            if burns.is_empty() {
                println!("{}", "No burn items found.".yellow());
            } else {
                println!("{}", Table::new(burns).with(Style::blank()));
            }
            Ok(false)
        }
        ItemAction::Show(args) => {
            let burn = get_burn(connection, &args.id).await?;
            println!("{}", "Burn Item Details".bold().underline());
            println!("{:<20} : {}", "ID", burn.id);
            println!("{:<20} : {}", "Title", burn.title.green());
            println!("{:<20} : {}", "Status", burn.status.blue());
            println!("{:<20} : {}", "Priority", burn.priority);
            println!("{:<20} : {}", "Due Date", burn.due_date.yellow());
            println!("{:<20} : {}", "Description", burn.description);
            println!("{:<20} : {:?}", "Success Criteria", burn.success_criteria);
            println!("{:<20} : {:?}", "Target Value", burn.target_value);
            println!("{:<20} : {:?}", "Target Units", burn.target_units);
            println!("{:<20} : {:?}", "Completed Date", burn.completed_date);
            println!("{:<20} : {}", "Notes", burn.notes);
            println!("{:<20} : {}", "Created At", burn.created_at);
            println!("{:<20} : {}", "Updated At", burn.updated_at);
            Ok(false)
        }
    }
}

async fn handle_ideas(connection: &mut SqliteConnection, command: IdeaCommand) -> Result<bool, AppError> {
    match command.action {
        IdeaAction::Add(args) => {
            add_idea(connection, &args.title).await?;
            Ok(true)
        }
        IdeaAction::Update(args) => {
            update_idea(
                connection,
                IdeaUpdateInput {
                    id: &args.id,
                    title: args.title,
                    description: args.description,
                    success_criteria: args.success_criteria,
                    target_value: args.target_value,
                    target_units: args.target_units,
                    status: args.status,
                    notes: args.notes,
                },
            )
            .await?;
            Ok(true)
        }
        IdeaAction::Archive(args) => {
            archive_idea(connection, &args.id).await?;
            Ok(true)
        }
        IdeaAction::Delete(args) => {
            delete_idea(connection, &args.id).await?;
            Ok(true)
        }
        IdeaAction::List => {
            let ideas = list_ideas(connection).await?;
            if ideas.is_empty() {
                println!("{}", "No ideas found.".yellow());
            } else {
                println!("{}", Table::new(ideas).with(Style::blank()));
            }
            Ok(false)
        }
        IdeaAction::Show(args) => {
            let idea = get_idea(connection, &args.id).await?;
            println!("{}", "Idea Details".bold().underline());
            println!("{:<20} : {}", "ID", idea.id);
            println!("{:<20} : {}", "Title", idea.title.green());
            println!("{:<20} : {}", "Status", idea.status.blue());
            println!("{:<20} : {}", "Description", idea.description);
            println!("{:<20} : {:?}", "Success Criteria", idea.success_criteria);
            println!("{:<20} : {:?}", "Target Value", idea.target_value);
            println!("{:<20} : {:?}", "Target Units", idea.target_units);
            println!("{:<20} : {}", "Notes", idea.notes);
            println!("{:<20} : {}", "Created At", idea.created_at);
            println!("{:<20} : {}", "Updated At", idea.updated_at);
            Ok(false)
        }
    }
}

async fn handle_settings(connection: &mut SqliteConnection, command: SettingsCommand) -> Result<bool, AppError> {
    match command.action {
        SettingsAction::Set(args) => {
            set_setting(connection, &args.key, &args.value, &args.value_type).await?;
            Ok(true)
        }
        SettingsAction::Delete(args) => {
            delete_setting(connection, &args.key).await?;
            Ok(true)
        }
        SettingsAction::List => {
            let settings = list_settings(connection).await?;
            if settings.is_empty() {
                println!("{}", "No settings found.".yellow());
            } else {
                println!("{}", Table::new(settings).with(Style::blank()));
            }
            Ok(false)
        }
    }
}
