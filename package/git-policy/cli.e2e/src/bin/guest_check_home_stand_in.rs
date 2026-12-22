//! What:
//!  An inert stand-in program for the guest child-home tests.
//! Why:
//!  The tests record the complete environment every guest driver hands its children
//!  without starting a guest,
//!  VM,
//!  container service,
//!  network or real command.
//!  It appends one JSON record per invocation and exits zero with no output.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! fs.appendFileSync(process.env.GUEST_CHECK_HOME_RECORD, JSON.stringify({ program, args, environment: process.env }) + '\n');
//! process.exit(0);
//! ```

/// Import the JSON object and value types.
/// What:
///  `Map` builds one JSON record and `Value` holds its strings,
/// arrays and nested map.
/// Why:
///  The record shape is fixed test data:
/// program name,
/// arguments and environment.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const record = { program, args, environment };
/// ```
use serde_json::{
    Map,
    Value,
};

/// Import explicit-mode file opening for the append-only record.
/// What:
///  `OpenOptions` creates or appends the file and `OpenOptionsExt::mode` states its mode.
/// Why:
///  A fixture record is private to its test and never depends on the process umask.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// fs.openSync(path, 'a', 0o600);
/// ```
use std::fs::OpenOptions;
use std::io::Write;
use std::os::unix::fs::OpenOptionsExt;

/// Import path handling for the record path and the invoked program name.
/// What:
///  `Path` borrows a filesystem path and extracts its final component.
/// Why:
///  The stand-in is linked as `mvm`,
/// `node` and `tar`,
/// so its argv zero names the role.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// path.basename(process.argv[1]);
/// ```
use std::path::Path;

/// Import the process exit status type.
/// What:
///  `ExitCode` returns success after the record is appended and failure when writing it fails.
/// Why:
///  A test must see a record failure rather than a silent missing invocation.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// process.exitCode = 1;
/// ```
use std::process::ExitCode;

/// The environment variable naming the JSON-lines record file.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const RECORD_VARIABLE = 'GUEST_CHECK_HOME_RECORD';
/// ```
const RECORD_VARIABLE: &str = "GUEST_CHECK_HOME_RECORD";

/// The mode of the append-only record file.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const RECORD_MODE = 0o600;
/// ```
const RECORD_MODE: u32 = 0o600;

/// Answer the name this stand-in was invoked under.
/// What:
///  `program_name` reads the executable path from argv zero and takes its final component.
/// Why:
///  One binary serves every symlinked program name a guest driver searches for.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// path.basename(process.argv[1] ?? '');
/// ```
fn program_name() -> String {
    // Read the first argument word without changing the process arguments.
    // Why: The symlink name is the runnable role the driver started.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const argv = std::env::args().collect();
    // ```
    let mut arguments = std::env::args();
    // Take argv zero and leave its absence as empty text.
    // Why: A missing argv zero names no program.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const first = args[0] ?? '';
    // ```
    let Some(first_word) = arguments.next() else {
        return String::new();
    };
    // Ask the path type for the final component as text.
    // Why: A symlink invoked through PATH reports the name the driver used.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return path.basename(first);
    // ```
    return match Path::new(first_word.as_str()).file_name() {
        Some(name) => name.to_string_lossy().into_owned(),
        None => String::new(),
    };
}

/// Build one JSON value from every named field.
/// What:
///  `insert_field` adds a string field to the record map.
/// Why:
///  The test reads program,
/// args and environment by those names.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// record[name] = value;
/// ```
fn insert_field(
    record: &mut Map<String, Value>,
    field_name: &str,
    value: Value,
) {
    // Store the field under its fixed name.
    // Why: Every record has the same shape.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // record[fieldName] = value;
    // ```
    record.insert(field_name.to_owned(), value);
}

/// Append one invocation record to the configured file.
/// What:
///  `record_invocation` reads the record path from the environment,
///  captures the complete environment and argument list and appends one JSON line.
/// Why:
///  The tests prove exactly which variables and paths each guest driver's child received.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// if (!recordPath) return;
/// fs.appendFileSync(recordPath, JSON.stringify({ program: basename(argv0), args: argv.slice(2), environment: process.env }) + '\n');
/// ```
fn record_invocation() -> Result<(), String> {
    // Read the record file path when this invocation is being recorded.
    // Why: A stand-in with no configured record exits cleanly without writing.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const recordPath = process.env[RECORD_VARIABLE];
    // ```
    let record_path = match std::env::var_os(RECORD_VARIABLE) {
        Some(found) => found,
        None => return Ok(()),
    };
    // Capture every variable this child received.
    // Why: The test compares the complete child environment with the expected one.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const environment = { ...process.env };
    // ```
    let mut environment = Map::new();
    for (variable_name, variable_value) in std::env::vars() {
        // Store one variable's exact text under its name.
        // Why: The test reads names and values from this map.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // environment[name] = value;
        // ```
        environment.insert(variable_name, Value::String(variable_value));
    }
    // Capture every argument word after the program name.
    // Why: The test checks which driver command reached the stand-in.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const args = process.argv.slice(2);
    // ```
    let mut argument_values: Vec<Value> = Vec::new();
    for argument_word in std::env::args().skip(1) {
        // Keep one argument word as JSON text.
        // Why: The record keeps the exact command line in order.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // args.push(word);
        // ```
        argument_values.push(Value::String(argument_word));
    }
    // Build the complete record object.
    // Why: One JSON line names the program, its arguments and its environment.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const record = { program, args, environment };
    // ```
    let mut record = Map::new();
    insert_field(&mut record, "program", Value::String(program_name()));
    insert_field(&mut record, "args", Value::Array(argument_values));
    insert_field(&mut record, "environment", Value::Object(environment));
    // Serialize the record to one line of JSON text.
    // Why: The test reads one invocation per line.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const line = JSON.stringify(record);
    // ```
    let line: String = serde_json::to_string(&Value::Object(record))
        .map_err(|serialize_error| return serialize_error.to_string())?;
    // Open the record file for appending with its stated private mode.
    // Why: The test owns this file and the mode never depends on the umask.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const handle = fs.openSync(recordPath, 'a', 0o600);
    // ```
    let mut record_file = OpenOptions::new()
        .append(true)
        .create(true)
        .mode(RECORD_MODE)
        .open(Path::new(record_path.as_os_str()))
        .map_err(|open_error| return open_error.to_string())?;
    // Append the record line with its newline.
    // Why: Each invocation is one line the test parses on its own.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // fs.writeSync(handle, line + '\n');
    // ```
    writeln!(record_file, "{line}").map_err(|write_error| return write_error.to_string())?;
    return Ok(());
}

/// Run the inert stand-in and end with its status.
/// What:
///  `main` calls `record_invocation` and reports a write failure on standard error.
/// Why:
///  The stand-in never runs a real guest command;
///  it only records the environment it was given.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// recordInvocation();
/// process.exit(0);
/// ```
fn main() -> ExitCode {
    return match record_invocation() {
        Ok(()) => ExitCode::SUCCESS,
        Err(error_text) => {
            eprintln!("guest check home stand-in: {error_text}");
            ExitCode::from(1)
        }
    };
}
