//! What:
//!  An inert stand-in program for the guest child-home tests.
//! Why:
//!  The tests record the complete environment every guest driver hands its children without starting a guest,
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

/// Gives this test binary an empty home before main.
#[cfg(test)]
use monochromatic_empty_home as _;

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

/// Import the shared stand-in call recorder and invoked name reader.
use git_policy_cli_container_tests::stand_in_program_calls_and_answers::{
    append_record_line_owner_only,
    invoked_program_name,
};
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

/// The variable a check-home store control sets so the recipe step also writes the machine folders.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const WRITE_MACHINE_STORE_VARIABLE = 'GUEST_CHECK_HOME_WRITE_MACHINE_STORE';
/// ```
const WRITE_MACHINE_STORE_VARIABLE: &str = "GUEST_CHECK_HOME_WRITE_MACHINE_STORE";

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

/// Make the machine folders a local recipe create makes under one child's home when the control asks for them.
/// What:
///  `write_machine_store_if_named` reads the control variable,
///  takes the guest name from `--name` and creates `.local/share/mvm/vms/<name>/shared` below `HOME`.
/// Why:
///  The long-lived check-home controls prove that a recipe write lands below the home the driver named.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// if (process.env.GUEST_CHECK_HOME_WRITE_MACHINE_STORE === '1' && program === 'node') {
///   mkdirSync(join(home, '.local', 'share', 'mvm', 'vms', name, 'shared'), { recursive: true });
/// }
/// ```
fn write_machine_store_if_named(
    program: &str,
    argument_words: &[String],
) -> Result<(), String> {
    // Read the control variable; an unset control writes no store.
    // Why: Every other control records calls only.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const writeStore = process.env.GUEST_CHECK_HOME_WRITE_MACHINE_STORE;
    // ```
    let write_store: Option<String> = std::env::var(WRITE_MACHINE_STORE_VARIABLE).ok();
    if write_store.as_deref() != Some("1") || program != "node" {
        return Ok(());
    }
    // Find the guest name in the recipe arguments.
    // Why: The machine folder is named after the guest the create step asked for.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const at = args.indexOf('--name'); const name = at === -1 ? '' : args[at + 1];
    // ```
    let mut guest_name: String = String::new();
    let mut index: usize = 0;
    while index + 1 < argument_words.len() {
        if argument_words[index] == "--name" {
            guest_name = argument_words[index + 1].clone();
        }
        index = index.saturating_add(1);
    }
    // Read the home the child was given and build the store folder below it.
    // Why: The test asserts the store appeared under the checked home.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const store = join(process.env.HOME ?? '', '.local', 'share', 'mvm', 'vms', name, 'shared');
    // ```
    let home: String = std::env::var("HOME").unwrap_or_default();
    let store: std::path::PathBuf = Path::new(home.as_str())
        .join(".local")
        .join("share")
        .join("mvm")
        .join("vms")
        .join(guest_name.as_str())
        .join("shared");
    // Create the folder tree and report a failure to the caller.
    // Why: A missing store would look like a driver that wrote nowhere.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // mkdirSync(store, { recursive: true });
    // ```
    return std::fs::create_dir_all(store.as_path()).map_err(|error| return error.to_string());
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
    let mut argument_words: Vec<String> = Vec::new();
    for argument_word in std::env::args().skip(1) {
        // Keep one argument word as plain text.
        // Why: The record and the optional store folder read the same words.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // args.push(word);
        // ```
        argument_words.push(argument_word);
    }
    // Read the name this stand-in was invoked under.
    // Why: Both the record and the optional store folder name the program role.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const program = basename(process.argv[1] ?? '');
    // ```
    let invoked_name: String = invoked_program_name();
    // Let the store-writing control make the recipe step's machine folders.
    // Why: The check-home tests read where those folders landed.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // writeMachineStoreIfNamed(program, args);
    // ```
    write_machine_store_if_named(invoked_name.as_str(), argument_words.as_slice())?;
    // Turn the argument words into JSON string values for the record.
    // Why: The recorded call line carries a JSON array of strings.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const argumentValues = args.map((word) => word);
    // ```
    let argument_values: Vec<Value> = argument_words
        .into_iter()
        .map(|argument_word| return Value::String(argument_word))
        .collect();
    // Build the complete record object.
    // Why: One JSON line names the program, its arguments and its environment.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const record = { program, args, environment };
    // ```
    let mut record = Map::new();
    insert_field(&mut record, "program", Value::String(invoked_name));
    insert_field(&mut record, "args", Value::Array(argument_values));
    insert_field(&mut record, "environment", Value::Object(environment));
    // Serialize the record to one line of JSON text.
    // Why: The test reads one invocation per line.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const line = JSON.stringify(record);
    // ```
    return append_record_line_owner_only(
        Path::new(record_path.as_os_str()),
        &Value::Object(record),
    );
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
