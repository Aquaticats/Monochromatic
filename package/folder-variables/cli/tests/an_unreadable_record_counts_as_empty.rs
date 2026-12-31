//! What:
//! Runs apply with a record that cannot be read.
//! Why:
//! An unreadable record counts as empty and the terminal says so once.

use monochromatic_empty_home as _;

mod common;

use std::path::PathBuf;
use std::process::Command;

use common::{
    World,
    folder,
    world,
    write_project,
};

const ALLOWED: &str = r#"{
  "allowed": [
    { "name": ["HCLOUD_LOCATION"], "value": ["[a-z]{3}[0-9]"], "in": ["~/work/.*"] }
  ]
}"#;

#[test]
fn an_unreadable_record_counts_as_empty_and_is_named_once() {
    let world: World = world(Some(ALLOWED));
    let project: PathBuf = folder(&world, "work/proj");
    write_project(&project, r#"{ "HCLOUD_LOCATION": "nbg1" }"#);
    let mut command = Command::new(&world.binary);
    command.arg("apply");
    command.arg("--shell=bash");
    command.arg(format!("--folder={}", project.display()));
    command.current_dir(&project);
    command.env_clear();
    command.env("HOME", &world.home);
    command.env("XDG_CONFIG_HOME", world.home.join(".config"));
    command.env("PATH", format!("{}:/usr/bin:/bin", world.bin.display()));
    command.env("LANG", "C.UTF-8");
    command.env("FOLDER_VARIABLES_RECORD", "{not a record");
    let output = command.output().expect("run apply");
    let script: String = String::from_utf8_lossy(&output.stdout).into_owned();
    let errors: String = String::from_utf8_lossy(&output.stderr).into_owned();
    assert!(script.contains("export HCLOUD_LOCATION='nbg1'"), "{script}");
    assert_eq!(
        errors.matches("FOLDER_VARIABLES_RECORD").count(),
        1,
        "{errors}"
    );
    assert!(errors.contains("treated as empty"), "{errors}");
    assert_eq!(output.status.code(), Some(0), "{errors}");
}

/// What:
/// Runs apply for bash in a project,
/// with one variable of the terminal set to these bytes,
/// and answers what it printed for the shell and what it said.
/// Why:
/// The tests below differ only in that variable.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function applyWith(world: World, project: string, name: string, value: Buffer): [script: string, errors: string]
/// ```
fn apply_with(
    world: &World,
    project: &std::path::Path,
    name: &str,
    value: &std::ffi::OsStr,
) -> (String, String) {
    let mut command = Command::new(&world.binary);
    command.arg("apply");
    command.arg("--shell=bash");
    command.arg(format!("--folder={}", project.display()));
    command.current_dir(project);
    command.env_clear();
    command.env("HOME", &world.home);
    command.env("XDG_CONFIG_HOME", world.home.join(".config"));
    command.env("PATH", format!("{}:/usr/bin:/bin", world.bin.display()));
    command.env("LANG", "C.UTF-8");
    command.env(name, value);
    let output = command.output().expect("run apply");
    return (
        String::from_utf8_lossy(&output.stdout).into_owned(),
        String::from_utf8_lossy(&output.stderr).into_owned(),
    );
}

/// What:
/// A record whose name is a command counts as unreadable.
/// Why:
/// The shell runs what apply prints,
/// so a name that is no name of a variable must never get there.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expect(script).not.toContain('touch');
/// ```
#[test]
fn a_record_that_names_a_command_never_reaches_the_shell() {
    let world: World = world(Some(ALLOWED));
    let project: PathBuf = folder(&world, "work/proj");
    write_project(&project, r#"{ "HCLOUD_LOCATION": "nbg1" }"#);
    let record: &str = r#"{"variables":[{"name":"A; touch made-by-a-record; B","before":"x","mode":"append","value":"y","text":"y","separator":":"}]}"#;
    let (script, errors) = apply_with(
        &world,
        &project,
        "FOLDER_VARIABLES_RECORD",
        std::ffi::OsStr::new(record),
    );
    assert!(!script.contains("touch"), "{script}");
    assert!(script.contains("export HCLOUD_LOCATION='nbg1'"), "{script}");
    assert!(errors.contains("treated as empty"), "{errors}");
}

/// What:
/// A variable whose value now is no text stays as it is.
/// Why:
/// The record is text,
/// so the program could not put such a value back when the person leaves.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expect(script).not.toContain('HCLOUD_LOCATION');
/// ```
#[test]
fn a_value_that_is_no_text_is_left_alone() {
    let world: World = world(Some(ALLOWED));
    let project: PathBuf = folder(&world, "work/proj");
    write_project(&project, r#"{ "HCLOUD_LOCATION": "nbg1" }"#);
    let bytes: &std::ffi::OsStr = std::os::unix::ffi::OsStrExt::from_bytes(b"caf\xe9");
    let (script, errors) = apply_with(&world, &project, "HCLOUD_LOCATION", bytes);
    assert!(!script.contains("HCLOUD_LOCATION"), "{script}");
    assert!(
        errors.contains("\"HCLOUD_LOCATION\" is not set"),
        "{errors}"
    );
}
