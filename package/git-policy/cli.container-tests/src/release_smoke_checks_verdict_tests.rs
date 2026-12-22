//! Sidecar tests for the three-route release smoke verdict,
//! source guards and
//! a real archive holding a stand-in executable.

use super::*;
use crate::release_smoke_archive::{
    ARCHIVE_EXECUTABLE_NAME,
    extract_release_archive,
    release_smoke_test_fixture_tests::{
        FixtureEntry,
        FixtureEntryKind,
        ScratchFolder,
        make_release_archive,
    },
};
use crate::release_smoke_running_a_command::run_command;
use serde_json::Value;
use std::path::{
    Path,
    PathBuf,
};
use std::time::Duration;

/// Builds a fake runner that answers as the captured stand-in answers.
fn fake_runner(
    help_line: String,
    help_status: i32,
    stdout_stream: bool,
    zedlet_line: String,
    root_mode_line: String,
) -> impl Fn(&str, &[String]) -> CommandOutcome {
    // `move` owns the captured answers inside the closure.
    return move |program: &str, args: &[String]| -> CommandOutcome {
        // `make` puts one answer line on the selected stream with the given status.
        let make = |line: &str, status: i32| -> CommandOutcome {
            // `format!` appends the newline the TypeScript stand-in prints.
            let text: String = format!("{line}\n");
            // `split` selects which stream receives the line.
            let (stdout, stderr) = if stdout_stream {
                (text, String::new())
            } else {
                (String::new(), text)
            };
            // `CommandOutcome` returns the fake answer.
            return CommandOutcome {
                status,
                stdout,
                stderr,
                timed_out: false,
                problem: None,
            };
        };
        if args.len() == 1 && args[0] == VERSION_WORD {
            if !program.ends_with(ZEDLET_START_NAME) {
                // `String::from` builds the stand-in's wrong-name refusal.
                return CommandOutcome {
                    status: 2,
                    stdout: String::new(),
                    stderr: String::from(
                        "the stand-in was asked for --version under a name that is not the ZED history event\n",
                    ),
                    timed_out: false,
                    problem: None,
                };
            }
            return make(zedlet_line.as_str(), 0);
        }
        if args.last().map(String::as_str) == Some(HELP_WORD) {
            return make(help_line.as_str(), help_status);
        }
        if args.len() == 3 && args[1] == ROOT_MODE_GROUP_WORD && args[2] == VERSION_WORD {
            return make(root_mode_line.as_str(), 0);
        }
        // `String::from` builds the stand-in's wrong-words refusal.
        return CommandOutcome {
            status: 2,
            stdout: String::new(),
            stderr: String::from("the stand-in was asked for words it does not answer\n"),
            timed_out: false,
            problem: None,
        };
    };
}

/// Replays every captured three-route verdict and the missing-file refusal.
#[test]
fn captured_route_verdict_cases_match() {
    // `fixture` loads the captured cases from the pure-checks test module.
    let recorded: Value = super::release_smoke_checks_tests::fixture();
    // `as_array` returns the case list.
    let cases: &Vec<Value> = recorded["cases"].as_array().expect("cases are a list");
    for test_case in cases {
        // `as_str` names the case in messages.
        let name: &str = test_case["name"].as_str().expect("case name is a string");
        // `as_str` selects only the three-route verdict cases.
        let operation: &str = test_case["operation"]
            .as_str()
            .expect("operation is a string");
        if operation != "runReleaseSmokeChecks" {
            continue;
        }
        // `input` holds answers or the missing-file paths.
        let input: &Value = &test_case["input"];
        // `expected` holds the verdict or refusal.
        let expected: &Value = &test_case["expected"];
        // `ScratchFolder::new` gives this case its own fixture folder.
        let folder = ScratchFolder::new(name);
        if input["answers"].is_object() {
            // `write` creates the regular stand-in binary file the checks inspect.
            let binary_path: PathBuf = folder.path.join("monochromatic-git-policy-cli");
            std::fs::write(binary_path.as_path(), b"stand-in\n").expect("stand-in file");
            // `links` is the folder where the ZED link is created.
            let links: PathBuf = folder.path.join("links");
            std::fs::create_dir_all(links.as_path()).expect("links folder");
            // `answers` holds one route answer per field.
            let answers: &Value = &input["answers"];
            // `string` helpers read the captured answer text.
            let help_line: String = answers["helpLine"].as_str().expect("helpLine").to_owned();
            // `as_i64` reads the captured help exit status.
            let help_status: i64 = answers["helpStatus"].as_i64().expect("helpStatus");
            // `as_str` reads the stream name.
            let stdout_stream: bool =
                answers["lineStream"].as_str().expect("lineStream") == "stdout";
            // `as_str` reads the ZED route answer.
            let zedlet_line: String = answers["zedletVersionLine"]
                .as_str()
                .expect("zedletVersionLine")
                .to_owned();
            // `as_str` reads the words route answer.
            let root_mode_line: String = answers["rootModeVersionLine"]
                .as_str()
                .expect("rootModeVersionLine")
                .to_owned();
            // `fake_runner` builds the stand-in callback for this case.
            let runner = fake_runner(
                help_line,
                help_status as i32,
                stdout_stream,
                zedlet_line,
                root_mode_line,
            );
            // `as_str` reads the optional expected release.
            let expected_version: Option<&str> = input["expectedVersion"].as_str();
            // `run_release_smoke_checks` is the verdict behavior under test.
            let verdict = run_release_smoke_checks(
                binary_path.as_path(),
                links.as_path(),
                &runner,
                expected_version,
            )
            .unwrap_or_else(|error| panic!("{name}: unexpected error: {error}"));
            // `as_array` checks the expected answered list.
            let expected_answered: &Vec<Value> =
                expected["answered"].as_array().expect("answered is a list");
            assert_eq!(verdict.answered.len(), expected_answered.len(), "{name}");
            for (check, wanted) in verdict.answered.iter().zip(expected_answered) {
                assert_eq!(
                    check.name,
                    wanted.as_str().expect("answered name"),
                    "{name}"
                );
            }
            // `assert_findings_equal` compares every refusal in route order.
            super::release_smoke_checks_tests::assert_findings_equal(
                verdict.refused.as_slice(),
                &expected["refused"],
                name,
            );
            continue;
        }
        // Missing-file case: `<work-root>` is replaced with this fixture folder.
        let binary_template: &str = input["binaryPath"].as_str().expect("binaryPath");
        // `replacen` puts this fixture folder in place of the capture marker.
        let binary_text: String =
            binary_template.replacen("<work-root>", folder.path.to_string_lossy().as_ref(), 1);
        // `links` is the missing file's parent folder.
        let links: PathBuf = folder.path.join("checks-missing");
        std::fs::create_dir_all(links.as_path()).expect("missing case folder");
        // `panic` runner proves no route is started for a missing path.
        let runner = |_program: &str, _args: &[String]| -> CommandOutcome {
            panic!("no route is started for a path that is not a file")
        };
        // `run_release_smoke_checks` must refuse the missing executable path.
        let error = run_release_smoke_checks(
            Path::new(binary_text.as_str()),
            links.as_path(),
            &runner,
            None,
        )
        .expect_err("a missing binary path is refused");
        // `refused` borrows the sentence the fixture compares.
        let refused: &ReleaseSmokeError = error.refused().expect("a refused-build error");
        assert_eq!(
            refused.typescript_name(),
            expected["errorName"]
                .as_str()
                .expect("errorName is a string"),
            "{name}"
        );
        // `to_string_lossy` spells this fixture folder for marker substitution.
        let folder_text: String = format!(
            "{}/checks-missing/no-such-executable",
            folder.path.to_string_lossy()
        );
        // `replace` normalizes the absolute test path to the captured marker.
        let normalized: String = refused.message().replace(
            folder_text.as_str(),
            "<work-root>/checks-missing/no-such-executable",
        );
        assert_eq!(
            normalized,
            expected["message"].as_str().expect("message is a string"),
            "{name}"
        );
    }
}

/// The ZED history event's name equals the wrapper's own constant.
#[test]
fn the_zed_history_event_name_equals_the_wrappers_constant() {
    // `join` points at the wrapper source from this crate's manifest folder.
    let path: PathBuf = Path::new(env!("CARGO_MANIFEST_DIR")).join(
        "../cli/src/the_parts_that_run_as_root_and_the_scans_they_make/the_root_modes_that_attach_and_unmount_zfs_clones/root_mode_names.rs",
    );
    // `read_to_string` reads the wrapper's own root-mode selector source.
    let source: String =
        std::fs::read_to_string(path.as_path()).expect("wrapper root mode names source");
    // `format!` builds the exact constant declaration the TypeScript test checks for.
    let declaration: String =
        format!("pub const ZEDLET_START_NAME: &str = \"{ZEDLET_START_NAME}\";");
    assert!(
        source.contains(declaration.as_str()),
        "wrapper ZEDLET_START_NAME matches the smoke constant"
    );
}

/// The release workflow runs this program with the detected release version.
#[test]
fn the_release_workflow_runs_the_smoke_with_the_detected_version() {
    // `join` points at the release workflow from this crate's manifest folder.
    let path: PathBuf =
        Path::new(env!("CARGO_MANIFEST_DIR")).join("../../../.github/workflows/cargo-publish.yml");
    // `read_to_string` reads the release workflow text.
    let workflow: String = std::fs::read_to_string(path.as_path()).expect("cargo-publish workflow");
    assert!(workflow.contains("name: Smoke-run the binaries"));
    assert!(
        workflow.contains("run: node package/git-policy/cli/bin/native-release-smoke.ts --binary")
    );
    assert!(workflow.contains("--version \"$VERSION\""));
}

/// A real archive holding a stand-in that answers the three release lines passes.
#[test]
fn a_real_archive_holding_a_good_answer_passes_the_checks() {
    // `ScratchFolder::new` gives this control a disposable folder.
    let folder = ScratchFolder::new("archive-smoke-good");
    // `script` is a fixed sterile stand-in shell program answering the three captured lines.
    let script: String = String::from(
        "#!/bin/sh\nname=${0##*/}\nif [ \"$#\" -eq 1 ] && [ \"$1\" = \"--version\" ]; then\n  if [ \"$name\" = \"history_event-mount_git_worktree_clone_datasets\" ]; then\n    printf '%s\\n' 'monochromatic-git-policy-cli zfs-root 0.6.1-alpha.55'\n    exit 0\n  fi\n  printf '%s\\n' 'wrong start name' >&2\n  exit 2\nfi\nif [ \"$#\" -eq 2 ] && [ \"$1\" = \"monochromatic-git-policy-cli\" ] && [ \"$2\" = \"--help\" ]; then\n  printf '%s\\n' 'Usage: git monochromatic-git-policy-cli <command> [options]'\n  exit 0\nfi\nif [ \"$#\" -eq 3 ] && [ \"$1\" = \"monochromatic-git-policy-cli\" ] && [ \"$2\" = \"zfs-root\" ] && [ \"$3\" = \"--version\" ]; then\n  printf '%s\\n' 'monochromatic-git-policy-cli zfs-root 0.6.1-alpha.55'\n  exit 0\nfi\nprintf '%s\\n' 'wrong words' >&2\nexit 2\n",
    );
    // `entries` stages the stand-in executable beside the README.
    let entries: Vec<FixtureEntry> = vec![
        FixtureEntry {
            kind: FixtureEntryKind::Executable,
            relative_path: String::from(ARCHIVE_EXECUTABLE_NAME),
            text: script,
            target: String::new(),
        },
        FixtureEntry {
            kind: FixtureEntryKind::Text,
            relative_path: String::from("README.md"),
            text: String::from("# readme\n"),
            target: String::new(),
        },
    ];
    // `archive_path` is a real gzip archive with the stand-in executable.
    let archive_path: PathBuf = make_release_archive(
        folder.path.as_path(),
        "monochromatic-git-policy-cli-0.6.1-alpha.55-x86_64-unknown-linux-gnu.tar.gz",
        entries.as_slice(),
    );
    // `extract_release_archive` unpacks the archive the release would publish.
    let extracted = extract_release_archive(archive_path.as_path(), folder.path.as_path())
        .expect("good archive extracts");
    // `links` is the folder where the ZED link is created.
    let links: PathBuf = folder.path.join("links");
    std::fs::create_dir_all(links.as_path()).expect("links folder");
    // `runner` starts the extracted stand-in through the bounded command runner.
    let runner = |program: &str, args: &[String]| -> CommandOutcome {
        return run_command(program, args, Duration::from_secs(10));
    };
    // `run_release_smoke_checks` checks the extracted executable's three routes.
    let verdict = run_release_smoke_checks(
        extracted.executable_path.as_path(),
        links.as_path(),
        &runner,
        Some("0.6.1-alpha.55"),
    )
    .expect("archive checks run");
    assert!(verdict.refused.is_empty(), "{:?}", verdict.refused);
    assert_eq!(verdict.answered.len(), 3);
}
