mod cli;
mod commands;
mod config;
mod db;
mod error;
mod models;
mod schema;
mod sync;

use clap::Parser;
use cli::{Cli, Command, ImportArgs};
use commands::handle_command;
use config::AppPaths;
use db::open_connection;
use error::AppError;
use schema::ensure_schema;
use std::process::exit;
use sync::{ImportMode, ImportOptions, has_conflict, run_import, run_sync_pull, run_sync_push};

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
        Command::Import(args) => import_command(&paths, args).await,
        Command::Push => run_sync_push(&paths).await,
        Command::Pull => run_sync_pull(&paths).await,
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

    let _ = handle_command(&mut connection, command).await?;

    Ok(())
}

async fn import_command(paths: &AppPaths, args: ImportArgs) -> Result<(), AppError> {
    paths.init_layout()?;
    let mut connection = open_connection(paths).await?;
    ensure_schema(&mut connection).await?;

    let mode = if args.replace { ImportMode::Replace } else { ImportMode::Upsert };
    let report = run_import(
        &mut connection,
        paths,
        ImportOptions { from: args.from, dry_run: args.dry_run, strict: args.strict, mode, backup_db: args.backup_db },
    )
    .await?;

    for table in report.tables {
        println!(
            "{:<12} inserted={} updated={} skipped={} errors={}",
            table.table, table.inserted, table.updated, table.skipped, table.errors
        );
    }

    Ok(())
}
