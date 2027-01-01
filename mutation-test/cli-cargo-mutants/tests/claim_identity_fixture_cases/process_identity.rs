//! What:
//!  Replay the committed process identity corpus.
//! Why:
//!  Start ticks,
//!  birth text,
//!  boot id,
//!  namespace and current identity must match captured behavior.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // for (const testCase of fixture.cases) assert.deepEqual(run(testCase), testCase.expected);
//! ```

/// Import shared replay helpers.
use crate::comparison::{
    json_object,
    json_string,
    json_u64,
    replay_fixture,
    symbol_value,
};
/// Import the prepared case helper.
use crate::support::PreparedCase;
/// Import the shared failures.
use monochromatic_mutation_test_cli_cargo_mutants::claim_identity_errors::{
    ClaimIdentityError,
    SystemError,
};
/// Import the process identity functions under test.
use monochromatic_mutation_test_cli_cargo_mutants::claim_identity_process_identity::{
    PidNamespace,
    ProcessIdentity,
    current_process_identity_with,
    error_code_of,
    parse_birth,
    read_boot_id_with,
    read_pid_namespace_with,
    read_process_birth_with,
    start_ticks_from_stat,
};
/// Import JSON values.
use serde_json::Value;
/// Import owned paths.
use std::path::{
    Path,
    PathBuf,
};

/// Inert own process id used by the fixture.
const FIXTURE_OWN_PID: u64 = 9001;

/// Resolves an optional fixture process root or the fake system root.
fn process_root(
    prepared: &PreparedCase,
    input: &Value,
) -> PathBuf {
    return match input.get("procRoot").and_then(Value::as_str) {
        Some(text) => PathBuf::from(text),
        None => prepared.system_proc().to_path_buf(),
    };
}

/// Renders one process identity as the fixture JSON shape.
fn identity_value(identity: &ProcessIdentity) -> Value {
    let mut entries: Vec<(&str, Value)> = vec![
        ("pid", json_u64(identity.pid)),
        ("birth", json_string(identity.birth.as_str())),
    ];
    if let Some(namespace) = &identity.namespace {
        entries.push(("namespace", json_string(namespace.as_str())));
    }
    return json_object(entries);
}

/// Runs one process identity fixture operation.
fn evaluate(
    prepared: &PreparedCase,
    operation: &str,
    input: &Value,
) -> Result<Value, ClaimIdentityError> {
    if operation == "errorCodeOf" {
        if input["kind"].as_str() == Some("systemError") {
            let code: &str = input
                .get("code")
                .and_then(Value::as_str)
                .unwrap_or_default();
            let message: &str = input["message"].as_str().expect("message is text");
            let failure: ClaimIdentityError =
                ClaimIdentityError::system(SystemError::new(code, message));
            return Ok(json_string(error_code_of(Some(&failure))));
        }
        return Ok(json_string(error_code_of(None)));
    }
    if operation == "startTicksFromStat" {
        let stat: &str = input["stat"].as_str().expect("stat is text");
        return Ok(match start_ticks_from_stat(stat)? {
            Some(value) => json_string(value.as_str()),
            None => symbol_value("processGone"),
        });
    }
    if operation == "parseBirth" {
        let birth: &str = input["birth"].as_str().expect("birth is text");
        return Ok(match parse_birth(birth) {
            Some(parsed) => json_object(vec![
                ("startTicks", json_string(parsed.start_ticks.as_str())),
                ("boot", json_string(parsed.boot.as_str())),
            ]),
            None => symbol_value("birthNotParsed"),
        });
    }
    if operation == "readBootId" {
        let boot_path: PathBuf = prepared.boot_id_path();
        let value: String = read_boot_id_with(prepared.files(), boot_path.as_path())?;
        return Ok(json_string(value.as_str()));
    }
    if operation == "readProcessBirth" {
        let pid: u64 = input["pid"].as_u64().expect("pid is a number");
        let proc_root: PathBuf = process_root(prepared, input);
        let boot_path: PathBuf = prepared.boot_id_path();
        let birth: Option<String> = read_process_birth_with(
            prepared.files(),
            pid,
            proc_root.as_path(),
            boot_path.as_path(),
        )?;
        return Ok(match birth {
            Some(value) => json_string(value.as_str()),
            None => symbol_value("processGone"),
        });
    }
    if operation == "readPidNamespace" {
        let pid: u64 = input["pid"].as_u64().expect("pid is a number");
        let proc_root: PathBuf = process_root(prepared, input);
        return Ok(
            match read_pid_namespace_with(prepared.files(), pid, proc_root.as_path()) {
                PidNamespace::Named {
                    namespace,
                } => json_string(namespace.as_str()),
                PidNamespace::Unknown => symbol_value("namespaceUnknown"),
            },
        );
    }
    if operation == "currentProcessIdentity" {
        let proc_root: &Path = prepared.system_proc();
        let boot_path: PathBuf = prepared.boot_id_path();
        let identity: ProcessIdentity = current_process_identity_with(
            prepared.files(),
            FIXTURE_OWN_PID,
            proc_root,
            boot_path.as_path(),
        )?;
        return Ok(identity_value(&identity));
    }
    panic!("unknown process-identity fixture operation {operation}");
}

/// Every captured process identity case matches the Rust port.
#[test]
fn replays_process_identity_fixture() {
    replay_fixture("process-identity.json", evaluate);
}
