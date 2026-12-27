//! What:
//! Runs apply with a record that cannot be read.
//! Why:
//! An unreadable record counts as empty and the terminal says so once.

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
