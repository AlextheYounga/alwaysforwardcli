mod config;
mod error;
mod models;
mod schema;
mod sync;

use clap::{Args, Parser, Subcommand};
use config::AppPaths;
use error::AppError;
use models::actions::{ActionAddInput, ActionUpdateInput, add_action, complete_action, delete_action, update_action};
use models::burns::{BurnUpdateInput, add_burn, complete_burn, delete_burn, update_burn};
use models::goals::{GoalUpdateInput, add_goal, complete_goal, delete_goal, update_goal};
use models::ideas::{IdeaUpdateInput, add_idea, archive_idea, delete_idea, update_idea};
use models::milestones::{
    MilestoneAddInput, MilestoneUpdateInput, add_milestone, complete_milestone, delete_milestone, update_milestone,
};
use models::settings::{delete_setting, list, set_setting};
use schema::ensure_schema;
use sqlx::{Connection, Row, SqliteConnection, sqlite::SqliteConnectOptions};
use std::process::exit;
use std::str::FromStr;
use sync::{has_conflict, run_sync_worker, spawn_sync_worker};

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
enum IdeaAction {
    Add(IdeaAddArgs),
    Update(ItemUpdateArgs),
    Archive(ArchiveArgs),
    Delete(CompleteArgs),
    List,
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

async fn open_connection(paths: &AppPaths) -> Result<SqliteConnection, AppError> {
    let db_url = format!("sqlite:{}", paths.db_path.display());
    let options = SqliteConnectOptions::from_str(&db_url)?.create_if_missing(true);
    let connection = SqliteConnection::connect_with(&options).await?;
    Ok(connection)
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

async fn handle_goals(connection: &mut SqliteConnection, command: ItemCommand) -> Result<bool, AppError> {
    match command.action {
        ItemAction::Add(args) => {
            let Some(success_criteria) = args.success_criteria.as_deref() else {
                return Err(AppError::InvalidInput("goal requires --success-criteria"));
            };
            add_goal(connection, &args.title, success_criteria, args.due).await?;
            Ok(true)
        }
        ItemAction::Update(args) => {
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
            list_table(connection, "goals").await?;
            Ok(false)
        }
    }
}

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
            list_table(connection, "milestones").await?;
            Ok(false)
        }
    }
}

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
            list_table(connection, "actions").await?;
            Ok(false)
        }
    }
}

async fn handle_burns(connection: &mut SqliteConnection, command: ItemCommand) -> Result<bool, AppError> {
    match command.action {
        ItemAction::Add(args) => {
            add_burn(connection, &args.title, args.due).await?;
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
            list_table(connection, "burns").await?;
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
            list_table(connection, "ideas").await?;
            Ok(false)
        }
    }
}

async fn list_table(connection: &mut SqliteConnection, table: &str) -> Result<(), AppError> {
    let query = format!("SELECT id,title,status FROM {table} ORDER BY created_at DESC");
    let rows = sqlx::query(&query).fetch_all(&mut *connection).await?;
    for row in rows {
        let id = row.get::<String, _>(0);
        let title = row.get::<String, _>(1);
        let status = row.get::<String, _>(2);
        println!("{id}\t{status}\t{title}");
    }
    Ok(())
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
            let settings = list(connection).await?;
            for (key, value, value_type) in settings {
                println!("{key}\t{value_type}\t{value}");
            }
            Ok(false)
        }
    }
}
