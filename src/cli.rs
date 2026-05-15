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
    Import(ImportArgs),
    Push,
    Pull,
    Goals(ItemCommand),
    Milestones(ItemCommandWithGoal),
    Actions(ActionCommand),
    Burns(ItemCommand),
    Ideas(IdeaCommand),
    Timeblocks(TimeblockCommand),
    Settings(SettingsCommand),
    Memory(MemoryCommand),
}

#[derive(Args)]
#[expect(clippy::struct_excessive_bools, reason = "flags map directly to import CLI switches")]
pub struct ImportArgs {
    #[arg(long)]
    pub from: String,
    #[arg(long)]
    pub dry_run: bool,
    #[arg(long)]
    pub strict: bool,
    #[arg(long)]
    pub replace: bool,
    #[arg(long, default_value_t = true, action = clap::ArgAction::Set)]
    pub backup_db: bool,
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

#[derive(Args)]
pub struct TimeblockCommand {
    #[command(subcommand)]
    pub action: TimeblockAction,
}

#[derive(Subcommand)]
pub enum TimeblockAction {
    Add(TimeblockAddArgs),
    Update(TimeblockUpdateArgs),
    Delete(CompleteArgs),
    List(TimeblockShowArgs),
    Show(TimeblockShowArgs),
}

#[derive(Subcommand)]
pub enum IdeaAction {
    Add(IdeaAddArgs),
    Update(IdeaUpdateArgs),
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
pub struct MemoryCommand {
    #[command(subcommand)]
    pub action: MemoryAction,
}

#[derive(Subcommand)]
pub enum MemoryAction {
    Store(MemoryStoreArgs),
    Recall(MemoryRecallArgs),
    Get(MemoryGetArgs),
    List(MemoryListArgs),
    Delete(MemoryDeleteArgs),
}

#[derive(Args)]
pub struct ItemAddArgs {
    #[arg(long)]
    pub title: String,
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
pub struct ItemAddWithGoalArgs {
    #[arg(long)]
    pub goal_id: String,
    #[arg(long)]
    pub title: String,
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
pub struct ActionAddArgs {
    #[arg(long)]
    pub goal_id: String,
    #[arg(long)]
    pub milestone_id: Option<String>,
    #[arg(long)]
    pub title: String,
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
pub struct TimeblockAddArgs {
    #[arg(long)]
    pub title: String,
    #[arg(long)]
    pub date: String,
    #[arg(long)]
    pub start_time: String,
    #[arg(long)]
    pub end_time: String,
    #[arg(long)]
    pub entity_type: String,
    #[arg(long)]
    pub entity_id: String,
    #[arg(long)]
    pub description: Option<String>,
    #[arg(long)]
    pub notes: Option<String>,
    #[arg(long)]
    pub is_billable: bool,
    #[arg(long)]
    pub billable_rate: Option<f64>,
}

#[derive(Args)]
pub struct TimeblockUpdateArgs {
    #[arg(long)]
    pub id: String,
    #[arg(long)]
    pub title: Option<String>,
    #[arg(long)]
    pub date: Option<String>,
    #[arg(long)]
    pub start_time: Option<String>,
    #[arg(long)]
    pub end_time: Option<String>,
    #[arg(long)]
    pub entity_type: Option<String>,
    #[arg(long)]
    pub entity_id: Option<String>,
    #[arg(long)]
    pub description: Option<String>,
    #[arg(long)]
    pub notes: Option<String>,
    #[arg(long)]
    pub is_billable: Option<bool>,
    #[arg(long)]
    pub billable_rate: Option<f64>,
}

#[derive(Args)]
pub struct TimeblockShowArgs {
    #[arg(long)]
    pub date: Option<String>,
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
    #[arg(long)]
    pub description: Option<String>,
    #[arg(long)]
    pub status: Option<String>,
    #[arg(long)]
    pub notes: Option<String>,
}

#[derive(Args)]
pub struct IdeaUpdateArgs {
    #[arg(long)]
    pub id: String,
    #[arg(long)]
    pub title: Option<String>,
    #[arg(long)]
    pub description: Option<String>,
    #[arg(long)]
    pub status: Option<String>,
    #[arg(long)]
    pub notes: Option<String>,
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

#[derive(Args)]
pub struct MemoryStoreArgs {
    #[arg(long)]
    pub key: String,
    #[arg(long)]
    pub content: String,
    #[arg(long = "tag")]
    pub tags: Vec<String>,
}

#[derive(Args)]
pub struct MemoryRecallArgs {
    #[arg(long)]
    pub query: String,
    #[arg(long)]
    pub tag: Option<String>,
    #[arg(long, default_value_t = 10)]
    pub limit: i64,
}

#[derive(Args)]
pub struct MemoryGetArgs {
    #[arg(long)]
    pub key: String,
}

#[derive(Args)]
pub struct MemoryListArgs {
    #[arg(long)]
    pub tag: Option<String>,
}

#[derive(Args)]
pub struct MemoryDeleteArgs {
    #[arg(long)]
    pub key: String,
}
