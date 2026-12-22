//! What:
//!  Fixture loading and path helpers for the marker and optional text tests.
//! Why:
//!  The marker test executes the committed TypeScript capture corpus against the real helpers.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! import cases from '../fixtures/concurrent-process/marker_cases.json' with { type: 'json' };
//! ```

/// Import the public command record used by the marker placeholder control.
/// What:
///     `CommandSpec` is built from the small inline placeholder object.
/// Why:
///     The marker test checks that `<root>` and `<program>` materialize to the case paths.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { CommandSpec } from 'git-policy-cli-e2e';
/// ```
use git_policy_cli_e2e::concurrent_process::CommandSpec;

/// Import the filesystem and path types used to materialize each case root.
/// What:
///     `fs` creates the shared test root and `Path` addresses it.
/// Why:
///     Every marker case runs in a disposable folder produced by `tempfile`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { mkdtemp } from 'node:fs/promises';
/// ```
use std::fs;
use std::path::{
    Path,
    PathBuf,
};

/// Import the async-aware lock and guard that serialize tests sharing the process-wide group registry.
/// What:
///     One static `tokio::sync::Mutex<()>` makes each test hold the runner lock for its whole body.
/// Why:
///     The marker test starts one process and a threaded run must not overlap another test's group kill.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const runnerLock = new Mutex();
/// ```
use tokio::sync::{
    Mutex,
    MutexGuard,
};

/// Import the JSON value type used to read the committed capture fixtures.
/// What:
///     `Value` is any parsed JSON document.
/// Why:
///     The fixture file holds objects,
///     arrays,
///     strings and numbers without a hand-written record type for every row.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const fixture = JSON.parse(text);
/// ```
use serde_json::Value;

/// What:
///  The one lock that serializes tests which start child processes.
/// Why:
///  The active group registry is process-wide and `killActiveGroups` kills every recorded group.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const runnerLock = new Mutex();
/// ```
static RUNNER_LOCK: Mutex<()> = Mutex::const_new(());

/// What:
///  Acquire the process-wide runner test lock.
/// Why:
///  The marker test keeps its child and active-group snapshot isolated from sibling tests.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// await runnerLock.acquire();
/// ```
pub async fn lock_runner() -> MutexGuard<'static, ()> {
    return RUNNER_LOCK.lock().await;
}

/// What:
///  Return the path of the built native helper executable.
/// Why:
///  The marker case that writes a marker while a process runs uses the native helper.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const program = process.execPath;
/// ```
pub fn helper_binary() -> PathBuf {
    return PathBuf::from(env!("CARGO_BIN_EXE_concurrent_process_helper_program"));
}

/// What:
///  Create one disposable case root under the package test target folder.
/// Why:
///  Scratch folders stay in the build directory and are removed when the temp guard drops.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// await mkdtemp(join(targetTmp, prefix));
/// ```
pub fn fresh_root(prefix: &str) -> tempfile::TempDir {
    let base: PathBuf = PathBuf::from(env!("CARGO_TARGET_TMPDIR"));
    fs::create_dir_all(base.as_path()).expect("the test scratch root is made");
    return tempfile::Builder::new()
        .prefix(prefix)
        .tempdir_in(base.as_path())
        .expect("the disposable case root is made");
}

/// What:
///  Read the committed marker capture document.
/// Why:
///  The test compares marker helpers against the exact TypeScript cases.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// JSON.parse(readFileSync('marker_cases.json', 'utf8'));
/// ```
pub fn marker_fixture() -> Value {
    return serde_json::from_str(include_str!(
        "../../fixtures/concurrent-process/marker_cases.json"
    ))
    .expect("the marker capture fixture is JSON");
}

/// What:
///  Replace the fixture placeholders with the case's real paths.
/// Why:
///  The capture stores `<root>` and `<program>` so no temporary path is committed.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// text.replaceAll('<root>', root).replaceAll('<program>', program);
/// ```
pub fn materialize(
    text: &str,
    root: &Path,
    program: &Path,
) -> String {
    let root_text: String = root.to_string_lossy().into_owned();
    let program_text: String = program.to_string_lossy().into_owned();
    return text
        .replace("<root>", root_text.as_str())
        .replace("<program>", program_text.as_str());
}

/// What:
///  Replace the real case paths with the fixture placeholders.
/// Why:
///  Actual filesystem error text compares with the normalized capture.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// text.replaceAll(program, '<program>').replaceAll(root, '<root>');
/// ```
pub fn normalize_text(
    text: &str,
    root: &Path,
    program: &Path,
) -> String {
    let root_text: String = root.to_string_lossy().into_owned();
    let program_text: String = program.to_string_lossy().into_owned();
    return text
        .replace(program_text.as_str(), "<program>")
        .replace(root_text.as_str(), "<root>");
}

/// What:
///  Read a JSON string array into owned strings.
/// Why:
///  The placeholder test reads its command argument array.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// value.map(item => String(item));
/// ```
pub fn string_list(value: &Value) -> Vec<String> {
    let items: &Vec<Value> = value.as_array().expect("the value is a JSON array");
    let mut strings: Vec<String> = Vec::new();
    for item in items {
        strings.push(
            item.as_str()
                .expect("every array item is a string")
                .to_owned(),
        );
    }
    return strings;
}

/// What:
///  Build a `CommandSpec` from one small captured input object.
/// Why:
///  The placeholder control checks `<root>` and `<program>` materialization through the public type.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// { command: materialize(input.command), args: input.args, cwd: materialize(input.cwd), env: input.env, input: input.input };
/// ```
pub fn spec_from_input(
    input: &Value,
    root: &Path,
    program: &Path,
) -> CommandSpec {
    let command_text: &str = input["command"].as_str().expect("the command is a string");
    let cwd_text: &str = input["cwd"].as_str().expect("the cwd is a string");
    let arguments: Vec<String> = string_list(&input["args"])
        .into_iter()
        .map(|argument| return materialize(argument.as_str(), root, program))
        .collect();
    let mut environment: std::collections::BTreeMap<String, String> =
        std::collections::BTreeMap::new();
    let environment_object = input["env"].as_object().expect("the env is a JSON object");
    for (name, value) in environment_object {
        environment.insert(
            name.clone(),
            value
                .as_str()
                .expect("every environment value is a string")
                .to_owned(),
        );
    }
    let input_value: Option<String> = match input.get("input") {
        Some(value) if !value.is_null() => Some(
            value
                .as_str()
                .expect("the input is text or null")
                .to_owned(),
        ),
        _ => None,
    };
    return CommandSpec {
        command: PathBuf::from(materialize(command_text, root, program)),
        args: arguments,
        cwd: PathBuf::from(materialize(cwd_text, root, program)),
        env: environment,
        input: input_value,
    };
}
