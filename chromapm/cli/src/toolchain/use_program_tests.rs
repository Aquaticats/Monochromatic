//! What:
//! The unit tests of the switch's parts that need no installed tool:
//! the UTC moment's spelling,
//! the switch record's JSON,
//! the build folder's name
//! and what the build's `--version` answer becomes.
//! Why:
//! Each part has a wrong answer a fixture would hide,
//! and these controls hold the exact text and the exact refusals.

use std::path::PathBuf;

use super::super::runner::{
    RunOutcome,
    RunRequest,
    Runner,
    TheEndOfAProgram,
};
use super::the_build_copy::{
    BuildUseRecord,
    build_folder_name,
    copy_the_program,
    format_utc_timestamp,
    parse_record,
    render_record,
    what_the_build_says_about_itself,
};
use super::the_installed_program::released_target_from_archive;
use super::the_program_switch::BuildRun;

/// A runner that answers every request with the version lines this test sets.
struct AStandInRunner {
    stdout: String,
    stderr: String,
    code: i32,
    end: TheEndOfAProgram,
}

impl AStandInRunner {
    fn answering(
        stdout: &str,
        stderr: &str,
    ) -> AStandInRunner {
        return AStandInRunner {
            stdout: stdout.to_string(),
            stderr: stderr.to_string(),
            code: 0,
            end: TheEndOfAProgram::EndedOnItsOwn,
        };
    }
}

impl Runner for AStandInRunner {
    fn run(
        &self,
        _request: &RunRequest,
    ) -> RunOutcome {
        return RunOutcome {
            stdout: self.stdout.clone(),
            stderr: self.stderr.clone(),
            code: self.code,
            end: self.end,
        };
    }
}

#[test]
fn the_epoch_and_one_billion_seconds_name_the_utc_moment_to_the_second() {
    assert_eq!(format_utc_timestamp(0), "1970-01-01T00:00:00Z");
    assert_eq!(format_utc_timestamp(1_000_000_000), "2001-09-09T01:46:40Z");
}

#[test]
fn an_archive_url_names_the_folder_the_released_program_is_in() {
    let program = "demo-tool";
    assert_eq!(
        released_target_from_archive(
            "https://github.com/Aquaticats/Monochromatic/releases/download/tag/demo-tool-1.0.0-x86_64-unknown-linux-gnu.tar.gz",
            program,
        ),
        Some(PathBuf::from(
            "demo-tool-1.0.0-x86_64-unknown-linux-gnu/demo-tool"
        ))
    );
    assert_eq!(
        released_target_from_archive(
            "https://github.com/Aquaticats/Monochromatic/releases/download/tag/demo-tool-1.0.0-x86_64-pc-windows-msvc.zip",
            program,
        ),
        Some(PathBuf::from(
            "demo-tool-1.0.0-x86_64-pc-windows-msvc/demo-tool"
        ))
    );
    assert_eq!(
        released_target_from_archive(
            "https://example.invalid/demo-tool-1.0.0-linux-x64.AppImage",
            program,
        ),
        None
    );
}

#[test]
fn a_failed_copy_leaves_no_build_folder_behind() {
    let directory = crate::test_scratch::scratch();
    let version_dir: PathBuf = directory.path().join("version");
    std::fs::create_dir_all(&version_dir).expect("make the version folder");
    let missing: PathBuf = directory.path().join("missing-program");
    let outcome = copy_the_program(&version_dir, "demo-tool", "1.0.0", &missing, 1_000_000_000);
    assert!(outcome.is_err(), "a missing source cannot be copied");
    let left: Vec<PathBuf> = std::fs::read_dir(&version_dir)
        .expect("read the version folder")
        .flatten()
        .map(|entry| return entry.path())
        .collect();
    assert!(
        left.is_empty(),
        "the empty build folder is removed when the copy fails: {left:?}"
    );
}

#[test]
fn a_build_folder_names_the_program_version_seconds_and_process_id() {
    let name: String = build_folder_name("demo-tool", "1.0.0", 1_000_000_000);
    assert_eq!(
        name,
        format!("demo-tool-1.0.0-built-1000000000-{}", std::process::id())
    );
}

#[test]
fn a_record_round_trips_through_its_json() {
    let record = BuildUseRecord {
        tool: String::from("cargo:monochromatic-demo-tool"),
        version: String::from("1.0.0"),
        program: String::from("demo-tool"),
        build_folder: String::from("demo-tool-1.0.0-built-1798746312-7"),
        switched_at: String::from("2026-12-31T19:45:12Z"),
        self_description: String::from("demo-tool 9.9.9 build"),
    };
    let text: String = render_record(&record);
    assert_eq!(parse_record(&text), Some(record));
    assert_eq!(parse_record("not json"), None);
    assert_eq!(parse_record("{}"), None);
}

#[test]
fn what_the_build_says_joins_both_streams_and_names_a_silent_build_as_empty() {
    let directory = crate::test_scratch::scratch();
    let program: PathBuf = directory.path().join("a-program");
    std::fs::write(&program, b"#!/bin/sh\n").expect("write program");
    let stdout_only = AStandInRunner::answering("demo-tool 9.9.9 build\n", "");
    assert_eq!(
        what_the_build_says_about_itself(&stdout_only, &program),
        Ok(String::from("demo-tool 9.9.9 build"))
    );
    let both = AStandInRunner::answering(
        "git version 2.98.0\n",
        "monochromatic-git-policy-cli 0.6.1, shadowing git\n",
    );
    assert_eq!(
        what_the_build_says_about_itself(&both, &program),
        Ok(String::from(
            "git version 2.98.0; monochromatic-git-policy-cli 0.6.1, shadowing git"
        ))
    );
    let silent = AStandInRunner::answering("", "\n\n");
    assert_eq!(
        what_the_build_says_about_itself(&silent, &program),
        Ok(String::new())
    );
}

#[test]
fn a_build_the_system_cannot_start_refuses_with_the_systems_own_words() {
    let directory = crate::test_scratch::scratch();
    let program: PathBuf = directory.path().join("a-program");
    let cannot_start = AStandInRunner {
        stdout: String::new(),
        stderr: String::from("cannot start the-program: Exec format error (os error 8)"),
        code: 1,
        end: TheEndOfAProgram::CouldNotStart,
    };
    assert_eq!(
        what_the_build_says_about_itself(&cannot_start, &program),
        Err(String::from(
            "cannot start the-program: Exec format error (os error 8)"
        ))
    );
}

#[test]
fn a_build_that_starts_and_ends_nonzero_is_a_build_that_starts() {
    let directory = crate::test_scratch::scratch();
    let program: PathBuf = directory.path().join("a-program");
    let exits_nonzero = AStandInRunner {
        stdout: String::new(),
        stderr: String::from("demo-tool 9.9.9 build"),
        code: 2,
        end: TheEndOfAProgram::EndedOnItsOwn,
    };
    assert_eq!(
        what_the_build_says_about_itself(&exits_nonzero, &program),
        Ok(String::from("demo-tool 9.9.9 build"))
    );
}

#[test]
fn a_build_run_names_the_moment_and_what_the_build_said() {
    let run = BuildRun {
        switched_at: String::from("2026-12-31T19:45:12Z"),
        self_description: String::from("demo-tool 9.9.9 build"),
    };
    assert_eq!(
        run.sentence(),
        "runs a build switched at 2026-12-31T19:45:12Z: demo-tool 9.9.9 build"
    );
    let silent = BuildRun {
        switched_at: String::from("2026-12-31T19:45:12Z"),
        self_description: String::new(),
    };
    assert_eq!(
        silent.sentence(),
        "runs a build switched at 2026-12-31T19:45:12Z"
    );
}
