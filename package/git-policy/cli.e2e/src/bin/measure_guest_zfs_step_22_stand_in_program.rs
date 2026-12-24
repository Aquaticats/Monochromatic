//! What:
//!  A native inert stand-in program for the step 22 CLI caller tests.
//!  It records its program name and arguments in one JSON line and ends with a scripted status.
//! Why:
//!  The CLI caller tests exercise the real binary's argument parsing,
//!  child start,
//!  log folder creation and error output without a guest or shell script.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! fs.appendFileSync(callsPath, JSON.stringify({ program, args }) + '\n');
//! process.exit(status);
//! ```

/// What:
///  `OpenOptions` and `Write` append one call record to the fixture log.
/// Why:
///  A test reads the exact program and arguments in call order.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { appendFileSync } from 'node:fs';
/// ```
use std::fs::OpenOptions;
/// Import the `Write` trait that gives a file handle its writing methods.
///
/// What:
///     `Write` is the trait with a byte sink's writing methods;
///     its sibling `BufWriter` would buffer the line instead of writing it at once.
/// Why:
///     each recorded call is written to the call log as one whole JSON line.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// fs.appendFileSync(callsPath, `${line}\n`);
/// ```
use std::io::Write;

/// What:
///  `Path` extracts the program's base name from the started word.
/// Why:
///  A symlink named `node` must record `node` rather than the stand-in path.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { basename } from 'node:path';
/// ```
use std::path::Path;

/// What:
///  `ExitCode` is the status this program reports to its caller.
/// Why:
///  A scripted failure status reaches the driver's error text.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// process.exit(status);
/// ```
use std::process::ExitCode;

/// What:
///  The environment variable naming the JSONL call record file.
///  `&'static str` is baked into the binary (sibling `String` would allocate).
/// Why:
///  The test puts the file inside its disposable case folder.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const CALLS_VARIABLE = 'MEASURE_GUEST_ZFS_STEP_22_STAND_IN_CALLS';
/// ```
const CALLS_VARIABLE: &str = "MEASURE_GUEST_ZFS_STEP_22_STAND_IN_CALLS";

/// What:
///  The environment variable giving the status this program exits with.
///  `&'static str` is baked into the binary (sibling `String` would allocate).
/// Why:
///  A case that feeds a recipe refusal scripts that status without another program.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const STATUS_VARIABLE = 'MEASURE_GUEST_ZFS_STEP_22_STAND_IN_STATUS';
/// ```
const STATUS_VARIABLE: &str = "MEASURE_GUEST_ZFS_STEP_22_STAND_IN_STATUS";

/// What:
///  Append one call record to the configured JSONL file.
///  The program name and arguments are borrowed and the record owns its copy.
/// Why:
///  The CLI caller test compares the exact intended arguments the binary sent.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// appendFileSync(callsPath, JSON.stringify({ program, args }) + '\n');
/// ```
fn record_call(
    program: &str,
    argument_words: &[String],
) {
    // Read the record file path from the environment.
    // Why: A stand-in with no configured file records nothing.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const callsPath = process.env[CALLS_VARIABLE] ?? '';
    // ```
    let calls_path: String = match std::env::var(CALLS_VARIABLE) {
        // Keep the configured fixture file path.
        // Why: The test reads the calls from this file.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const path = callsPath;
        // ```
        Ok(found) => found,
        // Record nothing when no file was named.
        // Why: A stand-in used outside a recording case must still exit cleanly.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return;
        // ```
        Err(_) => return,
    };
    // Build the JSON record object.
    // Why: Fixture comparisons hold the program and argument array.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const record = { program, args: argumentWords };
    // ```
    let mut map: serde_json::Map<String, serde_json::Value> = serde_json::Map::new();
    map.insert(
        String::from("program"),
        serde_json::Value::String(program.to_owned()),
    );
    let mut args: Vec<serde_json::Value> = Vec::new();
    for word in argument_words {
        args.push(serde_json::Value::String(word.clone()));
    }
    map.insert(String::from("args"), serde_json::Value::Array(args));
    let text: String = match serde_json::to_string(&serde_json::Value::Object(map)) {
        // Append one newline after the record.
        // Why: The file holds one JSON object per line.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const line = JSON.stringify(record) + '\n';
        // ```
        Ok(serialized) => format!("{serialized}\n"),
        // Skip a record that could not be serialized.
        // Why: The in-memory record holds only strings and cannot fail in practice.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return;
        // ```
        Err(_) => return,
    };
    // Open the record file for appending and write this call.
    // Why: The test reads all calls in the order the driver made them.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // appendFileSync(callsPath, line);
    // ```
    if let Ok(mut file) = OpenOptions::new()
        .create(true)
        .append(true)
        .open(calls_path.as_str())
    {
        let _written: Result<(), std::io::Error> = file.write_all(text.as_bytes());
    }
}

/// What:
///  Record this program's invocation and exit with the scripted status.
/// Why:
///  The binary under test starts this program as `node` or another command.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// recordCall(program, args); process.exit(status);
/// ```
fn main() -> ExitCode {
    // Read the full command line so the started name keeps its symlink name.
    // Why: The test expects the call record to name the program it invoked.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const words = process.argv;
    // ```
    let argv: Vec<String> = std::env::args().collect();
    // Take the started program's base name.
    // Why: A symlink's own path is an absolute fixture path, not the program word.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const program = basename(words[0] ?? 'stand-in');
    // ```
    let program: String = argv
        .first()
        .and_then(|word| return Path::new(word).file_name())
        .and_then(|name| return name.to_str())
        .map(str::to_owned)
        .unwrap_or_else(|| return String::from("stand-in"));
    // Take every argument word after the program name.
    // Why: The driver passes each argument whole and the test compares them.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const args = words.slice(1);
    // ```
    let argument_words: Vec<String> = argv.into_iter().skip(1).collect();
    // Record the call before exiting.
    // Why: The test observes the call even when a scripted failure status follows.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // recordCall(program, args);
    // ```
    record_call(program.as_str(), argument_words.as_slice());
    // Read the scripted status, defaulting to zero.
    // Why: A case without a status variable expects success.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const status = Number(process.env[STATUS_VARIABLE] ?? '0');
    // ```
    let status: i32 = match std::env::var(STATUS_VARIABLE) {
        // Parse the configured decimal status.
        // Why: A non-numeric value falls back to zero.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const parsed = Number(text);
        // ```
        Ok(text) => text.parse::<i32>().unwrap_or(0),
        // Zero when no status was configured.
        // Why: A successful stand-in exits zero.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const status = 0;
        // ```
        Err(_) => 0,
    };
    // Limit the status to the process's one-byte exit range.
    // Why: `ExitCode` carries a u8 status.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // process.exit(status & 0xff);
    // ```
    let code: u8 = u8::try_from(status & 0xff).unwrap_or(1);
    return ExitCode::from(code);
}
