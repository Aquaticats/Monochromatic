//! What:
//!     Real invocations of the built Rust `mvm` and today's TypeScript program for `spot-providers`.
//! Why:
//!     The Rust program must answer the command itself with today's lines and exit status,
//!     without starting Node,
//!     over every log shape the command reads.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // spot-providers.test.ts: run both programs over the same log folders and compare their streams.
//! ```

// What: `#![cfg(unix)]` builds this test binary only on Unix systems.
// Why:  the trap script, permissions and `/bin/sh` are Unix calls.
#![cfg(unix)]

/// Gives this test binary an empty home before main.
use monochromatic_empty_home as _;

/// Turns the logger's file sink off for programs this test starts.
mod file_sink_off;

/// Import the filesystem calls that build the log folders and the trap.
use std::fs;
/// Import `PermissionsExt` to make the trap executable.
use std::os::unix::fs::PermissionsExt as _;
/// Import the borrowed and owned path types.
use std::path::{
    Path,
    PathBuf,
};
/// Import the process builder and its finished output.
use std::process::{
    Command,
    Output,
};
/// Import the disposable folder builder.
use tempfile::{
    Builder,
    TempDir,
};

/// The built `mvm` binary under test.
const BIN: &str = env!("CARGO_BIN_EXE_mvm");

/// The moment every case judges its log at;
/// a boundary input,
/// not a capture.
const FIXED_NOW_MS: i64 = 1_798_758_900_000;

/// A kept line's moment three hours before the fixed clock;
/// a boundary input.
const THREE_HOURS_AGO: &str = "2026-12-31T20:15:00.000Z";

/// A taken-away line's moment half an hour before the fixed clock;
/// a boundary input.
const HALF_HOUR_AGO: &str = "2026-12-31T22:45:00.000Z";

/// A taken-away line's moment exactly one hour before the fixed clock;
/// a boundary input.
const ONE_HOUR_AGO: &str = "2026-12-31T22:15:00.000Z";

/// The log file name today's program reads.
const LOG_FILE_NAME: &str = "spot-machine-log.jsonl";

/// The exit status a handed-over call ends with through the trap Node.
const TRAP_EXIT_STATUS: i32 = 77;

/// A disposable folder holding a trap `node`,
/// its marker,
/// a home and a hosts file.
struct Trap {
    /// The folder kept alive while the test runs.
    _root: TempDir,
    /// The only folder on the Rust program's PATH.
    bin: PathBuf,
    /// The file the trap writes when started.
    marker: PathBuf,
    /// The home folder given to the child.
    home: PathBuf,
    /// The empty hosts file given to the child.
    hosts: PathBuf,
}

/// One log shape the two programs must answer alike.
struct Scenario {
    /// The case's name in failure messages.
    name: &'static str,
    /// Makes the case's log folder.
    prepare: fn(&Path),
    /// The exact standard output both programs print.
    expected: &'static str,
}

/// Build a kept log line.
fn kept_line(
    provider: &str,
    at: &str,
) -> String {
    return format!(
        "{{\"provider\":\"{provider}\",\"readyAt\":\"{at}\",\"endedAt\":\"{at}\",\"end\":\"kept\"}}"
    );
}

/// Build a taken-away log line.
fn taken_line(
    provider: &str,
    at: &str,
) -> String {
    return format!(
        "{{\"provider\":\"{provider}\",\"readyAt\":\"{at}\",\"endedAt\":\"{at}\",\"end\":\"taken-away\",\"reason\":\"spot-taken-back\"}}"
    );
}

/// Build a taken-away log line carrying the machine's name.
fn named_taken_line(
    provider: &str,
    at: &str,
    machine_name: &str,
) -> String {
    return format!(
        "{{\"provider\":\"{provider}\",\"readyAt\":\"{at}\",\"endedAt\":\"{at}\",\"end\":\"taken-away\",\"reason\":\"spot-taken-back\",\"machineName\":\"{machine_name}\"}}"
    );
}

/// Write one log file with the lines given,
/// newline terminated.
fn write_log_file(
    dir: &Path,
    file_name: &str,
    lines: &[String],
) {
    fs::create_dir_all(dir).expect("the log folder must be creatable");
    let mut text: String = lines.join("\n");
    text.push('\n');
    fs::write(dir.join(file_name), text).expect("the log file must be writable");
}

/// The no-log case creates no log folder.
fn no_log(_dir: &Path) {}

/// The one-provider case writes one kept line to the current log.
fn one_provider(dir: &Path) {
    write_log_file(dir, LOG_FILE_NAME, &[kept_line("beam", THREE_HOURS_AGO)]);
}

/// The naughty case writes one taken-away line inside the window.
fn naughty_provider(dir: &Path) {
    write_log_file(dir, LOG_FILE_NAME, &[taken_line("beam", HALF_HOUR_AGO)]);
}

/// The just-ended case writes one taken-away line exactly at the window's end.
fn ended_window(dir: &Path) {
    write_log_file(dir, LOG_FILE_NAME, &[taken_line("beam", ONE_HOUR_AGO)]);
}

/// The broken-line case writes one valid line among torn,
/// unknown and incomplete lines.
fn broken_lines(dir: &Path) {
    fs::create_dir_all(dir).expect("the log folder must be creatable");
    let lines: Vec<String> = vec![
        kept_line("beam", THREE_HOURS_AGO),
        String::from("{\"provider\":\"beam\","),
        String::from("[]"),
        String::from("null"),
        format!(
            "{{\"provider\":\"\",\"readyAt\":\"{THREE_HOURS_AGO}\",\"endedAt\":\"{THREE_HOURS_AGO}\",\"end\":\"kept\"}}"
        ),
        format!(
            "{{\"provider\":\"beam\",\"readyAt\":\"{THREE_HOURS_AGO}\",\"endedAt\":\"not a moment\",\"end\":\"kept\"}}"
        ),
        format!(
            "{{\"provider\":\"beam\",\"readyAt\":\"{THREE_HOURS_AGO}\",\"endedAt\":\"{THREE_HOURS_AGO}\",\"end\":\"taken-away\"}}"
        ),
        format!(
            "{{\"provider\":\"beam\",\"readyAt\":\"{THREE_HOURS_AGO}\",\"endedAt\":\"{THREE_HOURS_AGO}\",\"end\":\"gone\"}}"
        ),
        String::from("   "),
        String::from("{\"provider\":\"beam\","),
    ];
    fs::write(dir.join(LOG_FILE_NAME), lines.join("\n")).expect("the log file must be writable");
}

/// The machine-name case writes one taken-away line naming its machine.
fn named_line(dir: &Path) {
    write_log_file(
        dir,
        LOG_FILE_NAME,
        &[named_taken_line("gcloud", HALF_HOUR_AGO, "mvm-dev-01")],
    );
}

/// The unreadable-log case puts a folder where the log file belongs,
/// because no account reads a folder as a file,
/// while root reads past every mode.
fn unreadable_log(dir: &Path) {
    fs::create_dir_all(dir.join(LOG_FILE_NAME))
        .expect("the folder in the log's place must be creatable");
}

/// The seven cases both programs answer.
const SCENARIOS: [Scenario; 7] = [
    Scenario {
        name: "no log",
        prepare: no_log,
        expected: "no spot provider is in the spot-machine log yet\n",
    },
    Scenario {
        name: "one provider",
        prepare: one_provider,
        expected: "beam: good; last day 1 kept, 0 taken away; all lines 1 kept, 0 taken away; no machine taken away\n",
    },
    Scenario {
        name: "naughty one",
        prepare: naughty_provider,
        expected: "beam: naughty; last day 0 kept, 1 taken away; all lines 0 kept, 1 taken away; last taken away 2026-12-31T22:45:00.000Z, naughty until 2026-12-31T23:45:00.000Z\n",
    },
    Scenario {
        name: "window just ended",
        prepare: ended_window,
        expected: "beam: good; last day 0 kept, 1 taken away; all lines 0 kept, 1 taken away; last taken away 2026-12-31T22:15:00.000Z\n",
    },
    Scenario {
        name: "line with machine name",
        prepare: named_line,
        expected: "gcloud: naughty; last day 0 kept, 1 taken away; all lines 0 kept, 1 taken away; last taken away 2026-12-31T22:45:00.000Z, naughty until 2026-12-31T23:45:00.000Z\n",
    },
    Scenario {
        name: "broken line",
        prepare: broken_lines,
        expected: "beam: good; last day 1 kept, 0 taken away; all lines 1 kept, 0 taken away; no machine taken away\n",
    },
    Scenario {
        name: "unreadable log",
        prepare: unreadable_log,
        expected: "no spot provider is in the spot-machine log yet\n",
    },
];

/// Make one disposable folder with a trap `node` script.
fn make_trap() -> Trap {
    let root: TempDir = Builder::new()
        .prefix("mvm-spot-providers-")
        .tempdir_in(env!("CARGO_TARGET_TMPDIR"))
        .expect("the trap folder must be creatable");
    let bin: PathBuf = root.path().join("bin");
    fs::create_dir_all(bin.as_path()).expect("the bin folder must be creatable");
    let marker: PathBuf = root.path().join("node-started");
    let script: PathBuf = bin.join("node");
    fs::write(script.as_path(), "#!/bin/sh\n: > \"$MARKER\"\nexit 77\n")
        .expect("the trap script must be writable");
    fs::set_permissions(script.as_path(), fs::Permissions::from_mode(0o700))
        .expect("the trap script must be executable");
    let home: PathBuf = root.path().join("home");
    fs::create_dir_all(home.as_path()).expect("the home folder must be creatable");
    let hosts: PathBuf = root.path().join("hosts.json");
    fs::write(hosts.as_path(), "{}").expect("the hosts file must be writable");
    return Trap {
        _root: root,
        bin,
        marker,
        home,
        hosts,
    };
}

/// Find Node on this test process's PATH.
fn node_on_path() -> PathBuf {
    let path = std::env::var_os("PATH").expect("this test needs PATH to find Node");
    for folder in std::env::split_paths(path.as_os_str()) {
        let candidate: PathBuf = folder.join("node");
        if let Ok(metadata) = fs::metadata(candidate.as_path())
            && metadata.is_file()
            && ((metadata.permissions().mode() & 0o111) != 0)
        {
            return candidate;
        }
    }
    panic!("no executable node on PATH");
}

/// Run one program with only the trap folder on PATH and the fixed clock.
fn run_program(
    program: &Path,
    words: &[&str],
    dir: &Path,
    trap: &Trap,
) -> Output {
    let mut command = Command::new(program);
    command.args(words);
    command.env_clear();
    command.env("HOME", trap.home.as_os_str());
    command.env("PATH", trap.bin.as_os_str());
    command.env("MARKER", trap.marker.as_os_str());
    command.env("MVM_HOSTS_FILE", trap.hosts.as_os_str());
    command.env("MVM_SPOT_MACHINE_LOG_DIR", dir.as_os_str());
    command.env("MVM_TEST_CLOCK_MS", FIXED_NOW_MS.to_string());
    return file_sink_off::with_file_sink_off(command)
        .output()
        .expect("the program under test must start");
}

/// Remove a marker left by one run before the next run.
fn clear_marker(trap: &Trap) {
    if trap.marker.exists() {
        fs::remove_file(trap.marker.as_path()).expect("the old marker must be removable");
    }
}

/// Both programs print the same lines and exit status for every log shape,
/// and the Rust one never starts Node.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// it('prints the same lines as today for every log shape', () => { ... });
/// ```
#[test]
fn both_programs_answer_spot_providers_scenarios_word_for_word() {
    let trap: Trap = make_trap();
    let node: PathBuf = node_on_path();
    let cli_path: PathBuf = Path::new(env!("CARGO_MANIFEST_DIR")).join("../cli/src/cli.ts");
    for scenario in SCENARIOS {
        let dir: PathBuf = trap._root.path().join(scenario.name.replace(' ', "-"));
        (scenario.prepare)(dir.as_path());
        clear_marker(&trap);
        let rust_output: Output =
            run_program(Path::new(BIN), &["spot-providers"], dir.as_path(), &trap);
        let rust_node_started: bool = trap.marker.exists();
        clear_marker(&trap);
        let ts_output: Output = run_program(
            node.as_path(),
            &[
                cli_path.to_str().expect("the checkout path must be UTF-8"),
                "spot-providers",
            ],
            dir.as_path(),
            &trap,
        );
        let ts_node_started: bool = trap.marker.exists();
        assert!(
            !rust_node_started,
            "mvm spot-providers must not start Node for the {} case",
            scenario.name
        );
        assert!(
            !ts_node_started,
            "today's spot-providers must not start Node for the {} case",
            scenario.name
        );
        let rust_stdout: String =
            String::from_utf8_lossy(rust_output.stdout.as_slice()).into_owned();
        let rust_stderr: String =
            String::from_utf8_lossy(rust_output.stderr.as_slice()).into_owned();
        let ts_stdout: String = String::from_utf8_lossy(ts_output.stdout.as_slice()).into_owned();
        let ts_stderr: String = String::from_utf8_lossy(ts_output.stderr.as_slice()).into_owned();
        assert_ne!(
            rust_output.status.code(),
            Some(TRAP_EXIT_STATUS),
            "the Rust program handed the {} case to Node",
            scenario.name
        );
        assert_eq!(
            (
                rust_output.status.code(),
                rust_stdout.as_str(),
                rust_stderr.as_str()
            ),
            (
                ts_output.status.code(),
                ts_stdout.as_str(),
                ts_stderr.as_str()
            ),
            "the two programs must answer the {} case alike",
            scenario.name
        );
        assert_eq!(
            rust_output.status.code(),
            Some(0),
            "the {} case must exit 0",
            scenario.name
        );
        assert_eq!(
            rust_stdout, scenario.expected,
            "the {} case must print today's lines",
            scenario.name
        );
        assert_eq!(
            rust_stderr, "",
            "the {} case must print nothing on standard error",
            scenario.name
        );
    }
}

/// The package's spot-providers command controls pass when they start the Rust program.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// it('runs spot-providers-command.unit.test.ts with the Rust program', () => { ... });
/// ```
#[test]
fn spot_providers_command_controls_pass_with_rust_program() {
    let root: TempDir = Builder::new()
        .prefix("mvm-spot-providers-controls-")
        .tempdir_in(env!("CARGO_TARGET_TMPDIR"))
        .expect("the controls folder must be creatable");
    let hosts: PathBuf = root.path().join("hosts.json");
    fs::write(hosts.as_path(), "{}").expect("the hosts file must be writable");
    let cli_folder: PathBuf = Path::new(env!("CARGO_MANIFEST_DIR")).join("../cli");
    let test_file: PathBuf = cli_folder.join("src/spot-providers-command.unit.test.ts");
    let output: Output = Command::new(node_on_path())
        .arg(test_file.as_path())
        .current_dir(cli_folder.as_path())
        .env("HOME", root.path().as_os_str())
        .env("MVM_HOSTS_FILE", hosts.as_os_str())
        .env("MVM_PROGRAM_UNDER_TEST", BIN)
        .env_remove("MVM_SPOT_MACHINE_LOG_DIR")
        .env_remove("MVM_TEST_CLOCK_MS")
        .output()
        .expect("Node must start the spot-providers command controls");
    assert!(
        output.status.success(),
        "the spot-providers command controls failed with the Rust program:\n{}\n{}",
        String::from_utf8_lossy(output.stdout.as_slice()),
        String::from_utf8_lossy(output.stderr.as_slice())
    );
}
