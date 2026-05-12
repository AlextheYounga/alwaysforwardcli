use clap::{Args, Parser, Subcommand};

#[derive(Parser)]
#[command(name = "alwaysforward")]
pub struct Cli {
    #[command(subcommand)]
    pub command: Command,
}

#[derive(Subcommand)]
pub enum Command {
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
pub enum ItemAction {
    Add(ItemAddArgs),
    Update(ItemUpdateArgs),
    Complete(CompleteArgs),
    Delete(CompleteArgs),
    List,
    Show(CompleteArgs),
}

#[derive(Args)]
pub struct ItemCommand {
    #[command(subcommand)]
    pub action: ItemAction,
}

#[derive(Args)]
pub struct ItemCommandWithGoal {
    #[command(subcommand)]
    pub action: ItemActionWithGoal,
}

#[derive(Subcommand)]
pub enum ItemActionWithGoal {
    Add(ItemAddWithGoalArgs),
    Update(ItemUpdateArgs),
    Complete(CompleteArgs),
    Delete(CompleteArgs),
    List,
    Show(CompleteArgs),
}

#[derive(Args)]
pub struct ActionCommand {
    #[command(subcommand)]
    pub action: ActionSubcommand,
}

#[derive(Subcommand)]
pub enum ActionSubcommand {
    Add(ActionAddArgs),
    Update(ItemUpdateArgs),
    Complete(CompleteArgs),
    Delete(CompleteArgs),
    List,
    Show(CompleteArgs),
}

#[derive(Args)]
pub struct IdeaCommand {
    #[command(subcommand)]
    pub action: IdeaAction,
}

#[derive(Args)]
pub struct SettingsCommand {
    #[command(subcommand)]
    pub action: SettingsAction,
}

#[derive(Subcommand)]
#[expect(clippy::large_enum_variant, reason = "CLI enum payload sizes follow clap args structs")]
pub enum IdeaAction {
    Add(IdeaAddArgs),
    Update(ItemUpdateArgs),
    Archive(ArchiveArgs),
    Delete(CompleteArgs),
    List,
    Show(CompleteArgs),
}

#[derive(Subcommand)]
pub enum SettingsAction {
    Set(SettingsSetArgs),
    Delete(SettingsDeleteArgs),
    List,
}

#[derive(Args)]
pub struct ItemAddArgs {
    #[arg(long)]
    pub title: String,
    #[arg(long)]
    pub success_criteria: Option<String>,
    #[arg(long)]
    pub due: Option<String>,
    #[arg(long)]
    pub priority: Option<String>,
}

#[derive(Args)]
pub struct ItemAddWithGoalArgs {
    #[arg(long)]
    pub goal_id: String,
    #[arg(long)]
    pub title: String,
    #[arg(long)]
    pub success_criteria: String,
    #[arg(long)]
    pub due: Option<String>,
    #[arg(long)]
    pub priority: Option<String>,
}

#[derive(Args)]
pub struct ActionAddArgs {
    #[arg(long)]
    pub goal_id: String,
    #[arg(long)]
    pub milestone_id: Option<String>,
    #[arg(long)]
    pub title: String,
    #[arg(long)]
    pub success_criteria: String,
    #[arg(long)]
    pub due: Option<String>,
    #[arg(long)]
    pub priority: Option<String>,
}

#[derive(Args)]
pub struct ItemUpdateArgs {
    #[arg(long)]
    pub id: String,
    #[arg(long)]
    pub title: Option<String>,
    #[arg(long)]
    pub description: Option<String>,
    #[arg(long)]
    pub success_criteria: Option<String>,
    #[arg(long)]
    pub due: Option<String>,
    #[arg(long)]
    pub target_value: Option<f64>,
    #[arg(long)]
    pub target_units: Option<String>,
    #[arg(long)]
    pub status: Option<String>,
    #[arg(long)]
    pub notes: Option<String>,
    #[arg(long)]
    pub priority: Option<String>,
}

#[derive(Args)]
pub struct IdeaAddArgs {
    #[arg(long)]
    pub title: String,
}

#[derive(Args)]
pub struct CompleteArgs {
    #[arg(long)]
    pub id: String,
}

#[derive(Args)]
pub struct ArchiveArgs {
    #[arg(long)]
    pub id: String,
}

#[derive(Args)]
pub struct SettingsSetArgs {
    #[arg(long)]
    pub key: String,
    #[arg(long)]
    pub value: String,
    #[arg(long = "type")]
    pub value_type: String,
}

#[derive(Args)]
pub struct SettingsDeleteArgs {
    #[arg(long)]
    pub key: String,
}
