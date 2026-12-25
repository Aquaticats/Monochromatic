#![allow(dead_code)]
//! What:
//! Shared fixtures for the tests that run the worker over the seven code-backed tool-version segments:
//! disposable inputs and stand-in commands for each tool,
//! a slow hold segment that keeps the worker alive while results are read,
//! a stand-in `run` program that records whether a `run` list was used,
//! and helpers that write and parse process markers.
//! Why:
//! No test may read this machine's real toolchains or home folder,
//! and no test may write under `/tmp`;
//! every fixture lives under the package's build folder and uses the fixture's own environment.

/// Import the file functions.
/// What:
/// `fs` writes files and sets stand-in permissions.
/// Why:
/// Stand-in programs outside the fixture's `bin` folder,
/// such as `$JAVA_HOME/bin/java`,
/// need their own write and mode change.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { chmodSync, writeFileSync } from 'node:fs';
/// ```
use std::fs;

/// Import the Unix permission constructor.
/// What:
/// `PermissionsExt` adds `from_mode` to file permissions.
/// Why:
/// Every stand-in command must carry execute bits for a program lookup to find it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Node's chmodSync(path, 0o755) sets the same bits.
/// ```
use std::os::unix::fs::PermissionsExt;

/// Import the borrowed and owned path types.
/// What:
/// `Path` is a borrowed file path;
/// its sibling `PathBuf` owns its text and can grow.
/// Why:
/// Fixture helpers take borrowed folders and return owned marker paths.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { join } from 'node:path';
/// ```
use std::path::{
    Path,
    PathBuf,
};

/// Import the worker fixture type.
/// What:
/// `WorkerScratch` makes disposable homes,
/// runtime folders,
/// stand-in commands and real bash sessions.
/// Why:
/// Every test here runs the real worker through the existing worker fixture helpers.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { WorkerScratch } from './worker_fixtures/mod.ts';
/// ```
use crate::worker_fixtures::EXECUTABLE_MODE;
use crate::worker_fixtures::WorkerScratch;

/// The environment variable the slow hold stand-in writes its process marker path from.
pub const HOLD_MARKER_VARIABLE: &str = "ASYNC_PROMPT_TEST_HOLD_MARKER";

/// The environment variable the unused-`run` stand-in writes its marker path from.
pub const RUN_MARKER_VARIABLE: &str = "ASYNC_PROMPT_TEST_RUN_MARKER";

/// The environment variable the slow tool stand-in writes its child-process marker path from.
pub const CHILD_MARKER_VARIABLE: &str = "ASYNC_PROMPT_TEST_CHILD_MARKER";

/// The stand-in output text for the Rust program-shaped version used in tests.
/// It is a stand-in string written for these tests,
/// shaped like the Rust reader's verbose report fixture.
const RUST_VERSION: &str = "1.2.3";

/// The stand-in output text for the Python program-shaped version used in tests.
/// It is a stand-in string written for these tests,
/// shaped like the Python reader's fixture output.
const PYTHON_VERSION: &str = "3.14.10";

/// The stand-in output text for the C program-shaped version used in tests.
/// It is a stand-in string written for these tests,
/// shaped like the C reader's fixture output.
const C_VERSION: &str = "16.2.1";

/// The stand-in output text for the Java program-shaped version used in tests.
/// It is a stand-in string written for these tests,
/// shaped like the Java reader's fixture output.
const JAVA_VERSION: &str = "21.0.13.1";

/// The stand-in distribution version for the Gradle properties file used in tests.
/// It is a stand-in string written for these tests,
/// shaped like the Gradle reader's fixture input.
const GRADLE_VERSION: &str = "9.8.1";

/// The workspace name the Terraform fixture puts in `TF_WORKSPACE`.
/// It is a made-up workspace name for the test,
/// not a real workspace.
pub const TERRAFORM_WORKSPACE: &str = "staging";

/// The version the package manifest fixture holds.
/// It is a made-up version for the test.
const PACKAGE_VERSION: &str = "1.2.3";

/// The slow hold stand-in body:
/// writes its process number and group to the hold marker,
/// then sleeps so the worker stays alive.
/// What it prints is a stand-in,
/// not a real program's output.
pub const HOLD_STAND_IN: &str = "printf '%s %s\\n' \"$$\" \"$(cut -d' ' -f5 \"/proc/$$/stat\")\" > \"$ASYNC_PROMPT_TEST_HOLD_MARKER\"\nexec sleep 30";

/// The slow tool stand-in body:
/// starts a background sleep child,
/// writes both process numbers and the tool's process group to its marker,
/// then waits.
/// What it runs is a stand-in,
/// not a real tool's behavior;
/// it proves the tool and its child stay in the worker's process group.
pub const SLOW_CHILD_STAND_IN: &str = "sleep 30 &\nchild=$!\nprintf '%s %s %s\\n' \"$$\" \"$child\" \"$(cut -d' ' -f5 \"/proc/$$/stat\")\" > \"$ASYNC_PROMPT_TEST_CHILD_MARKER\"\nwait";

/// The name of the switch marker file for one segment.
/// Why:
/// Each test switches its segment on by placing this exact file in the working folder.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function segmentSwitchMarker(segmentName: string): string {
///   return `${segmentName}-switch`;
/// }
/// ```
pub fn segment_switch_marker(segment_name: &str) -> String {
    // `format!` builds the switch file name from the segment's name.
    return format!("{segment_name}-switch");
}

/// Writes an executable stand-in script at an arbitrary path inside the fixture.
/// Why:
/// Java's reader uses `$JAVA_HOME/bin/java` rather than a program on `PATH`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function writeExecutable(scratch: WorkerScratch, path: string, body: string): void {
///   scratch.writeFile(path, `#!/bin/sh\n${body}\n`);
///   chmodSync(path, 0o755);
/// }
/// ```
pub fn write_executable(
    scratch: &WorkerScratch,
    path: &Path,
    body: &str,
) {
    // `format!` builds the shell script with its shebang line and newline.
    let script: String = format!("#!/bin/sh\n{body}\n");
    // `scratch.write_file` writes the script and creates its parent folders.
    scratch.write_file(path, &script);
    // `fs::set_permissions` gives the script execute bits.
    fs::set_permissions(path, fs::Permissions::from_mode(EXECUTABLE_MODE))
        .expect("mark stand-in executable");
}

/// Sets one environment variable to a fixture marker path.
/// Why:
/// A stand-in script reads its marker path from the environment without hard-coding a quoted path.
pub fn set_marker_variable(
    scratch: &mut WorkerScratch,
    name: &str,
    path: &Path,
) {
    // `.to_str().expect(...)` lends the path as text for the environment value.
    let text: &str = path.to_str().expect("fixture marker path is UTF-8");
    scratch.set_variable(name, text);
}

/// Builds the body of the stand-in Rust compiler.
/// Why:
/// The Rust reader asks a direct compiler for a verbose report with `release:` and `host:` lines.
pub fn rust_stand_in_body() -> String {
    // `format!` inserts the shared stand-in version into the stand-in report.
    return format!(
        "printf 'rustc {RUST_VERSION}\\nrelease: {RUST_VERSION}\\nhost: x86_64-unknown-linux-gnu\\n'\n"
    );
}

/// Builds the body of the stand-in C compiler.
/// Why:
/// The C reader takes the semantic version word and the Free Software Foundation hint from this output.
pub fn c_stand_in_body() -> String {
    // `format!` inserts the shared stand-in version into the stand-in compiler output.
    return format!(
        "printf 'cc (GCC) {C_VERSION} 20250101\\nCopyright (C) Free Software Foundation, Inc.\\n'\n"
    );
}

/// Writes the files and stand-in programs one segment's reader needs.
/// Why:
/// On and off tests use the same reader inputs and differ only in whether the switch marker exists.
pub fn prepare_segment_inputs(
    scratch: &mut WorkerScratch,
    folder: &Path,
    segment_name: &str,
) {
    // `match` chooses the fixture setup for each code-backed segment name.
    match segment_name {
        "rust" => {
            // The Rust reader finds a direct `rustc` on the snapshot's `PATH`.
            let rust_body: String = rust_stand_in_body();
            scratch.write_stand_in("rustc", &rust_body);
        }
        "python" => {
            // The Python reader tries `python` first and parses its version output.
            let python_body: String = format!("printf 'Python {PYTHON_VERSION}\\n'\n");
            scratch.write_stand_in("python", &python_body);
        }
        "c" => {
            // The C reader tries `cc` first and parses its version and compiler hint.
            let c_body: String = c_stand_in_body();
            scratch.write_stand_in("cc", &c_body);
        }
        "java" => {
            // `JAVA_HOME/bin/java` is the launcher the Java reader chooses when `JAVA_HOME` is set.
            let java_home: PathBuf = scratch.dir("java-home");
            let java_binary: PathBuf = java_home.join("bin").join("java");
            let java_body: String = format!(
                "printf 'openjdk version \"{JAVA_VERSION}\" 2026-08-18 LTS\\n' >&2\n"
            );
            write_executable(scratch, &java_binary, &java_body);
            // `.to_str().expect(...)` lends the java home path to the snapshot variable.
            let java_home_text: &str = java_home
                .to_str()
                .expect("java home fixture path is UTF-8");
            scratch.set_variable("JAVA_HOME", java_home_text);
        }
        "gradle" => {
            // The Gradle reader reads a wrapper properties file under a `gradle` child folder.
            let wrapper_path: PathBuf = folder
                .join("gradle")
                .join("wrapper")
                .join("gradle-wrapper.properties");
            let wrapper_text: String = format!(
                "distributionUrl=https\\://services.gradle.org/distributions/gradle-{GRADLE_VERSION}-bin.zip\n"
            );
            scratch.write_file(&wrapper_path, &wrapper_text);
        }
        "terraform" => {
            // The Terraform reader returns `TF_WORKSPACE` as it stands when it is set.
            scratch.set_variable("TF_WORKSPACE", TERRAFORM_WORKSPACE);
        }
        "package" => {
            // The package reader reads a version from the first manifest it recognises.
            let package_json: String = format!("{{\"version\":\"{PACKAGE_VERSION}\"}}");
            scratch.write_file(&folder.join("package.json"), &package_json);
        }
        // An unexpected segment name needs no fixture inputs.
        _ => {}
    }
}

/// Builds the result text each code-backed segment should write.
/// Why:
/// On tests compare the worker's result with the same stand-in values their inputs carry.
pub fn expected_segment_value(segment_name: &str) -> String {
    // What:
    // `match` builds the Starship default text for each segment from the shared stand-in constants.
    // Why:
    // Every expected result is derived from the same constant its stand-in input uses.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // switch (segmentName) {
    //   case 'rust': return `v${RUST_VERSION}`;
    //   // ...
    // }
    // ```
    return match segment_name {
        "rust" => format!("v{RUST_VERSION}"),
        "python" => format!("v{PYTHON_VERSION}"),
        "c" => format!("v{C_VERSION}-gcc"),
        "java" => format!("v{JAVA_VERSION}"),
        "gradle" => format!("v{GRADLE_VERSION}"),
        "terraform" => String::from(TERRAFORM_WORKSPACE),
        "package" => format!("v{PACKAGE_VERSION}"),
        _ => String::new(),
    };
}

/// Writes a slow stand-in program for one segment,
/// plus its child marker variable.
/// Why:
/// The worker's process group must end the tool process and its own child when the liveness pipe closes.
pub fn prepare_slow_child_stand_in(
    scratch: &mut WorkerScratch,
    folder: &Path,
    segment_name: &str,
) -> PathBuf {
    // The marker file records the tool process, its child and their process group.
    let marker_path: PathBuf = scratch.path().join(format!("{segment_name}-tool-child-marker"));
    set_marker_variable(scratch, CHILD_MARKER_VARIABLE, &marker_path);
    // `match` writes the slow stand-in at the program path each reader looks for.
    match segment_name {
        "rust" => {
            scratch.write_stand_in("rustc", SLOW_CHILD_STAND_IN);
        }
        "python" => {
            scratch.write_stand_in("python", SLOW_CHILD_STAND_IN);
        }
        "c" => {
            scratch.write_stand_in("cc", SLOW_CHILD_STAND_IN);
        }
        "java" => {
            let java_home: PathBuf = scratch.dir("java-home");
            let java_binary: PathBuf = java_home.join("bin").join("java");
            write_executable(scratch, &java_binary, SLOW_CHILD_STAND_IN);
            let java_home_text: &str = java_home
                .to_str()
                .expect("java home fixture path is UTF-8");
            scratch.set_variable("JAVA_HOME", java_home_text);
        }
        "package" => {
            // A `.nimble` file makes the package reader run `nimble dump --json`.
            let nimble_manifest: String = format!("version = \"{PACKAGE_VERSION}\"\n");
            scratch.write_file(&folder.join("demo.nimble"), &nimble_manifest);
            scratch.write_stand_in("nimble", SLOW_CHILD_STAND_IN);
        }
        // Gradle and Terraform start no child command.
        _ => {}
    }
    // What:
    // The owned marker path returns to the test so it can wait for the marker.
    // Why:
    // The test reads the tool process, child and group numbers from that file.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return markerPath;
    // ```
    return marker_path;
}

/// Writes the hold marker file,
/// the slow hold stand-in and its marker variable.
/// Why:
/// A hold segment keeps the worker and results folder alive while on and off tests read the folder.
pub fn prepare_hold(
    scratch: &mut WorkerScratch,
    folder: &Path,
) -> PathBuf {
    // The marker file starts the worker's hold segment through its file switch.
    scratch.write_file(&folder.join("hold-marker"), "");
    // The stand-in writes its process and group to the marker path below, then sleeps.
    scratch.write_stand_in("hold-tool", HOLD_STAND_IN);
    let marker_path: PathBuf = scratch.path().join("hold-process-marker");
    set_marker_variable(scratch, HOLD_MARKER_VARIABLE, &marker_path);
    // The test waits for this marker and reads the worker's process group from it.
    return marker_path;
}

/// Writes a stand-in that records if a code-backed entry wrongly starts its `run` list.
/// Why:
/// The seven code-backed segments must give their values through code even if a config names `run`.
pub fn write_run_blocker_stand_in(scratch: &mut WorkerScratch) -> PathBuf {
    // This marker is created only if the configured `run` command starts.
    let marker_path: PathBuf = scratch.path().join("run-should-not-start-marker");
    set_marker_variable(scratch, RUN_MARKER_VARIABLE, &marker_path);
    // The stand-in records its start and prints a value that would differ from the code value.
    scratch.write_stand_in(
        "run-should-not-start",
        "printf 'ran\\n' > \"$ASYNC_PROMPT_TEST_RUN_MARKER\"\nprintf 'from-run\\n'",
    );
    return marker_path;
}

/// Writes a configuration that switches one segment by the segment's switch marker file.
/// Why:
/// Each test turns only its target segment on or off and checks that any `run` list is ignored,
/// and a line names the hold segment when the test needs the worker kept alive.
pub fn write_switched_configuration(
    scratch: &WorkerScratch,
    segment_name: &str,
    with_hold: bool,
) {
    // The marker file name matches what the test writes in the working folder.
    let marker_name: String = segment_switch_marker(segment_name);
    // What:
    // `line_segments` is the comma-separated names the line's `start` list holds.
    // Why:
    // A segment no line names starts no process, so the hold segment needs its own name there.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const lineSegments = withHold ? `"${segmentName}", "hold"` : `"${segmentName}"`;
    // ```
    let line_segments: String = if with_hold {
        // `format!` builds the name pair when the hold segment is present.
        format!("\"{segment_name}\", \"hold\"")
    } else {
        // `format!` builds the single target name when no hold segment exists.
        format!("\"{segment_name}\"")
    };
    // The hold segment entry is present only when the test needs the worker kept alive.
    let hold_entry: String = if with_hold {
        String::from(
            ",\n    \"hold\": {\n      \"when-folder-has\": [\"hold-marker\"],\n      \"run\": [\"hold-tool\"]\n    }",
        )
    } else {
        String::new()
    };
    // `format!` builds the JSONC configuration with the target segment's switch and a run list.
    let configuration: String = format!(
        "{{\n  \"lines\": [{{\"start\": [{line_segments}], \"end\": []}}],\n  \"segments\": {{\n    \"{segment_name}\": {{\n      \"when-folder-has\": [\"{marker_name}\"],\n      \"when-folder-has-extension\": [],\n      \"when-folder-has-folder\": [],\n      \"when-env\": [],\n      \"run\": [\"run-should-not-start\"]\n    }}{hold_entry}\n  }}\n}}"
    );
    // `scratch.write_configuration` writes the fixture's only configuration file.
    scratch.write_configuration(&configuration);
}

/// Writes a configuration for the default empty `package` entry plus a slow hold segment.
/// Why:
/// The shipped default's `package` entry has no switches,
/// and Starship's package module shows without a detection scan.
pub fn write_package_default_configuration(scratch: &WorkerScratch) {
    // This configuration names only the hold segment and leaves the default package entry intact.
    let configuration: &str = r#"{
  "lines": [{"start": ["package", "hold"], "end": []}],
  "segments": {
    "hold": {
      "when-folder-has": ["hold-marker"],
      "run": ["hold-tool"]
    }
  }
}"#;
    scratch.write_configuration(configuration);
}

/// Parses a marker line holding a process number and its process group.
/// `(i32, i32)` is a pair of Linux process and group numbers;
/// its sibling a named struct would add fields for only two numbers.
/// Why:
/// The hold stand-in writes these numbers so the test can check the whole worker group ended.
pub fn parse_process_and_group(marker_text: &str) -> (i32, i32) {
    // `.split_whitespace()` yields the marker's fields; `.next()` takes the first token.
    let mut fields = marker_text.split_whitespace();
    // `expect` takes the first token out or ends the test with a message.
    let pid: i32 = fields
        .next()
        .expect("marker holds a process number")
        .parse()
        .expect("process number is an integer");
    // `expect` takes the second token out or ends the test with a message.
    let group: i32 = fields
        .next()
        .expect("marker holds a process group")
        .parse()
        .expect("process group is an integer");
    // `(pid, group)` is the pair returned to the test.
    return (pid, group);
}

/// Parses a marker line holding a process,
/// its child and their process group.
/// `(i32, i32, i32)` is that triple of Linux process numbers;
/// its sibling a record type would name them,
/// but the test reads them once.
/// Why:
/// The slow tool stand-in writes its own process,
/// its background child and their group.
pub fn parse_child_and_group(marker_text: &str) -> (i32, i32, i32) {
    // `.split_whitespace().collect()` copies the marker's tokens into a list.
    let fields: Vec<&str> = marker_text.split_whitespace().collect();
    // The marker must hold exactly three tokens.
    assert_eq!(
        fields.len(),
        3,
        "tool child marker holds tool process, child process and group: {marker_text}"
    );
    // `parse().expect(...)` reads each token as a process number.
    let process_number: i32 = fields[0].parse().expect("tool process number");
    let child_number: i32 = fields[1].parse().expect("tool child process number");
    let group_number: i32 = fields[2].parse().expect("tool process group number");
    // `(processNumber, childNumber, groupNumber)` is the triple returned to the test.
    return (process_number, child_number, group_number);
}

/// What:
/// Writes the switch marker file that turns one segment on.
/// Why:
/// Each on test writes the exact file its segment configuration names.
pub fn write_switch_marker(
    scratch: &WorkerScratch,
    folder: &Path,
    segment_name: &str,
) {
    // `.join` builds the marker file path inside the working folder.
    let marker_path: PathBuf = folder.join(segment_switch_marker(segment_name));
    // `scratch.write_file` writes an empty marker file.
    scratch.write_file(&marker_path, "");
}
