//! What:
//!  The native inert stand-in program for the parallel launcher tests.
//!  Copied under the names `podman` and `systemd-run` on a disposable fixture `PATH`,
//!  it records calls,
//!  reads and updates a JSON image registry,
//!  and answers like the TypeScript capture stand-ins without starting containers or units.
//! Why:
//!  The Rust tests exercise the real launcher executable with injected stand-ins and no Node or shell fixture programs.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // const role = path.basename(process.argv[1]);
//! ```

/// Gives this test binary an empty home before main.
#[cfg(test)]
use monochromatic_empty_home as _;

/// Import the signal named by the fixture configuration.
use monochromatic_mutation_test_cli_cargo_mutants::bounded_tool_fixture_actions::signal_named;
/// Import the process id and signal sender for an interrupted unit stand-in.
use rustix::process::{
    getpid,
    kill_process,
};
/// Import the JSON serializer for recorded call files.
use serde::Serialize;
/// Import the ordered environment map for recorded call environments.
use std::collections::BTreeMap;
/// Import writing exact bytes to standard error and output.
use std::io::Write;
/// Import path types for fixture files and directories.
use std::path::{
    Path,
    PathBuf,
};
/// Import durations for the sleeping and signaled stand-ins.
use std::time::Duration;

/// What:
///  `PodmanCallRecord` is one recorded Podman stand-in call with its arguments and full environment.
///  `args` owns the argument words because serde serializes the record after the call,
///  and the `BTreeMap` keeps environment keys in sorted order so the fixture bytes stay stable.
/// Why:
///  The launcher tests compare the exact arguments and the replacement inspection environment.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type PodmanCallRecord = { args: string[]; environment: Record<string, string> };
/// ```
#[derive(Serialize)]
struct PodmanCallRecord {
    /// Argument words passed to the stand-in.
    args: Vec<String>,
    /// Complete environment seen by the stand-in.
    environment: BTreeMap<String, String>,
}

/// What:
///  `SystemdRunCallRecord` is one recorded systemd-run stand-in call.
///  `unit` owns the unit name read from `--unit=`,
///  `args` owns the full argument list and the `BTreeMap` stores the inherited environment sorted.
/// Why:
///  The launcher tests compare the exact systemd-run arguments and inherited environment for each unit.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type SystemdRunCallRecord = { unit: string; args: string[]; environment: Record<string, string> };
/// ```
#[derive(Serialize)]
struct SystemdRunCallRecord {
    /// Unit name parsed from the `--unit=` argument.
    unit: String,
    /// Full argument list after the program name.
    args: Vec<String>,
    /// Inherited environment seen by the stand-in.
    environment: BTreeMap<String, String>,
}

/// What:
///  Write exact text to standard error without panicking on a closed pipe.
/// Why:
///  A stand-in answer is fixed text and a failed write must not hang or panic another test.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// process.stderr.write(text);
/// ```
fn write_stderr(text: &str) {
    // What: Write the UTF-8 bytes to standard error and ignore a closed stream.
    // Why: The parent captures the text; a closed pipe just means nobody reads it.
    let _written: std::io::Result<()> = std::io::stderr().write_all(text.as_bytes());
}

/// What:
///  Write exact text to standard output without panicking on a closed pipe.
/// Why:
///  Podman inspection output is captured by the launcher and a closed pipe must not crash the stand-in.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// process.stdout.write(text);
/// ```
fn write_stdout(text: &str) {
    // What: Write the UTF-8 bytes to standard output and ignore a closed stream.
    // Why: The launcher captures standard output; a closed pipe just means nobody reads it.
    let _written: std::io::Result<()> = std::io::stdout().write_all(text.as_bytes());
}

/// What:
///  Read the fixture directory from `FAKE_DIR` or report a stand-in refusal.
/// Why:
///  Every stand-in call records its artifacts under that directory.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const dir = process.env.FAKE_DIR;
/// ```
fn fixture_directory() -> Result<PathBuf, i32> {
    // What: Match the environment variable required by both stand-in roles.
    // Why: Without it there is nowhere to record calls or keep the fake registry.
    return match std::env::var("FAKE_DIR") {
        Ok(value) => Ok(PathBuf::from(value)),
        Err(_) => {
            // What: Report the missing directory on standard error.
            // Why: The launcher turns this nonzero stand-in answer into a visible failed start.
            write_stderr("stand-in FAKE_DIR is not set\n");
            Err(125)
        }
    };
}

/// What:
///  Read the process environment into a sorted map.
/// Why:
///  Both stand-in call records store the whole environment with deterministic key order.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// Object.fromEntries(Object.keys(process.env).sort().map((key) => [key, process.env[key]]));
/// ```
fn environment_map() -> BTreeMap<String, String> {
    // What: Collect every inherited variable into the sorted map type.
    // Why: BTreeMap ordering matches the captured sorted environment objects.
    return std::env::vars().collect();
}

/// What:
///  Serialize one record into compact JSON without a trailing newline.
/// Why:
///  Recorded call files and the fake registry match the compact `JSON.stringify` bytes.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// JSON.stringify(value);
/// ```
fn compact_json<T: Serialize>(value: &T) -> Result<String, i32> {
    // What: Serialize the record or answer the stand-in failure code.
    // Why: Serialization cannot fail for these fixed records, yet a failure stays a refused answer.
    return match serde_json::to_string(value) {
        Ok(text) => Ok(text),
        Err(_) => {
            // What: Report the serialization failure on standard error.
            // Why: The launcher sees a nonzero status instead of a silent partial record.
            write_stderr("stand-in serialization failed\n");
            Err(125)
        }
    };
}

/// What:
///  Append one JSON record line to a fixture call log.
/// Why:
///  Podman calls run one after another and every call must stay visible to the test.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// fs.appendFileSync(log, JSON.stringify(record) + '\n');
/// ```
fn append_record<T: Serialize>(
    log_path: &Path,
    record: &T,
) -> Result<(), i32> {
    // What: Build the compact JSON text first.
    // Why: The whole line is written before the log file is opened for appending.
    let line: String = compact_json(record)?;
    // What: Open or create the call log for appending.
    // Why: Each call adds one line while earlier calls stay.
    let opened = std::fs::OpenOptions::new()
        .create(true)
        .append(true)
        .open(log_path);
    let mut file = match opened {
        Ok(value) => value,
        Err(_) => {
            // What: Report the unreadable fixture log path.
            // Why: The test cannot compare calls when the stand-in cannot record them.
            write_stderr("stand-in could not open the call log\n");
            return Err(125);
        }
    };
    // What: Write the JSON line and its newline terminator.
    // Why: The test splits the log on newlines and parses each non-empty line.
    let written = file
        .write_all(line.as_bytes())
        .and_then(|()| return file.write_all(b"\n"));
    return match written {
        Ok(()) => Ok(()),
        Err(_) => {
            // What: Report the failed log write.
            // Why: A missing call would make the fixture comparison silently incomplete.
            write_stderr("stand-in could not write the call log\n");
            Err(125)
        }
    };
}

/// What:
///  Read the fake image registry or start with an empty one.
/// Why:
///  A missing registry file means no image reference is known yet.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// fs.existsSync(registryFile) ? JSON.parse(fs.readFileSync(registryFile, 'utf8')) : {};
/// ```
fn read_registry(path: &Path) -> Result<BTreeMap<String, String>, i32> {
    // What: Read the registry file text.
    // Why: The fake image references and IDs live in this small JSON object.
    let text = match std::fs::read_to_string(path) {
        Ok(value) => value,
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => {
            return Ok(BTreeMap::<String, String>::new());
        }
        Err(_) => {
            // What: Report the unreadable registry on standard error.
            // Why: The stand-in cannot answer inspection honestly without its registry.
            write_stderr("stand-in could not read the image registry\n");
            return Err(125);
        }
    };
    // What: Parse the registry object into the sorted map.
    // Why: The map serializes back with sorted keys matching the captured bytes.
    return match serde_json::from_str::<BTreeMap<String, String>>(text.as_str()) {
        Ok(registry) => Ok(registry),
        Err(_) => {
            // What: Report a malformed registry.
            // Why: A bad fixture JSON must fail loudly instead of answering an empty registry.
            write_stderr("stand-in could not parse the image registry\n");
            Err(125)
        }
    };
}

/// What:
///  Write the sorted fake image registry back to its JSON file.
/// Why:
///  A Podman tag call changes the registry that later inspections and the test read.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// fs.writeFileSync(registryFile, JSON.stringify(sortedRegistry));
/// ```
fn write_registry(
    path: &Path,
    registry: &BTreeMap<String, String>,
) -> Result<(), i32> {
    // What: Serialize the registry compactly with sorted keys.
    // Why: The capture wrote JSON.stringify of sorted entries without a newline.
    let text: String = compact_json(registry)?;
    // What: Write the registry text back to its file.
    // Why: Later image inspections observe the new tag mapping.
    return match std::fs::write(path, text.as_bytes()) {
        Ok(()) => Ok(()),
        Err(_) => {
            // What: Report the failed registry write.
            // Why: A lost tag update would make the following inspection disagree with reality.
            write_stderr("stand-in could not write the image registry\n");
            Err(125)
        }
    };
}

/// What:
///  Run the inert Podman stand-in with the given arguments.
/// Why:
///  The launcher's inspection and tag calls get the captured registry and failure answers without real Podman.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// if (args[0] === 'image' && args[1] === 'inspect') { ... }
/// if (args[0] === 'tag') { ... }
/// ```
fn run_podman(args: &[String]) -> i32 {
    // What: Find the fixture directory or answer the stand-in failure code.
    // Why: Calls and the registry live under that directory.
    let directory: PathBuf = match fixture_directory() {
        Ok(value) => value,
        Err(code) => return code,
    };
    // What: Ensure the fixture directory exists.
    // Why: A first call may see the directory before the test wrote other files.
    if std::fs::create_dir_all(directory.as_path()).is_err() {
        write_stderr("stand-in could not create the fixture directory\n");
        return 125;
    }
    // What: Read the full sorted environment for the call record.
    // Why: The launch checks the replacement inspection environment.
    let environment: BTreeMap<String, String> = environment_map();
    // What: Build the call record for this invocation.
    // Why: Every call is compared with the captured arguments and environment.
    let record: PodmanCallRecord = PodmanCallRecord {
        args: args.to_vec(),
        environment,
    };
    // What: Append the call record before answering.
    // Why: A failed call is part of the oracle too.
    if let Err(code) = append_record(&directory.join("podman-calls.log"), &record) {
        return code;
    }
    // What: Read the first argument word or empty text when absent.
    // Why: Podman's first word chooses the inspection or tag behavior.
    let first: &str = args.first().map(String::as_str).unwrap_or("");
    // What: Read the configured failing mode or empty text.
    // Why: The fixture's `FAKE_FAIL=tag` exercises the tag failure path.
    let failing: String = std::env::var("FAKE_FAIL").unwrap_or_default();
    // What: Refuse a tag call configured to fail.
    // Why: The launcher must stop and report the stand-in's error text.
    if first == "tag" && failing == "tag" {
        write_stderr("fake podman failure: tag\n");
        return 125;
    }
    // What: Handle an image inspection call.
    // Why: The launcher checks every unit reference with `podman image inspect`.
    if first == "image" && args.get(1).map(String::as_str) == Some("inspect") {
        // What: Read the inspected reference or empty text.
        // Why: The reference indexes the fake registry.
        let reference: &str = args.get(2).map(String::as_str).unwrap_or("");
        // What: Build the registry file path.
        // Why: The fake registry lives in the fixture directory.
        let registry_path: PathBuf = directory.join("images.json");
        // What: Read the current registry or fail the answer.
        // Why: A malformed registry is a stand-in error.
        let registry = match read_registry(registry_path.as_path()) {
            Ok(value) => value,
            Err(code) => return code,
        };
        // What: Look up the inspected reference in the registry.
        // Why: Missing references answer like Podman with status 125 and `image not known`.
        let known = match registry.get(reference) {
            Some(value) => value,
            None => {
                write_stderr(format!("Error: {reference}: image not known\n").as_str());
                return 125;
            }
        };
        // What: Answer a short image ID when the fixture asks for it.
        // Why: The launcher must count a non-content-addressed answer as missing.
        let shown: &str = if std::env::var("FAKE_SHORT_IMAGE_ID").as_deref() == Ok("1") {
            "abc"
        } else {
            known.as_str()
        };
        write_stdout(format!("{shown}\n").as_str());
        return 0;
    }
    // What: Handle a tag call.
    // Why: The launcher's `--from-tag` path points each unit tag at the source image ID.
    if first == "tag" {
        // What: Read the source operand or empty text.
        // Why: It names either a registry reference or a full image ID.
        let source_operand: &str = args.get(1).map(String::as_str).unwrap_or("");
        // What: Read the target reference or empty text.
        // Why: The new tag is recorded under this reference.
        let target: &str = args.get(2).map(String::as_str).unwrap_or("");
        // What: Build the registry file path.
        // Why: The tag update rewrites the fake registry.
        let registry_path: PathBuf = directory.join("images.json");
        // What: Read the current registry or fail the answer.
        // Why: The source lookup and target update need the current entries.
        let mut registry = match read_registry(registry_path.as_path()) {
            Ok(value) => value,
            Err(code) => return code,
        };
        // What: Resolve the source operand by reference or by full image ID.
        // Why: The launcher tags by full ID instead of a possibly moving source tag.
        let source: String = match registry.get(source_operand) {
            Some(value) => value.clone(),
            None => {
                if registry
                    .values()
                    .any(|value| return value == source_operand)
                {
                    String::from(source_operand)
                } else {
                    write_stderr(format!("Error: {source_operand}: image not known\n").as_str());
                    return 125;
                }
            }
        };
        // What: Use the configured wrong landing image when the fixture asks for it.
        // Why: The wrong-landing case proves the launcher reads the tag back.
        let landed: String = match std::env::var("FAKE_TAG_LANDS_ON") {
            Ok(value) => value,
            Err(_) => source,
        };
        // What: Record the new tag mapping.
        // Why: Later inspections of the target reference read this value.
        let _previous: Option<String> = registry.insert(String::from(target), landed);
        // What: Write the updated registry or fail the answer.
        // Why: The launcher's read-back inspection reads this file.
        if let Err(code) = write_registry(registry_path.as_path(), &registry) {
            return code;
        }
        return 0;
    }
    // What: Refuse an unexpected Podman invocation.
    // Why: A wrong launcher argument list must fail visibly instead of silently succeeding.
    write_stderr("unexpected podman call\n");
    return 125;
}

/// What:
///  Run the inert systemd-run stand-in with the given arguments.
/// Why:
///  The launcher's unit starts record their exact arguments and environment without starting real units.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const unit = (args.find((arg) => arg.startsWith('--unit=')) ?? '--unit=').slice('--unit='.length);
/// ```
fn run_systemd_run(args: &[String]) -> i32 {
    // What: Find the fixture directory or answer the stand-in failure code.
    // Why: Unit call files and pid files live under that directory.
    let directory: PathBuf = match fixture_directory() {
        Ok(value) => value,
        Err(code) => return code,
    };
    // What: Read the unit name from the first `--unit=` argument.
    // Why: The unit name keys the call file and selects failure or signal behavior.
    let unit: String = match args
        .iter()
        .find(|argument| return argument.starts_with("--unit="))
    {
        Some(argument) => String::from(&argument["--unit=".len()..]),
        None => String::new(),
    };
    // What: Build the call and pid directories.
    // Why: One file per unit keeps concurrent starts from interleaving their records.
    let calls_directory: PathBuf = directory.join("systemd-run-calls");
    let pids_directory: PathBuf = directory.join("pids");
    if std::fs::create_dir_all(calls_directory.as_path()).is_err()
        || std::fs::create_dir_all(pids_directory.as_path()).is_err()
    {
        write_stderr("stand-in could not create the unit directories\n");
        return 125;
    }
    // What: Record this stand-in process id under the unit name.
    // Why: The launcher interruption test waits for the unit start to begin without signaling it.
    let pid_text: String = std::process::id().to_string();
    if std::fs::write(
        pids_directory.join(format!("{unit}.pid")),
        pid_text.as_bytes(),
    )
    .is_err()
    {
        write_stderr("stand-in could not write the pid file\n");
        return 125;
    }
    // What: Build the call record with the inherited environment.
    // Why: The launcher tests compare the exact systemd-run arguments and inherited environment.
    let record: SystemdRunCallRecord = SystemdRunCallRecord {
        unit: unit.clone(),
        args: args.to_vec(),
        environment: environment_map(),
    };
    // What: Serialize the call record compactly.
    // Why: The fixture reads one JSON object per unit file.
    let text: String = match compact_json(&record) {
        Ok(value) => value,
        Err(code) => return code,
    };
    // What: Write this unit's call record file.
    // Why: The test reads calls sorted by unit name after the launcher finishes.
    if std::fs::write(
        calls_directory.join(format!("{unit}.json")),
        text.as_bytes(),
    )
    .is_err()
    {
        write_stderr("stand-in could not write the unit call file\n");
        return 125;
    }
    // What: Check whether this unit refuses to start.
    // Why: The refused-unit case gives systemd-run's error text and status one.
    if std::env::var("FAKE_SYSTEMD_FAIL_UNIT").as_deref() == Ok(unit.as_str()) {
        write_stderr(
            format!(
                "Failed to start transient service unit: fake systemd-run failure for {unit}\n"
            )
            .as_str(),
        );
        return 1;
    }
    // What: Check whether this unit interrupts itself with a signal.
    // Why: The interrupted unit start ends without output and reports status one from the launcher.
    if std::env::var("FAKE_SYSTEMD_SIGNAL_UNIT").as_deref() == Ok(unit.as_str()) {
        // What: Read the configured signal name or default to SIGTERM.
        // Why: The fixture pins the signal forwarding and status behavior.
        let signal_name: String =
            std::env::var("FAKE_SYSTEMD_SIGNAL").unwrap_or_else(|_| return String::from("SIGTERM"));
        // What: Convert the signal name to a typed signal.
        // Why: The stand-in sends the signal to itself as its own interruption.
        let signal = match signal_named(signal_name.as_str()) {
            Some(value) => value,
            None => {
                write_stderr("stand-in signal name is unknown\n");
                return 125;
            }
        };
        // What: Send the signal to this stand-in process.
        // Why: The launcher observes a signaled end as status one with no stderr text.
        let _sent: Result<(), rustix::io::Errno> = kill_process(getpid(), signal);
        // What: Keep the process alive long enough for signal delivery when it is ignored.
        // Why: A refused or delayed signal must still end with a status the launcher sees.
        std::thread::sleep(Duration::from_millis(1000));
        return 1;
    }
    // What: Check whether this unit sleeps while the launcher test interrupts the launcher.
    // Why: The launcher interruption case observes the running stand-in after the launcher ends.
    if std::env::var("FAKE_SYSTEMD_SLEEP_UNIT").as_deref() == Ok(unit.as_str()) {
        std::thread::sleep(Duration::from_millis(2000));
        return 0;
    }
    // What: Answer success for a normal unit start without starting anything.
    // Why: The stand-in is inert and the launcher only needs the recorded accepted start.
    return 0;
}

/// What:
///  Select the stand-in role from the invoked program name and exit with its answer.
/// Why:
///  Copying this native helper under the names `podman` and `systemd-run` gives the launcher its inert stand-ins.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const role = path.basename(process.argv[1]);
/// process.exit(role === 'podman' ? runPodman(args) : runSystemdRun(args));
/// ```
fn main() {
    // What: Collect the invoked path and arguments as OS strings.
    // Why: The copied file name selects the stand-in role.
    let raw_arguments: Vec<std::ffi::OsString> = std::env::args_os().collect();
    // What: Read the invoked program's file name.
    // Why: The same binary serves as both stand-ins under two copied names.
    let role: String = match raw_arguments.first() {
        Some(path) => Path::new(path)
            .file_name()
            .map(|name| return name.to_string_lossy().into_owned())
            .unwrap_or_default(),
        None => String::new(),
    };
    // What: Convert the argument words after the program name into owned text.
    // Why: Both stand-in roles inspect the words as strings.
    let arguments: Vec<String> = raw_arguments
        .iter()
        .skip(1)
        .map(|argument| return argument.to_string_lossy().into_owned())
        .collect();
    // What: Dispatch to the role named by the executable file name.
    // Why: One native helper binary serves Podman image calls and systemd-run unit starts.
    let code: i32 = match role.as_str() {
        "podman" => run_podman(arguments.as_slice()),
        "systemd-run" => run_systemd_run(arguments.as_slice()),
        _ => {
            write_stderr("unknown mutation launcher stand-in role\n");
            125
        }
    };
    // What: Exit with the stand-in answer status.
    // Why: The launcher reads the status to decide image tag existence and unit start results.
    std::process::exit(code);
}
