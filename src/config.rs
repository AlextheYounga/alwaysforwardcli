use crate::error::AppError;
use std::env;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

pub const GITIGNORE_CONTENT: &str = include_str!("assets/gitignore.txt");

#[derive(Clone, Debug)]
pub struct AppPaths {
    pub root: PathBuf,
    pub db_path: PathBuf,
    pub json_path: PathBuf,
}

impl AppPaths {
    pub fn resolve() -> Result<Self, AppError> {
        let root = if let Some(custom) = env::var_os("ALWAYSFORWARD_HOME") {
            PathBuf::from(custom)
        } else if let Some(home) = env::var_os("HOME") {
            PathBuf::from(home).join(".config").join("alwaysforward")
        } else {
            return Err(AppError::InvalidInput("HOME is not set".to_string()));
        };

        Ok(Self { db_path: root.join("alwaysforward.db"), json_path: root.join("db.json"), root })
    }

    pub fn init_layout(&self) -> Result<(), AppError> {
        fs::create_dir_all(&self.root)?;
        let gitignore_path = self.root.join(".gitignore");
        if !gitignore_path.exists() {
            fs::write(gitignore_path, GITIGNORE_CONTENT)?;
        }
        ensure_git_repo(&self.root)?;
        Ok(())
    }
}

fn ensure_git_repo(root: &Path) -> Result<(), AppError> {
    if root.join(".git").exists() {
        return Ok(());
    }
    let status = Command::new("git")
        .arg("-C")
        .arg(root)
        .arg("init")
        .arg("-b")
        .arg("master")
        .status()
        .map_err(|e| AppError::InvalidInput(format!("git init failed: {e}")))?;
    if status.success() {
        return Ok(());
    }
    Err(AppError::InvalidInput("failed to initialize git repo".to_string()))
}
