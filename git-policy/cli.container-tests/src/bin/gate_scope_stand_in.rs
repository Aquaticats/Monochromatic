//! A native stand-in for the gate scope fake programs.
//!
//! What:
//!  Acts as `systemd-run`,
//!  `podman` or the runner test stand-in according to the executable name,
//!  records each call in its scratch folder and answers with the fixture behavior.
//! Why:
//!  Tests exercise the real bounded runner and CLI without Node or shell fixture programs and without a real unit or container.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // A throwaway Node script named systemd-run or podman.
//! ```

/// Gives this test binary an empty home before main.
#[cfg(test)]
use monochromatic_empty_home as _;

/// Import filesystem types for the recording files.
///
/// What:
///     `OpenOptions` and `create_dir_all` write JSON lines into the scratch directory.
/// Why:
///     the stand-in records each argument array for a test to read back.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { appendFileSync, mkdirSync } from 'node:fs';
/// ```
use std::fs::{
    OpenOptions,
    create_dir_all,
};
/// Import `Write` for appending records and replying on output streams.
///
/// What:
///     `Write` provides `write_all` for files and standard streams.
/// Why:
///     the stand-in appends JSON lines and writes captured output.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// fs.appendFileSync; process.stdout.write;
/// ```
use std::io::Write;
/// Import path types for executable name and recording files.
///
/// What:
///     `Path` names the executable and records;
///     `PathBuf` owns a joined recording path.
/// Why:
///     the role is selected by the executable's file name.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { basename, join } from 'node:path';
/// ```
use std::path::{
    Path,
    PathBuf,
};
/// Import `ExitCode` for the program status.
///
/// What:
///     `ExitCode` is the typed process exit status.
/// Why:
///     every stand-in answer ends with an explicit status.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// process.exit(0);
/// ```
use std::process::ExitCode;
/// Import the sleep duration for the hanging mode.
///
/// What:
///     `Duration` is a time span.
/// Why:
///     the hang mode sleeps until the bounded runner kills it at its deadline.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// setTimeout(() => {}, 60000);
/// ```
use std::time::Duration;

/// Append one JSON array line to a recording file.
///
/// What:
///     creates the parent folder and appends `serde_json` text plus newline.
/// Why:
///     tests read the exact arguments of every stand-in call in order.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// mkdirSync(directory, { recursive: true }); appendFileSync(path, JSON.stringify(args) + '\n');
/// ```
fn record(
    directory: &Path,
    file_name: &str,
    arguments: &[String],
) {
    let _made = create_dir_all(directory);
    let file_path: PathBuf = directory.join(file_name);
    let text: String = match serde_json::to_string(arguments) {
        Ok(serialized) => serialized,
        Err(_error) => String::from("[]"),
    };
    if let Ok(mut file) = OpenOptions::new().create(true).append(true).open(file_path) {
        let _written = file.write_all(format!("{text}\n").as_bytes());
    }
}

/// Count the lines of a recording file,
/// zero when it does not exist.
///
/// What:
///     reads the calls file and counts nonempty lines.
/// Why:
///     the fail-on-call behavior needs to know which call number this one is.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const lines = fs.existsSync(path) ? fs.readFileSync(path, 'utf8').split('\n').filter((l) => l !== '').length : 0;
/// ```
fn line_count(path: &Path) -> usize {
    return match std::fs::read_to_string(path) {
        Ok(text) => text
            .split('\n')
            .filter(|line| return !line.is_empty())
            .count(),
        Err(_error) => 0,
    };
}

/// Read an environment variable,
/// returning empty text when absent.
///
/// What:
///     wraps `std::env::var` with an empty fallback.
/// Why:
///     each stand-in mode reads a few optional fixture variables.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// process.env.NAME ?? '';
/// ```
fn environment_text(name: &str) -> String {
    return std::env::var(name).unwrap_or_default();
}

/// Act as `systemd-run`.
///
/// What:
///     records the arguments,
///     counts the call,
///     fails when the fixture asks it to,
///     and otherwise names the unit it would have started.
/// Why:
///     the launch and main tip CLIs queue units through this stand-in.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// appendFileSync(...); if (fail) { stderr.write(...); exit(1); } stdout.write('Running as unit: ...');
/// ```
fn systemd_run(arguments: &[String]) -> ExitCode {
    let directory_text: String = environment_text("GATE_STAND_IN_DIR");
    let directory: &Path = Path::new(directory_text.as_str());
    let calls_path: PathBuf = directory.join("systemd-run.calls");
    let call_number: usize = line_count(calls_path.as_path()) + 1;
    if !directory_text.is_empty() {
        record(directory, "systemd-run.jsonl", arguments);
        let _calls_folder = create_dir_all(directory);
        if let Ok(mut file) = OpenOptions::new()
            .create(true)
            .append(true)
            .open(calls_path)
        {
            let _call_written = file.write_all(b"call\n");
        }
    }
    let fail_all: bool = environment_text("GATE_STAND_IN_FAIL") == "1";
    let fail_call: String = environment_text("GATE_STAND_IN_FAIL_CALL");
    if fail_all || (!fail_call.is_empty() && fail_call == call_number.to_string()) {
        let _refusal_written = std::io::stderr().write_all(
            b"Failed to start transient service unit: the stand-in was asked to refuse this start\n",
        );
        return ExitCode::from(1);
    }
    let mut unit: String = String::from("unknown");
    for argument in arguments {
        if let Some(found) = argument.strip_prefix("--unit=") {
            unit = found.to_string();
        }
    }
    let line: String = format!("Running as unit: {unit}.service\n");
    let _unit_written = std::io::stdout().write_all(line.as_bytes());
    let extra_error: String = environment_text("GATE_STAND_IN_EXTRA_STDERR");
    if !extra_error.is_empty() {
        let _extra_written = std::io::stderr().write_all(extra_error.as_bytes());
    }
    return ExitCode::SUCCESS;
}

/// Act as `podman`.
///
/// What:
///     records arguments and answers a fixed image listing or image removal result from environment variables.
/// Why:
///     replaced image removal tests need a fake image store without touching Podman.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// appendFileSync(...); if (args[0] === 'images') stdout.write(process.env.GATE_SCOPE_PODMAN_IMAGES ?? '');
/// ```
fn podman(arguments: &[String]) -> ExitCode {
    let directory_text: String = environment_text("GATE_SCOPE_PODMAN_DIR");
    if !directory_text.is_empty() {
        record(
            Path::new(directory_text.as_str()),
            "podman.jsonl",
            arguments,
        );
    }
    if arguments.first().map(String::as_str) == Some("images") {
        let images: String = environment_text("GATE_SCOPE_PODMAN_IMAGES");
        let _images_written = std::io::stdout().write_all(images.as_bytes());
        return ExitCode::SUCCESS;
    }
    if arguments.first().map(String::as_str) == Some("image")
        && arguments.get(1).map(String::as_str) == Some("rm")
    {
        let error_text: String = environment_text("GATE_SCOPE_PODMAN_RM_STDERR");
        let _rm_error_written = std::io::stderr().write_all(error_text.as_bytes());
        let status_text: String = environment_text("GATE_SCOPE_PODMAN_RM_STATUS");
        let status: u8 = status_text.parse::<u8>().unwrap_or(0);
        return ExitCode::from(status);
    }
    let _unexpected_written = std::io::stderr().write_all(b"unexpected podman call\n");
    return ExitCode::from(90);
}

/// Act as the runner test stand-in.
///
/// What:
///     chooses one outcome from the mode argument:
///     write,
///     fail,
///     lines or hang.
/// Why:
///     command-runner outcomes and refusals are captured without Node fixture programs.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const mode = args[1] ?? ''; if (mode === 'write') stdout.write('answered'); ...
/// ```
fn runner_stand_in(arguments: &[String]) -> ExitCode {
    let mode: &str = match arguments.get(1) {
        Some(value) => value.as_str(),
        None => "",
    };
    if mode == "write" {
        let _stdout_written = std::io::stdout().write_all(b"answered");
        return ExitCode::SUCCESS;
    }
    if mode == "fail" {
        let _fail_written = std::io::stderr().write_all(b"refused\n");
        return ExitCode::from(2);
    }
    if mode == "lines" {
        let mut text: String = String::new();
        for line in 1..=15 {
            text.push_str(format!("line {line}\n").as_str());
        }
        let _lines_written = std::io::stderr().write_all(text.as_bytes());
        return ExitCode::from(3);
    }
    if mode == "overflow" {
        let chunk: Vec<u8> = vec![b'x'; 1_048_576];
        let mut remaining: usize = 17;
        while remaining > 0 {
            let _overflow_written = std::io::stdout().write_all(chunk.as_slice());
            remaining -= 1;
        }
        return ExitCode::SUCCESS;
    }
    if mode == "hang" {
        std::thread::sleep(Duration::from_secs(60));
        return ExitCode::SUCCESS;
    }
    return ExitCode::from(4);
}

/// Dispatch on the executable's file name.
///
/// What:
///     reads the program path and arguments,
///     selects systemd-run,
///     podman or the runner stand-in and returns its status.
/// Why:
///     one native stand-in binary serves each recorded fixture name.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const role = path.basename(process.argv[1]); const args = process.argv.slice(2);
/// ```
fn main() -> ExitCode {
    let mut words = std::env::args();
    let program: String = words.next().unwrap_or_default();
    let role: String = Path::new(program.as_str())
        .file_name()
        .map(|name| return name.to_string_lossy().into_owned())
        .unwrap_or_default();
    let arguments: Vec<String> = words.collect();
    if role == "systemd-run" {
        return systemd_run(arguments.as_slice());
    }
    if role == "podman" {
        return podman(arguments.as_slice());
    }
    if role == "gate-scope-stand-in" {
        return runner_stand_in(arguments.as_slice());
    }
    let _role_written = std::io::stderr().write_all(b"unknown stand-in role\n");
    return ExitCode::from(90);
}
