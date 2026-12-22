//! Run the real start-probe CLI binary with one case's fixed environment.

use crate::folder::CaseFolder;
use crate::support::ReferenceCase;
use std::process::{
    Command,
    Output,
};

/// Run the real CLI binary with one case's arguments and fixed environment.
pub fn run_cli(
    test_case: &ReferenceCase,
    folder: &CaseFolder,
) -> Output {
    let case_text: String = folder.path().to_string_lossy().into_owned();
    let mut command: Command = Command::new(env!("CARGO_BIN_EXE_check_guest_start_probe"));
    for word in &test_case.argv {
        command.arg(word.replace("<case>", case_text.as_str()));
    }
    command.current_dir(folder.path());
    command.env_clear();
    for (name, value) in &folder.environment {
        command.env(name, value);
    }
    return command.output().expect("start-probe CLI binary starts");
}
