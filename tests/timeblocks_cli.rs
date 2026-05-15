use chrono::Local;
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

fn created_id(output: &Output) -> Option<String> {
    let stdout = String::from_utf8_lossy(&output.stdout);
    stdout.lines().map(str::trim).find_map(|line| line.strip_prefix("Created timeblock ").map(str::to_string))
}

#[test]
fn timeblocks_add_update_delete_and_show_day_schedule() {
    let home = new_home("timeblocks-flow");
    let today = Local::now().date_naive().format("%Y-%m-%d").to_string();
    let add = run(
        &home,
        &[
            "timeblocks",
            "add",
            "--title",
            "Deep work",
            "--date",
            &today,
            "--start-time",
            "10:00",
            "--end-time",
            "11:00",
            "--entity-type",
            "ACTION",
            "--entity-id",
            "01HZZZZZZZZZZZZZZZZZZZZZZZ",
            "--is-billable",
            "--billable-rate",
            "150",
            "--description",
            "Focused session",
            "--notes",
            "Ship it",
        ],
    );
    assert!(add.status.success(), "{}", String::from_utf8_lossy(&add.stderr));

    let timeblock_id = created_id(&add).unwrap_or_default();
    assert!(!timeblock_id.is_empty());

    let update = run(
        &home,
        &[
            "timeblocks",
            "update",
            "--id",
            &timeblock_id,
            "--title",
            "Deep work updated",
            "--end-time",
            "11:30",
            "--billable-rate",
            "175",
        ],
    );
    assert!(update.status.success(), "{}", String::from_utf8_lossy(&update.stderr));

    let show = run(&home, &["timeblocks", "show", "--date", &today]);
    assert!(show.status.success(), "{}", String::from_utf8_lossy(&show.stderr));
    let show_stdout = String::from_utf8_lossy(&show.stdout);
    let now_time = Local::now().format("%H:%M").to_string();
    assert!(show_stdout.contains("NOW"), "{show_stdout}");
    assert!(show_stdout.contains(&now_time), "{show_stdout}");
    assert!(show_stdout.contains("10:00-11:30") || show_stdout.contains("10:00-11:30"), "{show_stdout}");
    assert!(show_stdout.contains("$175/hr"), "{show_stdout}");

    let delete = run(&home, &["timeblocks", "delete", "--id", &timeblock_id]);
    assert!(delete.status.success(), "{}", String::from_utf8_lossy(&delete.stderr));

    let _ = fs::remove_dir_all(home);
}

#[test]
fn timeblocks_show_defaults_to_current_day() {
    let home = new_home("timeblocks-default-date");
    let today = Local::now().date_naive().format("%Y-%m-%d").to_string();
    let _ = run(
        &home,
        &[
            "timeblocks",
            "add",
            "--title",
            "Daily planning",
            "--date",
            &today,
            "--start-time",
            "09:00",
            "--end-time",
            "09:30",
            "--entity-type",
            "IDEA",
            "--entity-id",
            "01HYYYYYYYYYYYYYYYYYYYYYYY",
        ],
    );

    let show = run(&home, &["timeblocks", "show"]);
    assert!(show.status.success(), "{}", String::from_utf8_lossy(&show.stderr));
    let stdout = String::from_utf8_lossy(&show.stdout);
    assert!(stdout.contains(&today), "{stdout}");
    assert!(stdout.contains("NOW"), "{stdout}");

    let _ = fs::remove_dir_all(home);
}

#[test]
fn timeblocks_list_defaults_to_current_day() {
    let home = new_home("timeblocks-list-default-date");
    let today = Local::now().date_naive().format("%Y-%m-%d").to_string();
    let _ = run(
        &home,
        &[
            "timeblocks",
            "add",
            "--title",
            "List me",
            "--date",
            &today,
            "--start-time",
            "14:00",
            "--end-time",
            "14:30",
            "--entity-type",
            "GOAL",
            "--entity-id",
            "01HCCCCCCCCCCCCCCCCCCCCCCCCC",
        ],
    );

    let list = run(&home, &["timeblocks", "list"]);
    assert!(list.status.success(), "{}", String::from_utf8_lossy(&list.stderr));
    let stdout = String::from_utf8_lossy(&list.stdout);
    assert!(stdout.contains("List me"), "{stdout}");
    assert!(stdout.contains(&today), "{stdout}");

    let _ = fs::remove_dir_all(home);
}

#[test]
fn timeblocks_list_honors_date_filter() {
    let home = new_home("timeblocks-list-date-filter");
    let today = Local::now().date_naive();
    let tomorrow = today + chrono::Duration::days(1);
    let today_text = today.format("%Y-%m-%d").to_string();
    let tomorrow_text = tomorrow.format("%Y-%m-%d").to_string();

    let _ = run(
        &home,
        &[
            "timeblocks",
            "add",
            "--title",
            "Today block",
            "--date",
            &today_text,
            "--start-time",
            "10:00",
            "--end-time",
            "10:30",
            "--entity-type",
            "ACTION",
            "--entity-id",
            "01HDDDDDDDDDDDDDDDDDDDDDDDDD",
        ],
    );
    let _ = run(
        &home,
        &[
            "timeblocks",
            "add",
            "--title",
            "Tomorrow block",
            "--date",
            &tomorrow_text,
            "--start-time",
            "11:00",
            "--end-time",
            "11:30",
            "--entity-type",
            "IDEA",
            "--entity-id",
            "01HEEEEEEEEEEEEEEEEEEEEEEEEE",
        ],
    );

    let list = run(&home, &["timeblocks", "list", "--date", &tomorrow_text]);
    assert!(list.status.success(), "{}", String::from_utf8_lossy(&list.stderr));
    let stdout = String::from_utf8_lossy(&list.stdout);
    assert!(stdout.contains("Tomorrow block"), "{stdout}");
    assert!(!stdout.contains("Today block"), "{stdout}");

    let _ = fs::remove_dir_all(home);
}

#[test]
fn timeblocks_reject_invalid_entity_type() {
    let home = new_home("timeblocks-entity-type");
    let today = Local::now().date_naive().format("%Y-%m-%d").to_string();
    let output = run(
        &home,
        &[
            "timeblocks",
            "add",
            "--title",
            "Invalid",
            "--date",
            &today,
            "--start-time",
            "10:00",
            "--end-time",
            "11:00",
            "--entity-type",
            "MEMORY",
            "--entity-id",
            "01HAAAAAAAAAAAAAAAAAAAAAAAAA",
        ],
    );
    assert!(!output.status.success());
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert!(stderr.contains("entity_type"), "{stderr}");

    let _ = fs::remove_dir_all(home);
}

#[test]
fn timeblocks_reject_end_before_start() {
    let home = new_home("timeblocks-time-range");
    let today = Local::now().date_naive().format("%Y-%m-%d").to_string();
    let output = run(
        &home,
        &[
            "timeblocks",
            "add",
            "--title",
            "Invalid",
            "--date",
            &today,
            "--start-time",
            "11:00",
            "--end-time",
            "10:00",
            "--entity-type",
            "GOAL",
            "--entity-id",
            "01HBBBBBBBBBBBBBBBBBBBBBBBBB",
        ],
    );
    assert!(!output.status.success());
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert!(stderr.contains("end_time"), "{stderr}");

    let _ = fs::remove_dir_all(home);
}
