//! What:
//! The unit tests of the switch's parts that need no installed tool:
//! the UTC moment's spelling,
//! the switch record's JSON,
//! the check of a program file
//! and what the build's `--version` answer becomes.
//! Why:
//! Each part has a wrong answer a fixture would hide,
//! and these controls hold the exact text and the exact refusals.

use std::path::PathBuf;

use super::a_program_this_machine_can_start::a_program_this_machine_can_start;
use super::the_build_copy::{
    BuildUseRecord,
    compact_stamp,
    format_utc_timestamp,
    parse_record,
    render_record,
    what_the_build_says_about_itself,
};
use super::the_program_switch::BuildRun;
use super::super::runner::{
    RunOutcome,
    RunRequest,
    Runner,
    TheEndOfAProgram,
};

/// A runner that answers every request with the version lines this test sets.
struct AStandInRunner {
    stdout: String,
    stderr: String,
}

impl Runner for AStandInRunner {
    fn run(
        &self,
        _request: &RunRequest,
    ) -> RunOutcome {
        return RunOutcome {
            stdout: self.stdout.clone(),
            stderr: self.stderr.clone(),
            code: 0,
            end: TheEndOfAProgram::EndedOnItsOwn,
        };
    }
}

#[test]
fn the_epoch_and_one_billion_seconds_name_the_utc_moment_to_the_second() {
    assert_eq!(format_utc_timestamp(0), "1970-01-01T00:00:00Z");
    assert_eq!(format_utc_timestamp(1_000_000_000), "2001-09-09T01:46:40Z");
}

#[test]
fn the_compact_stamp_keeps_letters_and_digits_alone() {
    assert_eq!(
        compact_stamp("2026-12-31T19:45:12Z"),
        "20261231T194512Z"
    );
}

#[test]
fn a_record_round_trips_through_its_json() {
    let record = BuildUseRecord {
        tool: String::from("cargo:monochromatic-demo-tool"),
        version: String::from("1.0.0"),
        program: String::from("demo-tool"),
        released_target: String::from("inner/demo-tool"),
        build_folder: String::from("demo-tool-1.0.0-from-main-20261231T194512Z-7"),
        switched_at: String::from("2026-12-31T19:45:12Z"),
        self_description: String::from("demo-tool 9.9.9 build"),
    };
    let text: String = render_record(&record);
    assert_eq!(parse_record(&text), Some(record));
    assert_eq!(parse_record("not json"), None);
    assert_eq!(parse_record("{}"), None);
}

#[test]
fn a_script_with_an_interpreter_and_a_compiled_program_for_this_machine_are_accepted() {
    let directory = crate::test_scratch::scratch();
    let script = directory.path().join("a-script");
    std::fs::write(&script, b"#!/bin/sh\necho ok\n").expect("write script");
    assert_eq!(a_program_this_machine_can_start(&script), Ok(()));
    let text = directory.path().join("notes.txt");
    std::fs::write(&text, b"just words\n").expect("write text");
    assert!(a_program_this_machine_can_start(&text).is_err());
    let missing = directory.path().join("missing-interpreter");
    std::fs::write(&missing, b"#!/nonexistent/interpreter\n").expect("write script");
    assert!(a_program_this_machine_can_start(&missing).is_err());
    assert!(a_program_this_machine_can_start(directory.path()).is_err());
}

#[cfg(target_os = "linux")]
fn an_elf_for_machine(machine: u16) -> Vec<u8> {
    let mut bytes: Vec<u8> = vec![0; 64];
    bytes[..4].copy_from_slice(b"\x7fELF");
    bytes[4] = 2;
    bytes[5] = 1;
    bytes[18..20].copy_from_slice(&machine.to_le_bytes());
    return bytes;
}

#[cfg(target_os = "linux")]
#[test]
fn an_elf_program_for_another_processor_and_a_32_bit_one_are_refused() {
    let directory = crate::test_scratch::scratch();
    let current: u16 = [
        (62u16, cfg!(target_arch = "x86_64")),
        (183u16, cfg!(target_arch = "aarch64")),
    ]
    .iter()
    .find(|(_, chosen)| return *chosen)
    .map(|(machine, _)| return *machine)
    .unwrap_or(0);
    let good = directory.path().join("good");
    std::fs::write(&good, an_elf_for_machine(current)).expect("write good ELF");
    if current != 0 {
        assert_eq!(a_program_this_machine_can_start(&good), Ok(()));
    }
    let other: u16 = if current == 62 { 183 } else { 62 };
    let wrong = directory.path().join("wrong");
    std::fs::write(&wrong, an_elf_for_machine(other)).expect("write wrong ELF");
    if current != 0 {
        assert!(a_program_this_machine_can_start(&wrong).is_err());
    }
    let mut narrow: Vec<u8> = an_elf_for_machine(current);
    narrow[4] = 1;
    let short = directory.path().join("short");
    std::fs::write(&short, narrow).expect("write 32-bit ELF");
    assert!(a_program_this_machine_can_start(&short).is_err());
}

#[cfg(not(target_os = "macos"))]
#[test]
fn a_macho_program_is_refused_where_macos_is_not_this_system() {
    let directory = crate::test_scratch::scratch();
    let macho = directory.path().join("a-macho");
    std::fs::write(&macho, [0xcf, 0xfa, 0xed, 0xfe, 0, 0, 0, 0]).expect("write Mach-O");
    assert!(a_program_this_machine_can_start(&macho).is_err());
}

#[test]
fn what_the_build_says_joins_both_streams_and_names_a_silent_build_as_empty() {
    let directory = crate::test_scratch::scratch();
    let program: PathBuf = directory.path().join("a-program");
    std::fs::write(&program, b"#!/bin/sh\n").expect("write program");
    let stdout_only = AStandInRunner {
        stdout: String::from("demo-tool 9.9.9 build\n"),
        stderr: String::new(),
    };
    assert_eq!(
        what_the_build_says_about_itself(&stdout_only, &program),
        "demo-tool 9.9.9 build"
    );
    let both = AStandInRunner {
        stdout: String::from("git version 2.98.0\n"),
        stderr: String::from("monochromatic-git-policy-cli 0.6.1, shadowing git\n"),
    };
    assert_eq!(
        what_the_build_says_about_itself(&both, &program),
        "git version 2.98.0; monochromatic-git-policy-cli 0.6.1, shadowing git"
    );
    let silent = AStandInRunner {
        stdout: String::new(),
        stderr: String::from("\n\n"),
    };
    assert_eq!(what_the_build_says_about_itself(&silent, &program), "");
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
