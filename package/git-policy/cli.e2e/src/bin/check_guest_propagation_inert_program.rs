//! What:
//!  A native inert stand-in for the `mvm`,
//!  `node`,
//!  `tar` and `python3` programs the propagation guest driver starts in tests.
//! Why:
//!  The tests exercise command construction,
//!  logs,
//!  environment and refusal paths without a guest,
//!  VM,
//!  container service,
//!  ZFS tool or network.

/// Import the serde derive that writes each recorded call as JSON.
///
/// What:
///     `Serialize` derives the JSON writer for a record type;
///     its sibling `Deserialize` reads JSON,
///     which the stand-in does not need for its call records.
/// Why:
///     each recorded call is written to the call log as one JSON line.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// JSON.stringify(call);
/// ```
use serde::Serialize;
/// Import the sorted map that keeps the recorded environment in order.
///
/// What:
///     `BTreeMap` is a sorted map of owned keys to values;
///     its sibling `HashMap` keeps no order and would make the written line unstable.
/// Why:
///     the recorded environment of each call is written in sorted order.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const environment = new Map(Object.entries(process.env));
/// ```
use std::collections::BTreeMap;
/// Import the filesystem calls the stand-in makes for its state and answers.
///
/// What:
///     `std::fs` is Rust's filesystem module and `OpenOptions` opens a file with create and append flags;
///     their sibling `fs::write` would overwrite the call log on every call.
/// Why:
///     the stand-in appends its call log,
///     reads its answers and writes its state files.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { appendFileSync, readFileSync } from 'node:fs';
/// ```
use std::fs::{
    self,
    OpenOptions,
};
/// Import the standard streams and the `Write` trait that gives them their writing methods.
///
/// What:
///     `std::io` holds the standard output and error handles,
///     and `Write` is the trait with a byte sink's writing methods;
///     their sibling `print!` would panic on a closed standard output.
/// Why:
///     the stand-in writes the scripted standard output and error text of an answer.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// process.stdout.write(text);
/// ```
use std::io::{
    self,
    Write,
};
/// Import the two Unix file traits that set modes from numbers.
///
/// What:
///     `OpenOptionsExt` sets a file's mode as it is opened,
///     and `PermissionsExt` sets it after the file exists;
///     their sibling the plain permissions type would take only the read-only flag.
/// Why:
///     the stand-in writes its state files owner-only the way the captures show.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// writeFileSync(path, text, { mode: 0o600 });
/// ```
use std::os::unix::fs::{
    OpenOptionsExt,
    PermissionsExt,
};
/// Import the borrowed and owned path types.
///
/// What:
///     `Path` is a borrowed filesystem path and `PathBuf` its owned sibling;
///     `PathBuf` holds the joined state and log paths the stand-in returns.
/// Why:
///     the stand-in joins its folder with its file names and reads them back.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { join } from 'node:path';
/// ```
use std::path::{
    Path,
    PathBuf,
};
/// Import the function that ends the process with a status code.
///
/// What:
///     `exit` ends the whole process at once with the code it is given;
///     its sibling returning an `ExitCode` would only end the main function.
/// Why:
///     the stand-in answers a finished call as a program that exits with its status.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// process.exit(code);
/// ```
use std::process::exit;

/// The environment variables one stand-in records in its trace.
const RECORDED_ENVIRONMENT: [&str; 12] = [
    "HOME",
    "TMPDIR",
    "TMP",
    "XDG_CACHE_HOME",
    "XDG_CONFIG_HOME",
    "XDG_DATA_HOME",
    "XDG_RUNTIME_DIR",
    "XDG_STATE_HOME",
    "CHECK_HOME",
    "DBUS_SESSION_BUS_ADDRESS",
    "PATH",
    "MVM_BACKEND",
];

/// The trace file variable the tests hand the child environment.
const TRACE_VARIABLE: &str = "CHECK_GUEST_PROPAGATION_TRACE";

/// The controls folder variable the tests hand the child environment.
const CONTROLS_VARIABLE: &str = "CHECK_GUEST_PROPAGATION_CONTROLS";

/// One JSON trace record.
#[derive(Serialize)]
struct TraceRecord<'text> {
    /// The invoked program name.
    program: &'text str,
    /// Its whole argument array.
    arguments: &'text [String],
    /// The selected child environment keys.
    environment: BTreeMap<String, String>,
}

/// The file name of one path or word.
fn basename(value: &str) -> String {
    // Take the last path component when one exists.
    // Why: Control files and dispatch use the base name.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // path.basename(value);
    // ```
    return Path::new(value)
        .file_name()
        .map(|name| return name.to_string_lossy().into_owned())
        .unwrap_or_else(|| return value.to_owned());
}

/// Append one JSON trace line when the trace variable names a file.
fn trace(
    program: &str,
    arguments: &[String],
) {
    // Read the optional trace file path.
    // Why: A stand-in without a trace variable still runs its answer.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const tracePath = process.env[TRACE_VARIABLE];
    // ```
    let Some(path) = std::env::var_os(TRACE_VARIABLE) else {
        return;
    };
    // Collect the selected environment variables that are present.
    // Why: The captured commands compare the child environment.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const environment = Object.fromEntries(...);
    // ```
    let mut environment: BTreeMap<String, String> = BTreeMap::new();
    for name in RECORDED_ENVIRONMENT {
        if let Ok(value) = std::env::var(name) {
            environment.insert(name.to_owned(), value);
        }
    }
    // Check whether the trace file path is valid text.
    // Why: The trace variable is a filesystem path written as text.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const path = process.env[TRACE_VARIABLE];
    // ```
    let Some(path_text) = path.to_str() else {
        return;
    };
    // Open the trace file for appending.
    // Why: Every invocation appends one JSON line in call order.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // fs.appendFileSync(path, line);
    // ```
    let Ok(mut file) = OpenOptions::new().create(true).append(true).open(path_text) else {
        return;
    };
    // Serialize the record.
    // Why: A serialization failure leaves no usable line to append.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const line = JSON.stringify({ program, arguments, environment });
    // ```
    let record: TraceRecord<'_> = TraceRecord {
        program,
        arguments,
        environment,
    };
    let Ok(line) = serde_json::to_string(&record) else {
        return;
    };
    // Append the JSON line and newline.
    // Why: The test reads one record per line.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // fs.writeSync(fd, line + '\n');
    // ```
    let _ = writeln!(file, "{line}");
}

/// The controls folder the stand-in reads from.
fn controls_folder() -> PathBuf {
    // Read the controls folder variable or use the current folder.
    // Why: The test hands it an absolute disposable folder.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const folder = process.env[CONTROLS_VARIABLE] ?? '.';
    // ```
    return match std::env::var_os(CONTROLS_VARIABLE) {
        Some(value) => PathBuf::from(value),
        None => PathBuf::from("."),
    };
}

/// Read one control file when present.
fn control_text(name: &str) -> Option<String> {
    // Read the control file as UTF-8 text.
    // Why: The file names one answer for this case.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // try { return readFileSync(join(controls, name), 'utf8'); } catch { return undefined; }
    // ```
    return fs::read_to_string(controls_folder().join(name)).ok();
}

/// Read one numerical control status with a fallback.
fn control_status(
    name: &str,
    fallback: i32,
) -> i32 {
    // Parse the trimmed status text.
    // Why: A missing or invalid status keeps the caller's default.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const text = controlText(name); return text === undefined ? fallback : Number.parseInt(text.trim(), 10);
    // ```
    let Some(text) = control_text(name) else {
        return fallback;
    };
    return match text.trim().parse::<i32>() {
        Ok(value) => value,
        Err(_) => fallback,
    };
}

/// Write text directly to standard output.
fn write_stdout(text: &str) {
    // Write the text as raw bytes so process exit cannot lose a buffer.
    // Why: The child writes directly into the parent's captured streams.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // process.stdout.write(text);
    // ```
    let mut stream = io::stdout();
    let _ = stream.write_all(text.as_bytes());
    let _ = stream.flush();
}

/// Write text directly to standard error.
fn write_stderr(text: &str) {
    // Write the text as raw bytes so process exit cannot lose a buffer.
    // Why: A failed step log captures standard error beside standard output.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // process.stderr.write(text);
    // ```
    let mut stream = io::stderr();
    let _ = stream.write_all(text.as_bytes());
    let _ = stream.flush();
}

/// Print one control prefix's standard output and standard error texts.
fn control_print(prefix: &str) {
    // Read and write the optional stdout text.
    // Why: A recipe step inherits both streams.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const out = controlText(prefix + '.stdout'); if (out !== undefined) process.stdout.write(out);
    // ```
    if let Some(out) = control_text(&format!("{prefix}.stdout")) {
        write_stdout(out.as_str());
    }
    // Read and write the optional stderr text.
    // Why: A failed step's stderr is part of its log.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const err = controlText(prefix + '.stderr'); if (err !== undefined) process.stderr.write(err);
    // ```
    if let Some(err) = control_text(&format!("{prefix}.stderr")) {
        write_stderr(err.as_str());
    }
}

/// The last line of one text as `tail --lines=1` prints it.
fn last_line(text: &str) -> String {
    // Drop one trailing newline and take the final split piece.
    // Why: The detached completion reads the status line this way.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const trimmed = text.endsWith('\n') ? text.slice(0, -1) : text; return trimmed.split('\n').at(-1) ?? '';
    // ```
    let trimmed: &str = text.strip_suffix('\n').unwrap_or(text);
    return trimmed.rsplit('\n').next().unwrap_or("").to_owned();
}

/// Handle one recipe `node` invocation.
fn handle_node(arguments: &[String]) {
    // Read the recipe's step word as its second argument.
    // Why: The stand-in answers per recipe step.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const step = args[1] ?? '';
    // ```
    let step: String = arguments.get(1).cloned().unwrap_or_default();
    // Print and answer the step's control files.
    // Why: Recipe output passes through and a nonzero status refuses.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // controlPrint(step + '.node'); process.exit(controlStatus(step + '.node-status', 0));
    // ```
    control_print(&format!("{step}.node"));
    exit(control_status(&format!("{step}.node-status"), 0));
}

/// Handle one `mvm pull` invocation.
fn handle_pull(arguments: &[String]) {
    // Find the pull's source and destination words.
    // Why: The stand-in copies the named log into the destination.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const at = args.indexOf('pull'); const source = args[at + 2] ?? ''; const dest = args[at + 3] ?? '';
    // ```
    let at: usize = match arguments.iter().position(|word| return word == "pull") {
        Some(found) => found,
        None => exit(0),
    };
    let source: String = arguments.get(at + 2).cloned().unwrap_or_default();
    let destination: String = arguments.get(at + 3).cloned().unwrap_or_default();
    // Read the copied log's base name and pull status control.
    // Why: Controls are keyed by the shared-folder file name.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const base = path.basename(source);
    // ```
    let base: String = basename(source.as_str());
    let status: i32 = control_status(&format!("{base}.pull-status"), 0);
    if status != 0 {
        exit(status);
    }
    // Read the source control text; absence refuses the pull.
    // Why: A missing control is a failed copy.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const text = controlText(base); if (text === undefined) process.exit(1);
    // ```
    let Some(text) = control_text(base.as_str()) else {
        exit(1);
    };
    // Write the destination with owner-only mode.
    // Why: The fixture records pulled log modes independently of the umask.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // writeFileSync(dest, text, { mode: 0o600 }); chmodSync(dest, 0o600);
    // ```
    let mut file = match OpenOptions::new()
        .write(true)
        .create(true)
        .truncate(true)
        .mode(0o600)
        .open(destination.as_str())
    {
        Ok(opened) => opened,
        Err(_) => exit(1),
    };
    if file.write_all(text.as_bytes()).is_err() {
        exit(1);
    }
    let _ = fs::set_permissions(destination.as_str(), fs::Permissions::from_mode(0o600));
    exit(0);
}

/// Handle one `mvm exec` invocation.
fn handle_exec(arguments: &[String]) {
    // Find the words after the separator.
    // Why: The guest command starts after `--`.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const at = args.indexOf('--'); const after = at === -1 ? [] : args.slice(at + 1);
    // ```
    let at: Option<usize> = arguments.iter().position(|word| return word == "--");
    let after: &[String] = match at {
        Some(position) => match arguments.get(position + 1..) {
            Some(words) => words,
            None => &[],
        },
        None => &[],
    };
    if after.is_empty() {
        exit(0);
    }
    // Take the last word, which names the log, record or launch file.
    // Why: Controls are keyed by that file's name.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const last = after.at(-1) ?? '';
    // ```
    let last: String = after.last().cloned().unwrap_or_default();
    // Answer a detached launcher status.
    // Why: The launcher's status is the start's only immediate news.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (last.endsWith('.launch.sh')) process.exit(controlStatus(log + '.launcher-status', 0));
    // ```
    if last.ends_with(".launch.sh") {
        let base: String = basename(last.as_str());
        let log: String = base
            .strip_suffix(".launch.sh")
            .map(str::to_owned)
            .unwrap_or(base);
        exit(control_status(&format!("{log}.launcher-status"), 0));
    }
    // Answer a last-line query from the named control text.
    // Why: The completion wait reads DONE= from this line.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (after.includes('tail')) { ... }
    // ```
    if after.iter().any(|word| return word == "tail") {
        let base: String = basename(last.as_str());
        let tail_text: Option<String> = control_text(&format!("{base}.tail"));
        let tail_source: Option<String> = match tail_text {
            Some(found) => Some(found),
            None => control_text(base.as_str()),
        };
        let Some(text) = tail_source else {
            exit(control_status(&format!("{base}.tail-status"), 1));
        };
        let status: i32 = control_status(&format!("{base}.tail-status"), 0);
        if status == 0 {
            write_stdout(format!("{}\n", last_line(text.as_str())).as_str());
        }
        exit(status);
    }
    // Answer a guest file-existence probe.
    // Why: A failed pull asks whether the guest holds the log.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (after.includes('test') && after.includes('-e')) process.exit(controlStatus(base + '.test', 1));
    // ```
    if after.iter().any(|word| return word == "test")
        && after.iter().any(|word| return word == "-e")
    {
        let base: String = basename(last.as_str());
        exit(control_status(&format!("{base}.test"), 1));
    }
    // Answer a shared-folder preparation command.
    // Why: The folder-making command prints a refusal answer.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (after.includes('install') && after.includes('--directory')) { controlPrint('shared-folder'); process.exit(controlStatus('shared-folder.status', 0)); }
    // ```
    if after.iter().any(|word| return word == "install")
        && after.iter().any(|word| return word == "--directory")
    {
        control_print("shared-folder");
        exit(control_status("shared-folder.status", 0));
    }
    // Answer a quiet log removal.
    // Why: The propagation driver ignores this status, but records the call.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (after.includes('rm') && after.includes('--force')) { controlPrint('rm'); process.exit(controlStatus('rm.status', 0)); }
    // ```
    if after.iter().any(|word| return word == "rm")
        && after.iter().any(|word| return word == "--force")
    {
        control_print("rm");
        exit(control_status("rm.status", 0));
    }
    // Answer any other guest command with the generic control.
    // Why: A new command needs a deterministic default answer.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // controlPrint('guest'); process.exit(controlStatus('guest.status', 0));
    // ```
    control_print("guest");
    exit(control_status("guest.status", 0));
}

/// Configure the stand-in environment controls from an env.
fn handle_mvm(arguments: &[String]) {
    // Find the first mvm verb word.
    // Why: The stand-in answers one subcommand.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const verb = args.find((word) => ['push', 'pull', 'exec', 'list'].includes(word));
    // ```
    let at: Option<usize> = arguments.iter().position(|word| {
        return word == "push" || word == "pull" || word == "exec" || word == "list";
    });
    let verb: &str = match at {
        Some(position) => match arguments.get(position) {
            Some(word) => word.as_str(),
            None => "",
        },
        None => "",
    };
    // Dispatch the verb to its answer.
    // Why: Push answers status only; pull and exec read files.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (verb === 'push') { controlPrint('push'); process.exit(controlStatus('push.status', 0)); }
    // ```
    if verb == "push" {
        control_print("push");
        exit(control_status("push.status", 0));
    }
    if verb == "pull" {
        handle_pull(arguments);
    }
    if verb == "exec" {
        handle_exec(arguments);
    }
    exit(0);
}

/// Run the invoked inert program.
fn main() {
    // Take the program name from the first argument word.
    // Why: Every stand-in path is a symlink to this binary,
    // and the program word selects the answer.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const args = process.argv.slice(2);
    // ```
    let args: Vec<String> = std::env::args().collect();
    let program_word: String = args.first().cloned().unwrap_or_default();
    // Take every argument after the program word.
    // Why: The handlers read the program's own arguments.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const rest = args.slice(1);
    // ```
    let rest: &[String] = if args.is_empty() {
        &args[..]
    } else {
        &args[1..]
    };
    let program: String = basename(program_word.as_str());
    trace(program.as_str(), rest);
    if program == "node" {
        handle_node(rest);
    }
    if program == "tar" {
        control_print("tar");
        exit(control_status("tar.status", 0));
    }
    if program == "mvm" {
        handle_mvm(rest);
    }
    exit(0);
}
