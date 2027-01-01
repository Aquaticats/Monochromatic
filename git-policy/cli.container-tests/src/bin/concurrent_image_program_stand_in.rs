//! What:
//!  An inert recorded stand-in for the `node`,
//!  `podman` and `cargo` programs the concurrent image runner starts.
//! Why:
//!  Tests exercise the real host runner and shell-free argument arrays without a Podman daemon,
//!  a container,
//!  an image build,
//!  real Cargo vendoring or a Node process;
//!  the stand-in answers from scripted responses and records every invocation.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // A throwaway Node script named node, podman or cargo.
//! ```

/// Gives this test binary an empty home before main.
#[cfg(test)]
use monochromatic_empty_home as _;

/// Import JSON values for reading responses and writing invocation lines.
///
/// What:
///     `Value` and `serde_json::Map` represent the scripted answer document and one record;
///     their sibling string concatenation could corrupt escaping.
/// Why:
///     responses are JSON and invocation lines are parsed as JSON.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// JSON.parse(readFileSync(...)); JSON.stringify(record);
/// ```
use serde_json::{
    Map,
    Value,
};
/// Import filesystem types for responses,
/// recordings and build-context inspection.
///
/// What:
///     `fs` functions read scripted answers,
///     append JSON lines and list context files;
///     its sibling an in-memory store would vanish between child processes.
/// Why:
///     each child run happens in a separate process.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { appendFileSync, lstatSync, mkdirSync, readdirSync, readFileSync, writeFileSync } from 'node:fs';
/// ```
use std::fs;
/// Import standard stream writes for scripted output.
///
/// What:
///     `Write::write_all` sends the scripted bytes to stdout or stderr;
///     its sibling `println!` appends an extra newline.
/// Why:
///     captured output must match the scripted bytes exactly.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// process.stdout.write(text); process.stderr.write(text);
/// ```
use std::io::Write;
/// Import path types for executable names and context files.
///
/// What:
///     `Path` and `PathBuf` address relative entries and context files;
///     their sibling strings would confuse separators across joins.
/// Why:
///     the stand-in records paths relative to the build context.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { basename, join, relative } from 'node:path';
/// ```
use std::path::{
    Path,
    PathBuf,
};
/// Import the process exit status type.
///
/// What:
///     `ExitCode` is the typed child status;
///     its sibling `std::process::exit` skips destructors.
/// Why:
///     every scripted answer ends with an explicit status.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// process.exit(status);
/// ```
use std::process::ExitCode;

/// Environment variable naming this stand-in's fixture folder.
///
/// What:
///  holds `responses.json` and receives `invocations.jsonl`.
/// Why:
///  tests isolate each case in its own folder without changing other children.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// process.env.FIXTURE_STANDIN_DIR
/// ```
const STANDIN_DIRECTORY_VARIABLE: &str = "CONCURRENT_IMAGE_STANDIN_DIR";

/// Read the invocation log lines as parsed JSON objects.
///
/// What:
///  parses every non-empty line of `invocations.jsonl`;
///  its sibling counting lines by length would misread malformed records.
/// Why:
///  the stand-in selects the next scripted response by prior calls of one role.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const prior = existsSync(path) ? readFileSync(path, 'utf8').split('\n').filter(Boolean).map((line) => JSON.parse(line)) : [];
/// ```
fn prior_invocations(log_path: &Path) -> Vec<Value> {
    let text: String = fs::read_to_string(log_path).unwrap_or_default();
    let mut entries: Vec<Value> = Vec::<Value>::new();
    for line in text.split('\n') {
        if line.is_empty() {
            continue;
        }
        if let Ok(parsed) = serde_json::from_str::<Value>(line) {
            entries.push(parsed);
        }
    }
    return entries;
}

/// Count how many prior invocations were one program role.
///
/// What:
///  counts recorded entries whose `program` field equals `role`;
///  its sibling total line count would mix `node`,
///  `podman` and `cargo` responses.
/// Why:
///  each role answers from its own response queue.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// prior.filter((entry) => entry.program === role).length;
/// ```
fn role_call_count(
    prior: &[Value],
    role: &str,
) -> usize {
    let mut count: usize = 0;
    for entry in prior {
        if entry.get("program").and_then(Value::as_str) == Some(role) {
            count += 1;
        }
    }
    return count;
}

/// Build the JSON string values of the list of arguments.
///
/// What:
///  records the complete argument array in order;
///  its sibling a joined string would lose argument boundaries.
/// Why:
///  comparisons check every argument word separately.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// args.map((arg) => arg);
/// ```
fn arguments_value(arguments: &[String]) -> Value {
    let values: Vec<Value> = arguments
        .iter()
        .map(|argument| return Value::String(argument.clone()))
        .collect();
    return Value::Array(values);
}

/// Read one optional environment variable as JSON string or null.
///
/// What:
///  returns `String` when the variable exists and `Null` otherwise;
///  its sibling `unwrap_or_default` would hide an absent variable.
/// Why:
///  invocation records distinguish `TMPDIR=/dev/shm` from an unset variable.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// process.env.TMPDIR ?? null
/// ```
fn environment_value_or_null(name: &str) -> Value {
    return match std::env::var(name) {
        Ok(value) => Value::String(value),
        Err(_) => Value::Null,
    };
}

/// List every file below a build context with forward-slash relative paths.
///
/// What:
///  walks directories in sorted entry-name order and returns sorted relative paths;
///  its sibling a single directory listing would miss nested crate files.
/// Why:
///  the captured build context record proves the snapshot landed whole.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function treeFiles(directory: string): string[] { ... walk ... return found.sort(); }
/// ```
fn context_tree_files(directory: &Path) -> Vec<String> {
    let mut found: Vec<String> = Vec::<String>::new();
    let mut pending: Vec<PathBuf> = vec![directory.to_path_buf()];
    while let Some(current) = pending.pop() {
        let entries = match fs::read_dir(current.as_path()) {
            Ok(listing) => listing,
            Err(_) => continue,
        };
        for entry_result in entries {
            let entry = match entry_result {
                Ok(item) => item,
                Err(_) => continue,
            };
            let path: PathBuf = entry.path();
            let metadata = match fs::symlink_metadata(path.as_path()) {
                Ok(meta) => meta,
                Err(_) => continue,
            };
            if metadata.file_type().is_dir() {
                pending.push(path);
            } else if let Ok(relative) = path.strip_prefix(directory) {
                found.push(relative.to_string_lossy().replace('\\', "/"));
            }
        }
    }
    found.sort();
    return found;
}

/// Record the build context tree and the two generated files for `podman build`.
///
/// What:
///  fills `contextEntries` and `contextFiles` when the last argument is an existing directory;
///  its sibling recording every command would add these fields to `run` and `inspect`.
/// Why:
///  the corpus checks the snapshot and generated Containerfile contents.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// if (role === 'podman' && args[0] === 'build') { record.contextEntries = treeFiles(context); record.contextFiles = {...}; }
/// ```
fn record_build_context(
    record: &mut Map<String, Value>,
    arguments: &[String],
) {
    let context_option: Option<&String> = arguments.last();
    let context_text: &String = match context_option {
        Some(value) => value,
        None => return,
    };
    let context: &Path = Path::new(context_text.as_str());
    if !context.is_dir() {
        return;
    }
    let entries: Vec<String> = context_tree_files(context);
    let entry_values: Vec<Value> = entries
        .iter()
        .map(|entry| return Value::String(entry.clone()))
        .collect();
    record.insert(String::from("contextEntries"), Value::Array(entry_values));
    let mut files = Map::new();
    for name in ["Containerfile", "cargo-config/config.toml"] {
        let path: PathBuf = context.join(name);
        if let Ok(text) = fs::read_to_string(path.as_path()) {
            files.insert(String::from(name), Value::String(text));
        }
    }
    record.insert(String::from("contextFiles"), Value::Object(files));
}

/// Build the one invocation record written to `invocations.jsonl`.
///
/// What:
///  stores program,
///  arguments,
///  working directory,
///  `TMPDIR`,
///  disk-weight switch and optional build context details;
///  its sibling the scripted output would record answers as if they were inputs.
/// Why:
///  the replay compares this record with the captured invocations.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const record = { program: role, args, cwd: process.cwd(), TMPDIR: ..., CONTAINER_LIMIT_DISK_WEIGHT: ... };
/// ```
fn invocation_record(
    role: &str,
    arguments: &[String],
) -> Value {
    let mut record = Map::new();
    record.insert(String::from("program"), Value::String(String::from(role)));
    record.insert(String::from("args"), arguments_value(arguments));
    let cwd: String = std::env::current_dir()
        .map(|path| return path.to_string_lossy().into_owned())
        .unwrap_or_default();
    record.insert(String::from("cwd"), Value::String(cwd));
    record.insert(String::from("TMPDIR"), environment_value_or_null("TMPDIR"));
    record.insert(
        String::from("CONTAINER_LIMIT_DISK_WEIGHT"),
        environment_value_or_null("CONTAINER_LIMIT_DISK_WEIGHT"),
    );
    if role == "podman" && arguments.first().map(String::as_str) == Some("build") {
        record_build_context(&mut record, arguments);
    }
    return Value::Object(record);
}

/// Pick the scripted response for one role call.
///
/// What:
///  indexes the role's response array by prior call count and answers default empty success outside it;
///  its sibling panicking on absence would fail a case that expects no call.
/// Why:
///  cases script only the calls they expect and defaults stay inert.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const response = (responses[role] ?? [])[roleCalls] ?? { status: 0, stdout: '', stderr: '' };
/// ```
fn response_for(
    responses: &Value,
    role: &str,
    call_number: usize,
) -> Value {
    let queue: &Vec<Value> = match responses.get(role).and_then(Value::as_array) {
        Some(list) => list,
        None => return empty_response(),
    };
    return match queue.get(call_number) {
        Some(entry) => entry.clone(),
        None => empty_response(),
    };
}

/// Build the default successful response record.
///
/// What:
///  returns a status-zero object with empty output;
///  its sibling `Value::Null` would need handling at every field read.
/// Why:
///  calls past the scripted queue still answer inertly.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// ({ status: 0, stdout: '', stderr: '' })
/// ```
fn empty_response() -> Value {
    let mut response = Map::new();
    response.insert(String::from("status"), Value::from(0));
    response.insert(String::from("stdout"), Value::String(String::new()));
    response.insert(String::from("stderr"), Value::String(String::new()));
    return Value::Object(response);
}

/// Render the `cargo vendor` offline mapping for the scripted stand-in.
///
/// What:
///  replaces stdout with a source mapping naming the vendor folder argument;
///  its sibling leaving stdout empty would trigger the missing-mapping refusal.
/// Why:
///  the scripted mapping exercises the real vendor module's rewrite.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// '[source.crates-io]\nreplace-with = "vendored-sources"\n\n[source.vendored-sources]\ndirectory = ' + JSON.stringify(vendor) + '\n'
/// ```
fn cargo_vendor_mapping(arguments: &[String]) -> String {
    let vendor: String = match arguments.last() {
        Some(value) => value.clone(),
        None => String::new(),
    };
    let quoted: String =
        serde_json::to_string(vendor.as_str()).unwrap_or_else(|_error| return String::from("\"\""));
    return format!(
        "[source.crates-io]\nreplace-with = \"vendored-sources\"\n\n[source.vendored-sources]\ndirectory = {quoted}\n"
    );
}

/// Append one invocation line to the fixture log.
///
/// What:
///  serializes the record as compact JSON and appends it with a newline;
///  its sibling overwriting the file would lose earlier calls.
/// Why:
///  the replay reads every call in order.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// appendFileSync(join(standinDir, 'invocations.jsonl'), JSON.stringify(record) + '\n');
/// ```
fn append_invocation(
    standin_directory: &Path,
    record: &Value,
) {
    let log_path: PathBuf = standin_directory.join("invocations.jsonl");
    let line: String = match serde_json::to_string(record) {
        Ok(serialized) => serialized,
        Err(_error) => return,
    };
    if let Ok(mut file) = fs::OpenOptions::new()
        .create(true)
        .append(true)
        .open(log_path.as_path())
    {
        let _written = file.write_all(format!("{line}\n").as_bytes());
    }
}

/// Run the stand-in for one invocation and return its exit status.
///
/// What:
///  reads the scripted response,
///  records the invocation,
///  writes the scripted streams and returns the scripted status.
/// Why:
///  tests run the real runner while every external program stays inert.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const args = process.argv.slice(2); ... process.exit(response.status ?? 0);
/// ```
fn run_standin() -> ExitCode {
    let mut arguments_iterator = std::env::args();
    let invoked_as: String = arguments_iterator.next().unwrap_or_default();
    let arguments: Vec<String> = arguments_iterator.collect();
    let role: String = Path::new(invoked_as.as_str())
        .file_name()
        .and_then(|name| return name.to_str())
        .unwrap_or("")
        .to_owned();
    let standin_directory_text: String =
        std::env::var(STANDIN_DIRECTORY_VARIABLE).unwrap_or_default();
    let standin_directory: PathBuf = PathBuf::from(standin_directory_text);
    let responses_path: PathBuf = standin_directory.join("responses.json");
    let responses_text: String = match fs::read_to_string(responses_path.as_path()) {
        Ok(text) => text,
        Err(_) => String::from("{}"),
    };
    let responses: Value = serde_json::from_str(responses_text.as_str()).unwrap_or(Value::Null);
    let log_path: PathBuf = standin_directory.join("invocations.jsonl");
    let prior: Vec<Value> = prior_invocations(log_path.as_path());
    let call_number: usize = role_call_count(prior.as_slice(), role.as_str());
    let response: Value = response_for(&responses, role.as_str(), call_number);
    let record: Value = invocation_record(role.as_str(), arguments.as_slice());
    if !standin_directory.as_os_str().is_empty() {
        append_invocation(standin_directory.as_path(), &record);
    }
    let mapping: bool = response
        .get("cargoVendorMapping")
        .and_then(Value::as_bool)
        .unwrap_or(false);
    let stdout_text: String = if mapping {
        cargo_vendor_mapping(arguments.as_slice())
    } else {
        response
            .get("stdout")
            .and_then(Value::as_str)
            .unwrap_or("")
            .to_owned()
    };
    let stderr_text: String = response
        .get("stderr")
        .and_then(Value::as_str)
        .unwrap_or("")
        .to_owned();
    let status_number: i64 = response.get("status").and_then(Value::as_i64).unwrap_or(0);
    let _out = std::io::stdout().write_all(stdout_text.as_bytes());
    let _err = std::io::stderr().write_all(stderr_text.as_bytes());
    if status_number == 0 {
        return ExitCode::SUCCESS;
    }
    return ExitCode::from(u8::try_from(status_number).unwrap_or(1));
}

/// Entry point of the stand-in program.
fn main() -> ExitCode {
    return run_standin();
}
