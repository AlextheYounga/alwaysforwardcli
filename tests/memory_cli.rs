use std::env::{current_dir, temp_dir};
use std::fs;
use std::path::PathBuf;
use std::process::{Command, Output, id};

fn bin_path() -> PathBuf {
    let mut path = match current_dir() {
        Ok(current_dir) => current_dir,
        Err(_) => PathBuf::from("."),
    };
    path.push("target");
    path.push("debug");
    path.push("alwaysforward");
    path
}

fn new_home(name: &str) -> PathBuf {
    let dir = temp_dir().join(format!("alwaysforward-{name}-{}", id()));
    let _ = fs::remove_dir_all(&dir);
    let _ = fs::create_dir_all(&dir);
    dir
}

fn run(home: &PathBuf, args: &[&str]) -> Output {
    let output_result = Command::new(bin_path()).args(args).env("ALWAYSFORWARD_HOME", home).output();
    assert!(output_result.is_ok());
    output_result.unwrap_or_else(|_| unreachable!())
}

#[test]
fn memory_store_recall_get_list_delete_flow() {
    let home = new_home("memory-flow");

    let store_output = run(
        &home,
        &[
            "memory",
            "store",
            "--key",
            "user.preferences.editor",
            "--content",
            "Prefers VS Code for Rust",
            "--tag",
            "preference",
            "--tag",
            "dev",
        ],
    );
    assert!(store_output.status.success());

    let recall_output = run(&home, &["memory", "recall", "--query", "editor"]);
    assert!(recall_output.status.success());
    let recall_stdout = String::from_utf8_lossy(&recall_output.stdout);
    assert!(recall_stdout.contains("user.preferences.editor"));
    assert!(recall_stdout.contains("Prefers VS Code for Rust"));
    assert!(recall_stdout.contains("preference"));

    let get_output = run(&home, &["memory", "get", "--key", "user.preferences.editor"]);
    assert!(get_output.status.success());
    let get_stdout = String::from_utf8_lossy(&get_output.stdout);
    assert!(get_stdout.contains("Memory Details"));
    assert!(get_stdout.contains("preference"));
    assert!(get_stdout.contains("dev"));

    let list_output = run(&home, &["memory", "list", "--tag", "dev"]);
    assert!(list_output.status.success());
    let list_stdout = String::from_utf8_lossy(&list_output.stdout);
    assert!(list_stdout.contains("user.preferences.editor"));

    let delete_output = run(&home, &["memory", "delete", "--key", "user.preferences.editor"]);
    assert!(delete_output.status.success());

    let list_after_delete = run(&home, &["memory", "list"]);
    assert!(list_after_delete.status.success());
    let list_after_delete_stdout = String::from_utf8_lossy(&list_after_delete.stdout);
    assert!(list_after_delete_stdout.contains("No memories found."));

    let _ = fs::remove_dir_all(home);
}

#[test]
fn memory_store_rejects_invalid_tag_format() {
    let home = new_home("memory-invalid-tag");

    let store_output = run(
        &home,
        &["memory", "store", "--key", "user.preferences.shell", "--content", "Prefers fish shell", "--tag", "bad-tag"],
    );
    assert!(!store_output.status.success());
    let stderr = String::from_utf8_lossy(&store_output.stderr);
    assert!(stderr.contains("tag must be lowercase alphanumeric with length 1..=30"));

    let _ = fs::remove_dir_all(home);
}
