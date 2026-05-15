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

fn first_id(output: &Output) -> Option<String> {
    let stdout = String::from_utf8_lossy(&output.stdout);
    stdout
        .lines()
        .map(str::trim)
        .find(|line| !line.is_empty() && !line.starts_with("id "))
        .and_then(|line| line.split_whitespace().next())
        .map(str::to_string)
}

fn assert_columns(output: &Output, present: &[&str], hidden: &[&str]) {
    let stdout = String::from_utf8_lossy(&output.stdout);

    for column in present {
        assert!(stdout.contains(column), "expected column '{column}' in output:\n{stdout}");
    }

    for column in hidden {
        assert!(!stdout.contains(column), "did not expect column '{column}' in output:\n{stdout}");
    }
}

#[test]
fn milestones_actions_burns_and_ideas_support_full_cli_flow() {
    let home = new_home("entity-flow");

    let goal_output = run(&home, &["goals", "add", "--title", "goal", "--success-criteria", "done"]);
    assert!(goal_output.status.success());

    let goals_list = run(&home, &["goals", "list"]);
    assert!(goals_list.status.success());
    assert_columns(
        &goals_list,
        &["id", "title", "due_date", "completed_date", "target_value", "target_units", "status", "priority"],
        &["description", "notes", "success_criteria", "created_at", "updated_at"],
    );
    let goal_id = first_id(&goals_list).unwrap_or_default();
    assert!(!goal_id.is_empty());

    let milestone_add =
        run(&home, &["milestones", "add", "--goal-id", &goal_id, "--title", "ms", "--success-criteria", "done"]);
    assert!(milestone_add.status.success());
    let milestone_list = run(&home, &["milestones", "list"]);
    assert!(milestone_list.status.success());
    assert_columns(
        &milestone_list,
        &["id", "goal_id", "title", "due_date", "completed_date", "target_value", "target_units", "status", "priority"],
        &["description", "notes", "success_criteria", "created_at", "updated_at"],
    );
    let milestone_id = first_id(&milestone_list).unwrap_or_default();
    assert!(!milestone_id.is_empty());

    let milestone_update =
        run(&home, &["milestones", "update", "--id", &milestone_id, "--description", "updated", "--notes", "note"]);
    assert!(milestone_update.status.success());

    let milestone_complete = run(&home, &["milestones", "complete", "--id", &milestone_id]);
    assert!(milestone_complete.status.success());

    let action_add = run(
        &home,
        &[
            "actions",
            "add",
            "--goal-id",
            &goal_id,
            "--milestone-id",
            &milestone_id,
            "--title",
            "act",
            "--success-criteria",
            "done",
        ],
    );
    assert!(action_add.status.success());
    let action_list = run(&home, &["actions", "list"]);
    assert!(action_list.status.success());
    assert_columns(
        &action_list,
        &[
            "id",
            "goal_id",
            "milestone_id",
            "title",
            "due_date",
            "completed_date",
            "target_value",
            "target_units",
            "status",
            "priority",
        ],
        &["description", "notes", "success_criteria", "created_at", "updated_at"],
    );
    let action_id = first_id(&action_list).unwrap_or_default();
    assert!(!action_id.is_empty());

    let action_update =
        run(&home, &["actions", "update", "--id", &action_id, "--description", "updated", "--notes", "note"]);
    assert!(action_update.status.success());

    let action_complete = run(&home, &["actions", "complete", "--id", &action_id]);
    assert!(action_complete.status.success());

    let burn_add =
        run(&home, &["burns", "add", "--title", "burn", "--description", "burn desc", "--notes", "burn note"]);
    assert!(burn_add.status.success());
    let burn_list = run(&home, &["burns", "list"]);
    assert!(burn_list.status.success());
    assert_columns(
        &burn_list,
        &["id", "title", "due_date", "completed_date", "target_value", "target_units", "status", "priority"],
        &["description", "notes", "success_criteria", "created_at", "updated_at"],
    );
    let burn_id = first_id(&burn_list).unwrap_or_default();
    assert!(!burn_id.is_empty());

    let burn_update =
        run(&home, &["burns", "update", "--id", &burn_id, "--description", "updated", "--success-criteria", "done"]);
    assert!(burn_update.status.success());

    let burn_complete = run(&home, &["burns", "complete", "--id", &burn_id]);
    assert!(burn_complete.status.success());

    let idea_add = run(
        &home,
        &[
            "ideas",
            "add",
            "--title",
            "idea",
            "--description",
            "idea desc",
            "--status",
            "ACTIVE",
            "--notes",
            "idea note",
        ],
    );
    assert!(idea_add.status.success());
    let idea_list = run(&home, &["ideas", "list"]);
    assert!(idea_list.status.success());
    assert_columns(&idea_list, &["id", "title", "status"], &["description", "notes", "created_at", "updated_at"]);
    let idea_id = first_id(&idea_list).unwrap_or_default();
    assert!(!idea_id.is_empty());

    let idea_update = run(&home, &["ideas", "update", "--id", &idea_id, "--description", "updated", "--notes", "note"]);
    assert!(idea_update.status.success());

    let idea_archive = run(&home, &["ideas", "archive", "--id", &idea_id]);
    assert!(idea_archive.status.success());

    let action_delete = run(&home, &["actions", "delete", "--id", &action_id]);
    assert!(action_delete.status.success());
    let milestone_delete = run(&home, &["milestones", "delete", "--id", &milestone_id]);
    assert!(milestone_delete.status.success());
    let burn_delete = run(&home, &["burns", "delete", "--id", &burn_id]);
    assert!(burn_delete.status.success());
    let idea_delete = run(&home, &["ideas", "delete", "--id", &idea_id]);
    assert!(idea_delete.status.success());

    let _ = fs::remove_dir_all(home);
}
