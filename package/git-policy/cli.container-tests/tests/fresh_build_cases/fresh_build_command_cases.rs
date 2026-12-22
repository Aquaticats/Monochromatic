//! What:
//!  Checks the fresh-build command's success line and refusal printing over a disposable crate.
//! Why:
//!  the TypeScript command prints the built artifact path and exits zero,
//!  and prints the caught sentence and exits one.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // process.exitCode = await main();
//! ```


/// Import the command runner and its command record.
///
/// What:
///     `BuildFreshCommand` names the crate,
///     Cargo program and binary,
///     and `run_build_fresh_command` parses words and writes the outcome;
///     its siblings are the step and workspace functions it calls.
/// Why:
///     the tests use the same runner the binary calls.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // import { main } from './native-build-fresh.ts';
/// ```
use git_policy_cli_container_tests::fresh_build_command::{
    BuildFreshCommand,
    run_build_fresh_command,
};

/// Import `BTreeMap` for the disposable child environment.
///
/// What:
///     `BTreeMap` owns the child environment keys in stable order;
///     its sibling `HashMap` has no stable order.
/// Why:
///     the command passes the stated environment to the step.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // const environment = cargoEnvironment();
/// ```
use std::collections::BTreeMap;

/// Import file and path helpers for the disposable crate.
///
/// What:
///     `fs` creates folders and reads the written artifact,
///     `Path`/`PathBuf` name the disposable root;
///     their siblings are the fixture JSON helpers.
/// Why:
///     the command needs a concrete crate directory and stand-in plan.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // await writeCrate({ directory: crate, ... });
/// ```
use std::fs;
use std::path::{
    Path,
    PathBuf,
};

/// Import fixture helpers.
///
/// What:
///     `read_fixture`,
///     `scratch_dir`,
///     `materialize_package_tree`,
///     `write_plan` and `assert_message_matches` materialize one case;
///     their siblings compare the captured step cases.
/// Why:
///     the success and failure plans come from the captured build document.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // JSON.parse(readFileSync(...))
/// ```
use crate::fresh_build_support::{
    assert_message_matches,
    materialize_package_tree,
    read_fixture,
    scratch_dir,
    write_plan,
};
use serde_json::Value;

/// What:
///  `case_environment` builds the complete environment handed to the child commands.
/// Why:
///  the control variables name the stand-in plan and artifact without changing process state.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function caseEnvironment({ root, control, artifactRelative }) { ... }
/// ```
fn case_environment(
    root: &Path,
    control: &Path,
    artifact_relative: &str,
) -> BTreeMap<String, String> {
    // `home` and `runtime` are disposable user paths under the case root.
    let home: PathBuf = root.join("home");
    let runtime: PathBuf = root.join("runtime");
    fs::create_dir_all(home.as_path()).expect("case home exists");
    fs::create_dir_all(runtime.as_path()).expect("case runtime exists");
    // `environment` is the complete environment map.
    let mut environment: BTreeMap<String, String> = BTreeMap::new();
    if let Ok(path_value) = std::env::var("PATH") {
        environment.insert(String::from("PATH"), path_value);
    }
    environment.insert(
        String::from("HOME"),
        home.to_string_lossy().into_owned(),
    );
    environment.insert(
        String::from("XDG_RUNTIME_DIR"),
        runtime.to_string_lossy().into_owned(),
    );
    environment.insert(
        String::from("FRESH_BUILD_STAND_IN_DIR"),
        control.to_string_lossy().into_owned(),
    );
    environment.insert(
        String::from("FRESH_BUILD_ARTIFACT_REL"),
        artifact_relative.to_owned(),
    );
    return environment;
}

/// The command prints the built artifact path and status zero over a disposable crate.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // console.log(`${built.artifactPath} is the program ...`);
/// ```
#[test]
fn command_prints_the_built_program_path_and_returns_zero() {
    // `fixture` is the committed build document.
    let fixture: Value = read_fixture("build.json");
    // `case` is the captured successful dev build case.
    let case: &Value = fixture["cases"]
        .as_array()
        .expect("build cases")
        .iter()
        .find(|item| return item["name"].as_str() == Some("accepted-dev-build"))
        .expect("accepted-dev-build case exists");
    // `scratch` is the disposable folder for this command case.
    let scratch = scratch_dir("command-success");
    // `root` is the canonical case root.
    let root: PathBuf = fs::canonicalize(scratch.path()).expect("case root canonicalizes");
    materialize_package_tree(root.as_path());
    // `control` is the stand-in control directory.
    let control: PathBuf = root.join("stand-in");
    write_plan(control.as_path(), &case["input"]["standIn"], root.as_path());
    // `artifact_relative` is the program path relative to the crate.
    let artifact_relative: String = String::from("target/debug/probe");
    // `environment` is the complete child environment.
    let environment: BTreeMap<String, String> =
        case_environment(root.as_path(), control.as_path(), artifact_relative.as_str());
    // `cargo_program` is the native stand-in binary path.
    let cargo_program: &str = env!("CARGO_BIN_EXE_fresh_build_cargo_stand_in");
    // `package_directory` is the disposable crate folder.
    let package_directory: PathBuf = root.join("crate");
    // `command` is the command record the binary would build.
    let command = BuildFreshCommand {
        package_directory: package_directory.clone(),
        cargo_program: cargo_program.to_owned(),
        bin_name: String::from("probe"),
        environment: Some(environment.clone()),
    };
    // `stdout` and `stderr` capture the command's printed lines.
    let mut stdout: Vec<u8> = Vec::new();
    let mut stderr: Vec<u8> = Vec::new();
    // `status` is zero for the successful build.
    let status: i32 = run_build_fresh_command(
        &[],
        &command,
        &mut stdout,
        &mut stderr,
    );
    assert_eq!(status, 0);
    // `artifact_path` is the path the captured success case expects.
    let artifact_path: PathBuf = root
        .join("crate")
        .join(artifact_relative.as_str());
    // `expected_stdout` is the success sentence and newline.
    let expected_stdout: String = format!(
        "{} is the program this build compiled from the sources of {}\n",
        artifact_path.display(),
        package_directory.display()
    );
    assert_eq!(
        String::from_utf8(stdout).expect("stdout is UTF-8"),
        expected_stdout
    );
    assert!(stderr.is_empty(), "successful command prints no error");
    assert_eq!(
        fs::read_to_string(artifact_path.as_path()).expect("built artifact is readable"),
        "FROM_THESE_SOURCES\n"
    );
}

/// The command prints an unknown-word refusal and returns status one.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // console.error(caughtValueText(caught)); return 1;
/// ```
#[test]
fn command_refuses_an_unknown_word_with_status_one() {
    // `command` names a disposable crate; the refusal happens before any build.
    let command = BuildFreshCommand {
        package_directory: PathBuf::from("/unused/crate"),
        cargo_program: String::from("cargo"),
        bin_name: String::from("probe"),
        environment: None,
    };
    // `stdout` and `stderr` capture the command's printed lines.
    let mut stdout: Vec<u8> = Vec::new();
    let mut stderr: Vec<u8> = Vec::new();
    // `status` is one for the refused command line.
    let status: i32 = run_build_fresh_command(
        &[String::from("--bins")],
        &command,
        &mut stdout,
        &mut stderr,
    );
    assert_eq!(status, 1);
    assert!(stdout.is_empty(), "refused command prints no standard output");
    assert_eq!(
        String::from_utf8(stderr).expect("stderr is UTF-8"),
        "this step knows no word --bins; it takes --release and nothing else\n"
    );
}

/// The command prints a caught step refusal and returns status one.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // console.error(caughtValueText(caught)); return 1;
/// ```
#[test]
fn command_prints_a_step_refusal_with_status_one() {
    // `fixture` is the committed build document.
    let fixture: Value = read_fixture("build.json");
    // `case` is the captured metadata failure case.
    let case: &Value = fixture["cases"]
        .as_array()
        .expect("build cases")
        .iter()
        .find(|item| return item["name"].as_str() == Some("rejected-metadata-command-failed"))
        .expect("rejected-metadata-command-failed case exists");
    // `scratch` is the disposable folder for this command case.
    let scratch = scratch_dir("command-refusal");
    // `root` is the canonical case root.
    let root: PathBuf = fs::canonicalize(scratch.path()).expect("case root canonicalizes");
    materialize_package_tree(root.as_path());
    // `control` is the stand-in control directory.
    let control: PathBuf = root.join("stand-in");
    write_plan(control.as_path(), &case["input"]["standIn"], root.as_path());
    // `environment` is the complete child environment.
    let environment: BTreeMap<String, String> = case_environment(
        root.as_path(),
        control.as_path(),
        "target/debug/probe",
    );
    // `cargo_program` is the native stand-in binary path.
    let cargo_program: &str = env!("CARGO_BIN_EXE_fresh_build_cargo_stand_in");
    // `command` is the command record the binary would build.
    let command = BuildFreshCommand {
        package_directory: root.join("crate"),
        cargo_program: cargo_program.to_owned(),
        bin_name: String::from("probe"),
        environment: Some(environment),
    };
    // `stdout` and `stderr` capture the command's printed lines.
    let mut stdout: Vec<u8> = Vec::new();
    let mut stderr: Vec<u8> = Vec::new();
    // `status` is one for the failed metadata command.
    let status: i32 = run_build_fresh_command(
        &[],
        &command,
        &mut stdout,
        &mut stderr,
    );
    assert_eq!(status, 1);
    assert!(stdout.is_empty(), "failed command prints no standard output");
    // `actual_stderr` is the printed refusal sentence with the command's newline.
    let actual_stderr: String = String::from_utf8(stderr).expect("stderr is UTF-8");
    // `actual_message` removes only the command's own trailing newline.
    let actual_message: &str = actual_stderr
        .strip_suffix('\n')
        .unwrap_or(actual_stderr.as_str());
    // `expected_message` is the captured refusal sentence.
    let expected_message: &str = case["expected"]["error"]["message"]
        .as_str()
        .expect("expected error message");
    assert_message_matches(
        actual_message,
        expected_message,
        root.as_path(),
        cargo_program,
    );
}
