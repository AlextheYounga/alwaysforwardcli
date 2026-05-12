mod cli;
mod commands;
mod config;
mod db;
mod error;
mod models;
mod schema;
mod sync;

use clap::Parser;
use cli::{Cli, Command};
use commands::handle_command;
use config::AppPaths;
use db::open_connection;
use error::AppError;
use schema::ensure_schema;
use std::process::exit;
use sync::{has_conflict, run_sync_worker, spawn_sync_worker};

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
