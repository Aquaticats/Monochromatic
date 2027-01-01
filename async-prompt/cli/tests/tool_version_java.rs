#![cfg(unix)]

//! What:
//! Tests what the Java version reader returns against Starship 1.28.0's rules:
//! `$JAVA_HOME/bin/java -version` when `JAVA_HOME` is set,
//! otherwise `java -version`,
//! the first `java version "` or `openjdk version "` line,
//! and failures and empty output.
//! Why:
//! Every command is a stand-in under a disposable folder and every environment is a snapshot,
//! so no test reads this machine's real Java or home.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // tests/tool_version_java.test.ts
//! ```

use monochromatic_empty_home as _;

mod tool_version_fixtures;

/// Import the function under test and its answer type.
/// What:
/// `read_java_tool_version` returns the Java version value,
/// and `JavaToolVersion` holds it.
/// Why:
/// Every test here calls that one function.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { JavaToolVersion, readJavaToolVersion } from '../src/reading_the_tool_versions_of_rust_python_and_java/reading_the_java_version.ts';
/// ```
use async_prompt::reading_the_tool_versions_of_rust_python_and_java::reading_the_java_version::{
    JavaToolVersion,
    read_java_tool_version,
};

/// Import the command runner.
/// What:
/// `ToolCommands` starts the Java stand-in as a child its caller can end.
/// Why:
/// The Java reader takes one of these around its command.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { ToolCommands } from '../src/reading_the_tool_versions_of_rust_python_and_java/running_a_tool_command.ts';
/// ```
use async_prompt::reading_the_tool_versions_of_rust_python_and_java::running_a_tool_command::ToolCommands;

/// Import the environment snapshot type.
/// What:
/// `MachineThePromptRunsOn` holds the snapshot's variables and file-tree root.
/// Why:
/// Tests pass a snapshot with `PATH` and optional `JAVA_HOME`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { MachineThePromptRunsOn } from '@monochromatic-dev/async-prompt/reading_what_is_known_at_once/the_machine_the_prompt_runs_on.ts';
/// ```
use async_prompt::reading_what_is_known_at_once::the_machine_the_prompt_runs_on::MachineThePromptRunsOn;

/// Import the borrowed and owned path types.
/// What:
/// `Path` is a borrowed file path and `PathBuf` an owned one.
/// Why:
/// Fixture helpers return owned paths and the reader takes borrowed ones.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in, so there is nothing to import: a path is a plain string in TS.
/// ```
use std::path::{
    Path,
    PathBuf,
};

/// Import the shared fixtures.
/// What:
/// The helpers make disposable folders,
/// stand-in programs and snapshots.
/// Why:
/// Each test builds its own fixture without touching this machine's real environment.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { scratch, ... } from './tool_version_fixtures/mod.ts';
/// ```
use crate::tool_version_fixtures::{
    DisposableFolder,
    machine_in,
    scratch,
};

/// What:
/// Reads the Java value with a fixture snapshot.
/// Why:
/// Java tests differ only in their stand-in program and snapshot variables.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function readJavaWith(fixture: DisposableFolder, work: string, variables: [string, string][]): JavaToolVersion { ... }
/// ```
fn read_java_with(
    fixture: &DisposableFolder,
    work: &Path,
    variables: &[(&str, &str)],
) -> JavaToolVersion {
    // The snapshot takes the test's variables.
    let machine: MachineThePromptRunsOn = machine_in(fixture.path(), variables);
    // `ToolCommands::from_machine` copies the snapshot for each child start.
    let commands: ToolCommands = ToolCommands::from_machine(&machine);
    return read_java_tool_version(work, &machine, &commands);
}

/// What:
/// Builds a snapshot whose `PATH` is the fixture's `bin` folder and has optional extra variables.
/// Why:
/// Most Java tests place their stand-in `java` there.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function javaVariables(bin: string, extra: [string, string][]): [string, string][] { ... }
/// ```
fn java_variables<'a>(
    bin_text: &'a str,
    extra_variables: &[(&'a str, &'a str)],
) -> Vec<(&'a str, &'a str)> {
    // `vec![("PATH", bin_text)]` starts the variable list with the stand-in folder.
    let mut variables: Vec<(&str, &str)> = vec![("PATH", bin_text)];
    variables.extend_from_slice(extra_variables);
    return variables;
}

/// An OpenJDK launcher's version line supplies the version from standard error.
#[test]
fn an_openjdk_version_line_supplies_the_version() {
    let fixture: DisposableFolder = scratch("java-openjdk");
    let work: PathBuf = fixture.dir("work");
    let bin: PathBuf = fixture.dir("bin");
    fixture.write_program(
        "bin/java",
        "printf 'openjdk version \"21.0.13.1\" 2026-08-18 LTS\\nOpenJDK Runtime Environment (build 21.0.13.1+1-LTS)\\n' >&2\n",
    );
    let bin_text: String = bin.to_str().expect("bin path is UTF-8").to_owned();
    let variables: Vec<(&str, &str)> = java_variables(&bin_text, &[]);
    let answer: JavaToolVersion = read_java_with(&fixture, &work, &variables);
    assert_eq!(answer.version, Some(String::from("v21.0.13.1")));
}

/// An Oracle launcher's line and a warning line above it are both handled.
#[test]
fn an_oracle_line_after_a_warning_supplies_the_version() {
    let fixture: DisposableFolder = scratch("java-oracle-warning");
    let work: PathBuf = fixture.dir("work");
    let bin: PathBuf = fixture.dir("bin");
    fixture.write_program(
        "bin/java",
        "printf 'Picked up JAVA_TOOL_OPTIONS: -Xmx2g\\njava version \"17.0.8\" 2023-07-18 LTS\\n' >&2\n",
    );
    let bin_text: String = bin.to_str().expect("bin path is UTF-8").to_owned();
    let variables: Vec<(&str, &str)> = java_variables(&bin_text, &[]);
    let answer: JavaToolVersion = read_java_with(&fixture, &work, &variables);
    assert_eq!(answer.version, Some(String::from("v17.0.8")));
}

/// Non-empty standard output wins over standard error,
/// even when it cannot be parsed.
#[test]
fn non_empty_stdout_hides_the_version_on_stderr() {
    let fixture: DisposableFolder = scratch("java-stdout-wins");
    let work: PathBuf = fixture.dir("work");
    let bin: PathBuf = fixture.dir("bin");
    fixture.write_program(
        "bin/java",
        "printf 'not a version\\n'\nprintf 'openjdk version \"21.0.13.1\"\\n' >&2\n",
    );
    let bin_text: String = bin.to_str().expect("bin path is UTF-8").to_owned();
    let variables: Vec<(&str, &str)> = java_variables(&bin_text, &[]);
    let answer: JavaToolVersion = read_java_with(&fixture, &work, &variables);
    assert_eq!(answer.version, None);
}

/// A line without the Java prefix or with empty quotes gives no version.
#[test]
fn a_missing_prefix_or_empty_quotes_gives_no_version() {
    let fixture: DisposableFolder = scratch("java-bad-line");
    let work: PathBuf = fixture.dir("work");
    let bin: PathBuf = fixture.dir("bin");
    fixture.write_program(
        "bin/java",
        "printf 'some other launcher version \"21\"\\n' >&2\n",
    );
    let bin_text: String = bin.to_str().expect("bin path is UTF-8").to_owned();
    let variables: Vec<(&str, &str)> = java_variables(&bin_text, &[]);
    let not_a_prefix: JavaToolVersion = read_java_with(&fixture, &work, &variables);
    assert_eq!(not_a_prefix.version, None);

    fixture.write_program("bin/java", "printf 'openjdk version \"\"\\n' >&2\n");
    let empty_quotes: JavaToolVersion = read_java_with(&fixture, &work, &variables);
    assert_eq!(empty_quotes.version, None);
}

/// A launcher that exits with a failing status gives no version,
/// even after printing its line.
#[test]
fn a_failing_java_command_gives_no_version() {
    let fixture: DisposableFolder = scratch("java-failing");
    let work: PathBuf = fixture.dir("work");
    let bin: PathBuf = fixture.dir("bin");
    fixture.write_program(
        "bin/java",
        "printf 'openjdk version \"21.0.13.1\"\\n' >&2\nexit 1\n",
    );
    let bin_text: String = bin.to_str().expect("bin path is UTF-8").to_owned();
    let variables: Vec<(&str, &str)> = java_variables(&bin_text, &[]);
    let answer: JavaToolVersion = read_java_with(&fixture, &work, &variables);
    assert_eq!(answer.version, None);
}

/// A missing `java` gives no version.
#[test]
fn a_missing_java_program_gives_no_version() {
    let fixture: DisposableFolder = scratch("java-missing");
    let work: PathBuf = fixture.dir("work");
    let bin: PathBuf = fixture.dir("bin");
    let bin_text: String = bin.to_str().expect("bin path is UTF-8").to_owned();
    let variables: Vec<(&str, &str)> = java_variables(&bin_text, &[]);
    let answer: JavaToolVersion = read_java_with(&fixture, &work, &variables);
    assert_eq!(answer, JavaToolVersion::default());
}

/// `JAVA_HOME/bin/java` is chosen over a different `java` on `PATH`.
#[test]
fn java_home_chooses_the_launcher_before_path() {
    let fixture: DisposableFolder = scratch("java-home");
    let work: PathBuf = fixture.dir("work");
    let bin: PathBuf = fixture.dir("bin");
    let java_home: PathBuf = fixture.dir("jdk");
    fixture.write_program("bin/java", "printf 'openjdk version \"1.0.0\"\\n' >&2\n");
    fixture.write_program(
        "jdk/bin/java",
        "printf 'openjdk version \"11.0.4\" 2019-07-16\\n' >&2\n",
    );
    let bin_text: String = bin.to_str().expect("bin path is UTF-8").to_owned();
    let java_home_text: String = java_home
        .to_str()
        .expect("java home path is UTF-8")
        .to_owned();
    let variables: Vec<(&str, &str)> = java_variables(&bin_text, &[("JAVA_HOME", &java_home_text)]);
    let answer: JavaToolVersion = read_java_with(&fixture, &work, &variables);
    assert_eq!(answer.version, Some(String::from("v11.0.4")));
}

/// A `JAVA_HOME` whose `bin/java` is missing gives no version and does not fall back to `PATH`.
#[test]
fn a_missing_java_home_launcher_does_not_fall_back_to_path() {
    let fixture: DisposableFolder = scratch("java-home-missing");
    let work: PathBuf = fixture.dir("work");
    let bin: PathBuf = fixture.dir("bin");
    let java_home: PathBuf = fixture.dir("empty-jdk");
    fixture.write_program("bin/java", "printf 'openjdk version \"1.0.0\"\\n' >&2\n");
    let bin_text: String = bin.to_str().expect("bin path is UTF-8").to_owned();
    let java_home_text: String = java_home
        .to_str()
        .expect("java home path is UTF-8")
        .to_owned();
    let variables: Vec<(&str, &str)> = java_variables(&bin_text, &[("JAVA_HOME", &java_home_text)]);
    let answer: JavaToolVersion = read_java_with(&fixture, &work, &variables);
    assert_eq!(answer.version, None);
}

/// A relative `JAVA_HOME` is resolved against the working folder.
#[test]
fn a_relative_java_home_resolves_against_the_working_folder() {
    let fixture: DisposableFolder = scratch("java-relative-home");
    let work: PathBuf = fixture.dir("work");
    let bin: PathBuf = fixture.dir("bin");
    fixture.write_program("bin/java", "printf 'openjdk version \"1.0.0\"\\n' >&2\n");
    fixture.write_program(
        "work/jdk/bin/java",
        "printf 'openjdk version \"25.0.1\"\\n' >&2\n",
    );
    let bin_text: String = bin.to_str().expect("bin path is UTF-8").to_owned();
    let variables: Vec<(&str, &str)> = java_variables(&bin_text, &[("JAVA_HOME", "jdk")]);
    let answer: JavaToolVersion = read_java_with(&fixture, &work, &variables);
    assert_eq!(answer.version, Some(String::from("v25.0.1")));
}

/// An empty `JAVA_HOME` names the relative path `bin/java` under the working folder,
/// as Starship's `PathBuf::from("").join("bin").join("java")` does.
#[test]
fn an_empty_java_home_uses_the_relative_bin_java_path() {
    let fixture: DisposableFolder = scratch("java-empty-home");
    let work: PathBuf = fixture.dir("work");
    let bin: PathBuf = fixture.dir("bin");
    fixture.write_program("bin/java", "printf 'openjdk version \"9.9.9\"\\n' >&2\n");
    fixture.write_program(
        "work/bin/java",
        "printf 'openjdk version \"1.8.0_222\"\\n' >&2\n",
    );
    let bin_text: String = bin.to_str().expect("bin path is UTF-8").to_owned();
    let variables: Vec<(&str, &str)> = java_variables(&bin_text, &[("JAVA_HOME", "")]);
    let answer: JavaToolVersion = read_java_with(&fixture, &work, &variables);
    assert_eq!(answer.version, Some(String::from("v1.8.0_222")));
}

/// The Java command sees only the snapshot's variables and has no inherited real home.
#[test]
fn java_commands_see_the_snapshot_environment() {
    let fixture: DisposableFolder = scratch("java-snapshot-env");
    let work: PathBuf = fixture.dir("work");
    let bin: PathBuf = fixture.dir("bin");
    fixture.write_program(
        "bin/java",
        "if [ \"$FIXTURE_MARKER\" != expected ]; then printf 'missing marker\\n' >&2; exit 1; fi\nif [ \"${HOME:-unset}\" != unset ]; then printf 'inherited home\\n' >&2; exit 1; fi\nprintf 'openjdk version \"22.0.1\"\\n' >&2\n",
    );
    let bin_text: String = bin.to_str().expect("bin path is UTF-8").to_owned();
    let variables: Vec<(&str, &str)> = java_variables(&bin_text, &[("FIXTURE_MARKER", "expected")]);
    let answer: JavaToolVersion = read_java_with(&fixture, &work, &variables);
    assert_eq!(answer.version, Some(String::from("v22.0.1")));
}
