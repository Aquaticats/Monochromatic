//! What:
//!  A native inert stand-in for the removal-lineage capture cases.
//!  It records each invocation and replays one configured answer for the `node`,
//!  `tar` or `mvm` program name it is invoked under.
//! Why:
//!  The reference corpus was captured with inert local Node stand-ins;
//!  these Rust tests use the same configuration schema through one native
//!  program instead of Node or shell fixture programs.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // standin.mjs: record JSON call, look up standin.json answer, exit
//! ```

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
/// Import the parsed JSON value the scripted answers are read into.
///
/// What:
///     `Value` is a parsed JSON value of any shape;
///     its sibling a typed struct would refuse an answers file with another shape.
/// Why:
///     the stand-in reads its scripted answers without one fixed schema.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// JSON.parse(readFileSync(answersPath, 'utf8'));
/// ```
use serde_json::Value;
/// Import the filesystem calls the stand-in makes for its state and answers.
///
/// What:
///     `OpenOptions` opens the call log with create and append flags,
///     `read_to_string` reads a whole text file,
///     `set_permissions` sets permission bits,
///     and `write` writes a whole new file;
///     their sibling `fs::write` would overwrite the call log on every call.
/// Why:
///     the stand-in appends its call log,
///     reads its answers and writes owner-only files.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { appendFileSync, chmodSync, readFileSync, writeFileSync } from 'node:fs';
/// ```
use std::fs::{
    OpenOptions,
    read_to_string,
    set_permissions,
    write,
};
/// Import the `Write` trait that gives a file handle its writing methods.
///
/// What:
///     `Write` is the trait with a byte sink's writing methods;
///     its sibling `BufWriter` would buffer the lines instead of writing each at once.
/// Why:
///     each recorded call is written to the call log as one whole line.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// fs.appendFileSync(callsPath, `${line}\n`);
/// ```
use std::io::Write;
/// Import the `PermissionsExt` trait that sets a file mode from a number.
///
/// What:
///     `PermissionsExt` adds `from_mode` to a file's permissions on Unix;
///     its sibling the plain permissions type would take only the read-only flag.
/// Why:
///     a written state file gets its owner-only mode the captures compare.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// chmodSync(path, 0o600);
/// ```
use std::os::unix::fs::PermissionsExt;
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

/// What:
/// One recorded program call in `standin-calls.jsonl`.
/// Why:
/// Tests compare exact program names and argument arrays in order.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// { program, args };
/// ```
#[derive(Serialize)]
struct CallRecord<'args> {
    /// The program name the invocation used.
    program: &'args str,
    /// The complete argument array after the program name.
    args: &'args [String],
}

/// Read one optional string member from a JSON object.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// typeof value === 'object' && typeof value[key] === 'string' ? value[key] : undefined;
/// ```
fn text_at<'value>(
    value: Option<&'value Value>,
    key: &str,
) -> Option<&'value str> {
    // Borrow the named object member when it is a string.
    // Why: Optional stand-in behaviors appear only when a string is present.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return value?.[key] ?? undefined;
    // ```
    let object: &Value = value?;
    return object.get(key).and_then(Value::as_str);
}

/// Read one named status from a JSON status map.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// config.map?.[name] ?? 0;
/// ```
fn status_by(
    map: Option<&Value>,
    name: &str,
) -> Option<i32> {
    // Read an integer status field by key and narrow it to a process status.
    // Why: Each stand-in program answers with a configured status code.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return map?.[name] ?? 0;
    // ```
    let object: &Value = map?;
    let code: i64 = object.get(name)?.as_i64()?;
    return i32::try_from(code).ok();
}

/// Write one borrowed string to standard output or standard error.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// process.stdout.write(text);
/// ```
fn write_stream(
    stream: &mut dyn Write,
    text: Option<&str>,
) {
    // Write and flush an optional stream text.
    // Why: A configured output must land before the process exits.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (text !== undefined) process.stdout.write(text);
    // ```
    if let Some(value) = text {
        let _written = stream.write_all(value.as_bytes());
        let _flushed = stream.flush();
    }
}

/// Write one file with explicit mode `0644`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// writeFileSync(path, content); chmodSync(path, 0o644);
/// ```
fn write_file_with_mode(
    path: &Path,
    content: &str,
) {
    // Write the text then set its mode independent of the process umask.
    // Why: Captured stand-in outputs must keep deterministic file modes.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // writeFileSync(path, content); chmodSync(path, 0o644);
    // ```
    let _written = write(path, content);
    let _mode = set_permissions(path, std::fs::Permissions::from_mode(0o644));
}

/// Append one call record to the case's calls file.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// appendFileSync(join(caseDir, 'standin-calls.jsonl'), JSON.stringify({ program, args }) + '\n');
/// ```
fn record_call(
    case_dir: &Path,
    program: &str,
    argument_words: &[String],
) {
    // Serialize the call and append one line to the shared calls log.
    // Why: Tests read the ordered invocations after the driver returns.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // appendFileSync(callsPath, JSON.stringify({ program, args }) + '\n');
    // ```
    let record = CallRecord {
        program,
        args: argument_words,
    };
    let line: String = match serde_json::to_string(&record) {
        Ok(serialized) => serialized,
        Err(_unserializable) => return,
    };
    let calls_path: PathBuf = case_dir.join("standin-calls.jsonl");
    let Ok(mut file) = OpenOptions::new()
        .create(true)
        .append(true)
        .open(calls_path.as_path())
    else {
        return;
    };
    let _written = file.write_all(format!("{line}\n").as_bytes());
}

/// The base name of one path text.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// basename(path);
/// ```
fn base_name(text: &str) -> String {
    // Take the final path component, or the whole text when none exists.
    // Why: Stand-in configs index pushed, pulled and log files by base name.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return basename(text);
    // ```
    let path: &Path = Path::new(text);
    return match path.file_name().and_then(|name| return name.to_str()) {
        Some(name) => name.to_owned(),
        None => text.to_owned(),
    };
}

/// Find one word in an argument list.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// words.indexOf(word);
/// ```
fn index_of(
    words: &[String],
    word: &str,
) -> Option<usize> {
    // Return the first matching index.
    // Why: Every stand-in action is selected by a fixed argument word.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const at = words.indexOf(word); return at === -1 ? undefined : at;
    // ```
    return words.iter().position(|item| return item == word);
}

/// The words after the first `--`,
/// or the whole list when absent.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const at = words.indexOf('--'); return at === -1 ? words : words.slice(at + 1);
/// ```
fn after_double_dash(words: &[String]) -> &[String] {
    // Slice after the command separator for guest exec commands.
    // Why: The action words follow the guest name separator.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return words.slice(words.indexOf('--') + 1);
    // ```
    return match index_of(words, "--") {
        Some(at) => words.get(at.saturating_add(1)..).unwrap_or(&[]),
        None => words,
    };
}

/// Replay one configured node invocation.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// if (program === 'node') process.exit(config.nodeStatusByStep?.[argv[1]] ?? 0);
/// ```
fn run_node(
    config: &Value,
    args: &[String],
) -> ! {
    // Answer the recipe step's configured status and optional streams.
    // Why: The recipe driver is represented by its step word only.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const step = argv[1] ?? ''; process.exit(status);
    // ```
    let step: &str = args.get(1).map(String::as_str).unwrap_or("");
    let status: i32 = status_by(config.get("nodeStatusByStep"), step).unwrap_or(0);
    write_stream(
        &mut std::io::stdout(),
        text_at(config.get("nodeStdoutByStep"), step),
    );
    write_stream(
        &mut std::io::stderr(),
        text_at(config.get("nodeStderrByStep"), step),
    );
    exit(status);
}

/// Replay one configured tar invocation.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// if (program === 'tar') { writeFileSync(file, 'tar-placeholder\n'); process.exit(status); }
/// ```
fn run_tar(
    config: &Value,
    args: &[String],
) -> ! {
    // Create the placeholder archive and answer the configured status.
    // Why: The driver's snapshot push only needs the archive presence record.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const at = argv.indexOf('--file'); if (at !== -1) writeFileSync(argv[at + 1], 'tar-placeholder\n');
    // process.exit(config.tarStatus ?? 0);
    // ```
    if let Some(file_at) = index_of(args, "--file")
        && let Some(path) = args.get(file_at.saturating_add(1))
    {
        write_file_with_mode(Path::new(path), "tar-placeholder\n");
    }
    write_stream(&mut std::io::stdout(), text_at(Some(config), "tarStdout"));
    write_stream(&mut std::io::stderr(), text_at(Some(config), "tarStderr"));
    exit(status_by(Some(config), "tarStatus").unwrap_or(0));
}

/// Replay one configured mvm invocation.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// if (program === 'mvm') { ... }
/// ```
fn run_mvm(
    config: &Value,
    args: &[String],
) -> ! {
    // Handle push, pull, tail, test, install and launcher commands in the captured order.
    // Why: Each driver step uses one mvm subcommand with its own configured answer.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // // standin.mjs mvm branch
    // ```
    if let Some(push_at) = index_of(args, "push") {
        let from: &str = args
            .get(push_at.saturating_add(2))
            .map(String::as_str)
            .unwrap_or("");
        let name: String = base_name(from);
        let status: i32 = status_by(config.get("pushStatusByFile"), name.as_str()).unwrap_or(0);
        write_stream(&mut std::io::stdout(), text_at(Some(config), "pushStdout"));
        write_stream(&mut std::io::stderr(), text_at(Some(config), "pushStderr"));
        exit(status);
    }
    if let Some(pull_at) = index_of(args, "pull") {
        let shared_file: &str = args
            .get(pull_at.saturating_add(2))
            .map(String::as_str)
            .unwrap_or("");
        let pulled_path: &str = args
            .get(pull_at.saturating_add(3))
            .map(String::as_str)
            .unwrap_or("");
        let name: String = base_name(shared_file);
        let status: i32 = status_by(config.get("pullStatusByFile"), name.as_str()).unwrap_or(0);
        if status == 0 {
            let content: &str =
                text_at(config.get("pullContentByFile"), name.as_str()).unwrap_or("");
            write_file_with_mode(Path::new(pulled_path), content);
        }
        write_stream(&mut std::io::stdout(), text_at(Some(config), "pullStdout"));
        write_stream(&mut std::io::stderr(), text_at(Some(config), "pullStderr"));
        exit(status);
    }
    if index_of(args, "exec").is_some() {
        let rest: &[String] = after_double_dash(args);
        if index_of(rest, "tail").is_some() {
            let shared_file: &str = rest.last().map(String::as_str).unwrap_or("");
            let name: String = base_name(shared_file);
            let line: &str =
                text_at(config.get("lastLineByFile"), name.as_str()).unwrap_or("DONE=0\n");
            let status: i32 =
                status_by(config.get("lastLineStatusByFile"), name.as_str()).unwrap_or(0);
            let mut stdout = std::io::stdout();
            let _written = stdout.write_all(line.as_bytes());
            let _flushed = stdout.flush();
            exit(status);
        }
        if index_of(rest, "test").is_some() {
            let shared_file: &str = rest.last().map(String::as_str).unwrap_or("");
            let name: String = base_name(shared_file);
            exit(status_by(config.get("fileProbeStatusByFile"), name.as_str()).unwrap_or(0));
        }
        if index_of(rest, "install").is_some() {
            write_stream(
                &mut std::io::stdout(),
                text_at(Some(config), "sharedFolderStdout"),
            );
            write_stream(
                &mut std::io::stderr(),
                text_at(Some(config), "sharedFolderStderr"),
            );
            exit(status_by(Some(config), "sharedFolderStatus").unwrap_or(0));
        }
        if let Some(sh_at) = index_of(rest, "sh") {
            let script_path: &str = rest
                .get(sh_at.saturating_add(1))
                .map(String::as_str)
                .unwrap_or("");
            let base: String = base_name(script_path);
            let log: String = base
                .strip_suffix(".launch.sh")
                .unwrap_or(base.as_str())
                .to_owned();
            exit(status_by(config.get("launcherStatusByLog"), log.as_str()).unwrap_or(0));
        }
    }
    exit(0);
}

/// Record the invocation and replay the configured program answer.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// recordCall(...); dispatch(program, config, args);
/// ```
fn main() {
    // Read the stand-in case folder and configured answer document.
    // Why: The same case directory holds config and ordered call records.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const caseDir = process.env.CHECK_GUEST_REMOVAL_LINEAGE_STANDIN_DIR!;
    // ```
    let case_dir: PathBuf = match std::env::var("CHECK_GUEST_REMOVAL_LINEAGE_STANDIN_DIR") {
        Ok(text) => PathBuf::from(text),
        Err(_missing) => {
            eprintln!("standin: CHECK_GUEST_REMOVAL_LINEAGE_STANDIN_DIR is missing");
            exit(2);
        }
    };
    let all_arguments: Vec<String> = std::env::args().collect();
    let program: String = all_arguments
        .first()
        .map(|word| return base_name(word))
        .unwrap_or_else(|| return String::from("standin"));
    let argument_words: Vec<String> = all_arguments.into_iter().skip(1).collect();
    // Read the JSON configuration, defaulting to an empty object when absent or malformed.
    // Why: A case with no configured behavior still answers zero.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // let config = {}; try { config = JSON.parse(readFileSync(join(caseDir, 'standin.json'), 'utf8')); } catch {}
    // ```
    let config_path: PathBuf = case_dir.join("standin.json");
    let config: Value = match read_to_string(config_path.as_path()) {
        Ok(text) => serde_json::from_str(text.as_str()).unwrap_or(Value::Null),
        Err(_missing) => Value::Null,
    };
    // Record this invocation before answering.
    // Why: The call order is part of the captured driver behavior.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // appendFileSync(join(caseDir, 'standin-calls.jsonl'), JSON.stringify({ program, args }) + '\n');
    // ```
    record_call(
        case_dir.as_path(),
        program.as_str(),
        argument_words.as_slice(),
    );
    // Dispatch on the symlinked program name.
    // Why: One helper binary serves node, tar and mvm through separate symlinks.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (program === 'node') ... else if (program === 'tar') ... else if (program === 'mvm') ... else process.exit(2);
    // ```
    match program.as_str() {
        "node" => run_node(&config, argument_words.as_slice()),
        "tar" => run_tar(&config, argument_words.as_slice()),
        "mvm" => run_mvm(&config, argument_words.as_slice()),
        other => {
            eprintln!("standin: unknown program {other}");
            exit(2);
        }
    }
}
