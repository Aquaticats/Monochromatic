//! What:
//!  Replays the committed machine-global lock path,
//!  row and repair cases.
//! Why:
//!  The captured TypeScript decides which lock path,
//!  which row and whether a one-row repair is planned,
//!  and the Rust port must preserve those answers and leave lock files unchanged.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // Replay global-lock.json cases through the ported functions and disposable roots.
//! ```

/// Import the shared fixture helpers.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { loadFixture, cases, ... } from './support.ts';
/// ```
use crate::installation_fixture_support::{
    case_input,
    case_name,
    cases,
    disposable_fixture_parent,
    expected_error,
    expected_value,
    load_fixture,
    operation,
    string_field,
};
/// Import the machine-global lock API under test.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { globalLockPath, globalLockVersion, machineGlobalLockRepair } from 'git_policy_cli_container_tests';
/// ```
use git_policy_cli_container_tests::installation_gate_error::InstallationGateError;
use git_policy_cli_container_tests::installation_global_lock::{
    MachineGlobalEnvironment,
    MachineGlobalLockRepair,
    global_lock_path,
    global_lock_version,
    machine_global_lock_repair,
};
/// Import the step record serialized inside repair results.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { InstallStep } from 'git_policy_cli_container_tests';
/// ```
use git_policy_cli_container_tests::installation_steps::InstallStep;
/// Import JSON values for captured inputs and expected outputs.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // JSON fixture trees.
/// ```
use serde_json::Value;
/// Import `Path` and `PathBuf` for disposable root paths.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { join } from 'node:path';
/// ```
use std::path::Path;

/// What:
///  `environment_from_json` builds the explicit environment record from a captured object.
/// Why:
///  The Rust port takes folders explicitly instead of reading process-wide variables.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function environmentFromJson(value: Value): MachineGlobalEnvironment
/// ```
fn environment_from_json(value: &Value) -> MachineGlobalEnvironment {
    // What: `read` maps one optional uppercase field to an optional owned `String`.
    // Why:
    //  A missing field and an empty string are both represented but apart.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const configHome = value.XDG_CONFIG_HOME ?? undefined;
    // ```
    let config_home: Option<String> = value
        .get("XDG_CONFIG_HOME")
        .and_then(Value::as_str)
        .map(String::from);
    // What: `home` maps the captured home folder field.
    // Why:
    //  The path reader uses it when the config home is absent or empty.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const home = value.HOME ?? undefined;
    // ```
    let home: Option<String> = value.get("HOME").and_then(Value::as_str).map(String::from);
    // What:
    //  `MachineGlobalEnvironment { xdg_config_home: config_home, home }`
    //  returns the explicit folder record.
    // Why:
    //  The same struct drives the ported path reader and repair planner.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return { XDG_CONFIG_HOME: configHome, HOME: home };
    // ```
    return MachineGlobalEnvironment {
        xdg_config_home: config_home,
        home,
    };
}

/// What:
///  `environment_under_root` replaces the captured `<root>` placeholder in one folder value.
/// Why:
///  Each repair case runs against its own disposable root instead of `/x/config` or `/x/home`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function environmentUnderRoot(captured: Value, root: string): MachineGlobalEnvironment
/// ```
fn environment_under_root(
    captured: &Value,
    root: &Path,
) -> MachineGlobalEnvironment {
    // What: `root_text` borrows the disposable root as text.
    // Why:
    //  The fixture placeholders are replaced with this exact path.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const rootText = root;
    // ```
    let root_text: std::borrow::Cow<'_, str> = root.to_string_lossy();
    // What: `config_home` replaces `<root>` in the config folder when present.
    // Why:
    //  Every repair case then reads only under the disposable directory.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const configHome = captured.XDG_CONFIG_HOME?.replace('<root>', rootText);
    // ```
    let config_home: Option<String> = captured
        .get("XDG_CONFIG_HOME")
        .and_then(Value::as_str)
        .map(|value| return value.replace("<root>", root_text.as_ref()));
    // What: `home` replaces `<root>` in the home folder when present.
    // Why:
    //  Fallback paths also stay under the disposable root.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const home = captured.HOME?.replace('<root>', rootText);
    // ```
    let home: Option<String> = captured
        .get("HOME")
        .and_then(Value::as_str)
        .map(|value| return value.replace("<root>", root_text.as_ref()));
    // What: Return the explicit environment rooted at the disposable folder.
    // Why:
    //  No case can reach a real machine-global lock.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return { XDG_CONFIG_HOME: configHome, HOME: home };
    // ```
    return MachineGlobalEnvironment {
        xdg_config_home: config_home,
        home,
    };
}

/// What:
///  `replace_detail_after` replaces the library-specific suffix after one captured marker.
/// Why:
///  The fixtures record `<JSON.parse error>` and `<os error>` because Node and Rust word those details differently.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function replaceDetailAfter(text: string, marker: string, replacement: string): string
/// ```
fn replace_detail_after(
    text: &str,
    marker: &str,
    replacement: &str,
) -> String {
    // What: `position` finds the marker when the sentence reaches that detail.
    // Why:
    //  Only the detail after the marker is normalized; the prefix stays exact.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const position = text.indexOf(marker);
    // ```
    let position: Option<usize> = text.find(marker);
    // What: `Some(index)` carries the found byte offset.
    // Why:
    //  Slicing before the marker end keeps the exact message prefix.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (position === -1) return text;
    // ```
    let Some(index) = position else {
        // What: `.to_owned()` copies the unchanged sentence.
        // Why:
        //  No detail marker matched, so the text is returned whole.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return text;
        // ```
        return text.to_owned();
    };
    // What: `prefix_end` is the byte offset just after the marker.
    // Why:
    //  The normalized message keeps the marker and replaces what follows.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const prefixEnd = position + marker.length;
    // ```
    let prefix_end: usize = index + marker.len();
    // What: `format!` joins the exact prefix with the documented placeholder.
    // Why:
    //  The fixture compares the stable sentence while ignoring runtime wording.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return text.slice(0, prefixEnd) + replacement;
    // ```
    return format!("{}{replacement}", &text[..prefix_end]);
}

/// What:
///  `normalized_message` applies the fixture's documented normalizations to a refusal.
/// Why:
///  The fixture cannot hold Node's JSON or OS wording,
///  but the prefix and class stay exact.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function normalizedMessage(message: string, root: string): string { ... }
/// ```
fn normalized_message(
    message: &str,
    root: Option<&Path>,
) -> String {
    // What: `root_removed` replaces the disposable root with `<root>` when a root is supplied.
    // Why:
    //  Captured paths name `<root>` instead of a run's scratch folder.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // let text = root ? message.replaceAll(root, '<root>') : message;
    // ```
    let root_removed: String = match root {
        Some(root_path) => {
            let root_text: std::borrow::Cow<'_, str> = root_path.to_string_lossy();
            message.replace(root_text.as_ref(), "<root>")
        }
        None => message.to_owned(),
    };
    // What: Normalize a JSON parse detail after the captured lock marker.
    // Why:
    //  `serde_json` and Node word parse errors differently.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // text = text.replace(/is not JSON this install can read: .*/, '...<JSON.parse error>');
    // ```
    let json_normalized: String = replace_detail_after(
        root_removed.as_str(),
        "is not JSON this install can read: ",
        "<JSON.parse error>",
    );
    // What: Normalize an OS read detail after the captured file marker.
    // Why:
    //  `std::io::Error` and Node word the OS detail differently.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // text = text.replace(/could not be read: .*/, 'could not be read: <os error>');
    // ```
    return replace_detail_after(
        json_normalized.as_str(),
        "could not be read: ",
        "<os error>",
    );
}

/// What:
///  `assert_captured_error` compares an error's name and normalized message with a fixture.
/// Why:
///  Both lock path and lock row refusal cases assert those fields.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function assertCapturedError(error: NativeGateError, item: Value, root?: string): void
/// ```
fn assert_captured_error(
    error: &InstallationGateError,
    item: &Value,
    root: Option<&Path>,
) {
    // What: `expected_name` and `expected_message` are the recorded refusal fields.
    // Why:
    //  The fixture records both class name and sentence.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const [expectedName, expectedMessage] = expectedError(item);
    // ```
    let (expected_name, expected_message): (&str, &str) = expected_error(item);
    // What: Check the stable error class name.
    // Why:
    //  Callers distinguish NativeGateError from unrelated failures.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // expect(error.name).toBe(expectedName);
    // ```
    assert_eq!(error.name(), expected_name, "{}", case_name(item));
    // What: Compare the normalized sentence with the fixture.
    // Why:
    //  The captured prefix must remain exact.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // expect(normalizedMessage(error.message, root)).toBe(expectedMessage);
    // ```
    assert_eq!(
        normalized_message(error.message(), root),
        expected_message,
        "{}",
        case_name(item)
    );
}

/// What:
///  `replay_global_lock_case` runs one captured lock path,
///  row or repair case.
/// Why:
///  All captured machine-global lock behavior shares one fixture dispatch.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function replayGlobalLockCase(item: Value): void { ... }
/// ```
fn replay_global_lock_case(item: &Value) {
    // What: `input` borrows the captured case input.
    // Why:
    //  Each operation reads its fields from it.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const input = item.input;
    // ```
    let input: &Value = case_input(item);
    // What: `which` names the captured operation.
    // Why:
    //  Dispatch selects the matching ported function.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const which = item.operation;
    // ```
    let which: &str = operation(item);
    // What: `global-lock-path` resolves the path from explicit folders.
    // Why:
    //  The captured cases check precedence and normalization.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (which === 'global-lock-path') { ... }
    // ```
    if which == "global-lock-path" {
        // What: `environment` decodes the captured explicit folder record.
        // Why:
        //  The path reader takes explicit folders.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const environment = environmentFromJson(input.environment);
        // ```
        let environment: MachineGlobalEnvironment = environment_from_json(
            input
                .get("environment")
                .expect("captured environment object"),
        );
        // What: `actual` is the Result of resolving the lock path.
        // Why:
        //  Some captured environments are refused.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const actual = globalLockPath({ environment });
        // ```
        let actual: Result<String, InstallationGateError> = global_lock_path(&environment);
        // What: Match the result to compare the path string or refusal.
        // Why:
        //  Both outcomes are captured.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (expected(item).error) { ... } else { ... }
        // ```
        match actual {
            Ok(path) => {
                // What: Compare the produced path with the captured string.
                // Why:
                //  Priority and slash normalization are exact.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // expect(path).toBe(item.expected.value);
                // ```
                assert_eq!(
                    Value::from(path),
                    *expected_value(item),
                    "{}",
                    case_name(item)
                );
            }
            Err(error) => {
                // What: Check the captured refusal.
                // Why:
                //  Missing folders must produce the captured sentence.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // assertCapturedError(error, item);
                // ```
                assert_captured_error(&error, item, None);
            }
        }
        return;
    }
    // What: `global-lock-version` reads a tool row from lock text.
    // Why:
    //  The captured cases cover absent rows and malformed JSON.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (which === 'global-lock-version') { ... }
    // ```
    if which == "global-lock-version" {
        // What: `lock_path`, `lock_text` and `tool_name` borrow the captured strings.
        // Why:
        //  The reader takes all three explicitly.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const lockPath = input.lockPath; const lockText = input.lockText; const toolName = input.toolName;
        // ```
        let lock_path: &str = string_field(input, "lockPath");
        let lock_text: &str = string_field(input, "lockText");
        let tool_name: &str = string_field(input, "toolName");
        // What: `actual` is the Result of reading the row.
        // Why:
        //  An absent row is `Ok(None)` and malformed JSON is `Err`.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const actual = globalLockVersion({ lockPath, lockText, toolName });
        // ```
        let actual: Result<Option<String>, InstallationGateError> =
            global_lock_version(lock_path, lock_text, tool_name);
        // What: Match the result shape.
        // Why:
        //  Captured success cases compare null (no row) or a version string.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (expectedObject.error) { ... } else if (expectedObject.value === null) { ... } else { ... }
        // ```
        match actual {
            Ok(version) => {
                // What: `answer` maps `None` to JSON null and `Some(text)` to a JSON string.
                // Why:
                //  The fixture represents the TypeScript `NO_GLOBAL_LOCK_ROW` symbol as null.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // const answer = version === NO_GLOBAL_LOCK_ROW ? null : version;
                // ```
                let answer: Value = match version {
                    Some(text) => Value::from(text),
                    None => Value::Null,
                };
                // What: Compare the row answer with the captured value.
                // Why:
                //  Absent rows and version strings must match exactly.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // expect(answer).toEqual(item.expected.value);
                // ```
                assert_eq!(answer, *expected_value(item), "{}", case_name(item));
            }
            Err(error) => {
                // What: Check the captured refusal with the JSON detail normalized.
                // Why:
                //  The lock path and prefix must stay exact.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // assertCapturedError(error, item);
                // ```
                assert_captured_error(&error, item, None);
            }
        }
        return;
    }
    // What: `machine-global-lock-repair` plans or skips a one-row repair.
    // Why:
    //  The captured cases run against explicit disposable roots.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (which === 'machine-global-lock-repair') { ... }
    // ```
    if which == "machine-global-lock-repair" {
        // What: `scratch` is an exclusive disposable directory under the crate target.
        // Why:
        //  No case touches a real machine-global lock.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const scratch = mkdtemp(join(targetDir, 'installation-global-lock-'));
        // ```
        let scratch = tempfile::tempdir_in(disposable_fixture_parent())
            .expect("disposable lock root is created");
        // What: `environment` roots the captured folders at this disposable directory.
        // Why:
        //  The environment values have `<root>` replaced.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const environment = environmentUnderRoot(input.environment, scratch);
        // ```
        let environment: MachineGlobalEnvironment = environment_under_root(
            input
                .get("environment")
                .expect("captured environment object"),
            scratch.path(),
        );
        // What: `lock_path` resolves where this case's lock state must be materialized when the environment names a root.
        // Why:
        //  The test writes only inside the disposable root; an empty environment refuses before any path exists.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const lockPath = globalLockPath({ environment });
        // ```
        let lock_path_result: Result<String, InstallationGateError> =
            global_lock_path(&environment);
        let lock_path: Option<String> = match lock_path_result {
            Ok(path) => Some(path),
            Err(_error) => None,
        };
        // What: `lock_path_object` borrows an optional path for filesystem operations.
        // Why:
        //  Captured refusal cases name no folder and therefore materialize no lock.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const lockPathObject = lockPath;
        // ```
        let lock_path_object: Option<&Path> = lock_path.as_deref().map(Path::new);
        // What: `lock_state` borrows the captured state record.
        // Why:
        //  Its kind decides whether the test creates a file, directory or nothing.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const lockState = input.lockState;
        // ```
        let lock_state: &Value = input.get("lockState").expect("captured lock state");
        // What: `state_kind` borrows the captured state kind.
        // Why:
        //  The test materializes only the named state.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const stateKind = lockState.kind;
        // ```
        let state_kind: &str = string_field(lock_state, "kind");
        // What: `before` stores the file bytes before the planner runs.
        // Why:
        //  The test proves the planner preserves previous state on success and failure.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // let before: Uint8Array | null = null;
        // ```
        let mut before: Option<Vec<u8>> = None;
        // What: Materialize a file state when the fixture names one.
        // Why:
        //  The repair planner reads the lock file but must not write it.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (stateKind === 'file') { mkdirSync(dirname(lockPath), { recursive: true }); writeFileSync(lockPath, lockState.text); before = readFileSync(lockPath); }
        // ```
        if state_kind == "file" {
            // What: A file state requires a resolved disposable lock path.
            // Why:
            //  The test must not write anywhere when no root was named.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // if (!lockPathObject) throw new Error('file state needs a disposable root');
            // ```
            let Some(file_path) = lock_path_object else {
                panic!(
                    "{} names a file lock without a disposable root",
                    case_name(item)
                );
            };
            // What: `parent` is the lock's parent directory.
            // Why:
            //  The toolchain folder must exist before the lock is written.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const parent = dirname(lockPathObject);
            // ```
            let parent: Option<&Path> = file_path.parent();
            // What: `Some(parent_path)` is the toolchain folder path.
            // Why:
            //  Directory creation needs it.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // mkdirSync(parent, { recursive: true });
            // ```
            if let Some(parent_path) = parent {
                std::fs::create_dir_all(parent_path).expect("lock parent is created");
            }
            // What: `file_text` borrows the captured lock text.
            // Why:
            //  The fixture's exact JSON text becomes the lock's previous bytes.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const fileText = lockState.text;
            // ```
            let file_text: &str = string_field(lock_state, "text");
            // What: Write the captured lock text.
            // Why:
            //  The planner reads these bytes.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // writeFileSync(lockPathObject, fileText);
            // ```
            std::fs::write(file_path, file_text.as_bytes()).expect("lock fixture is written");
            // What: Read and store the bytes before the planner call.
            // Why:
            //  The test later compares the file byte for byte.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // before = readFileSync(lockPathObject);
            // ```
            before = Some(std::fs::read(file_path).expect("lock fixture is readable"));
        }
        // What: Materialize a directory state when the fixture names one.
        // Why:
        //  Reading a directory must fail with the captured unreadable-file refusal.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (stateKind === 'directory') mkdirSync(lockPathObject, { recursive: true });
        // ```
        if state_kind == "directory" {
            // What: A directory state requires a resolved disposable lock path.
            // Why:
            //  The test must not touch a real path.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // if (!lockPathObject) throw new Error('directory state needs a disposable root');
            // ```
            let Some(directory_path) = lock_path_object else {
                panic!(
                    "{} names a directory lock without a disposable root",
                    case_name(item)
                );
            };
            std::fs::create_dir_all(directory_path).expect("lock directory fixture is created");
        }
        // What: `repository` and `version` borrow the captured planner inputs.
        // Why:
        //  The planned step names the repository and compares against the release.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const repository = input.repository; const version = input.version;
        // ```
        let repository: &str = string_field(input, "repository");
        let version: &str = string_field(input, "version");
        // What: `actual` is the Result of planning the repair without writing anything.
        // Why:
        //  The port only plans the chromapm step.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const actual = await machineGlobalLockRepair({ repository, version });
        // ```
        let actual: Result<Option<MachineGlobalLockRepair>, InstallationGateError> =
            machine_global_lock_repair(&environment, repository, version);
        // What: Check the disposable lock state after the planner call.
        // Why:
        //  Previous state must survive on every path.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // assert.equal(readFileSync(lockPathObject), before);
        // ```
        if state_kind == "file" {
            // What: `file_path` is the resolved disposable lock path for this case.
            // Why:
            //  The test compares previous and current bytes at this path.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const filePath = lockPathObject;
            // ```
            let Some(file_path) = lock_path_object else {
                panic!(
                    "{} compares a file lock without a disposable root",
                    case_name(item)
                );
            };
            // What: Read the current file bytes.
            // Why:
            //  They must equal the stored previous bytes.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const after = readFileSync(lockPathObject);
            // ```
            let after: Vec<u8> = std::fs::read(file_path).expect("lock still readable");
            // What: Compare previous and current bytes.
            // Why:
            //  Even a failed plan must not modify the lock.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // assert.deepEqual(after, before);
            // ```
            assert_eq!(
                Some(after),
                before,
                "the repair planner must not write the lock: {}",
                case_name(item)
            );
        }
        // What: Check a directory state stayed a directory.
        // Why:
        //  A failed plan must not replace or remove the lock path.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (stateKind === 'directory') assert.ok(statSync(lockPathObject).isDirectory());
        // ```
        if state_kind == "directory" {
            let directory_path: Option<&Path> = lock_path_object;
            if let Some(path) = directory_path {
                assert!(path.is_dir(), "{}", case_name(item));
            }
        }
        // What: Check a missing state remained missing.
        // Why:
        //  A failed plan must not create the lock.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (stateKind === 'missing') assert.ok(!existsSync(lockPathObject));
        // ```
        if state_kind == "missing"
            && let Some(path) = lock_path_object
        {
            assert!(!path.exists(), "{}", case_name(item));
        }
        // What: Match the planner result against the captured shape.
        // Why:
        //  Each case expects no repair, a planned repair or a refusal.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (expected(item).error) { ... } else if (expected(item).value.kind === 'no-repair') { ... } else { ... }
        // ```
        match actual {
            Ok(answer) => {
                // What: `expected_object` borrows the captured expected success object.
                // Why:
                //  Its `kind` selects no repair or repair shape.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // const expectedObject = expected(item).value;
                // ```
                let expected_object: &Value = expected_value(item);
                // What: `kind` borrows the captured result kind.
                // Why:
                //  It distinguishes `no-repair` from `repair`.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // const kind = expectedObject.kind;
                // ```
                let kind: &str = string_field(expected_object, "kind");
                // What: A `no-repair` case expects `Ok(None)`.
                // Why:
                //  A missing, absent, equal or newer row needs no plan.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // if (kind === 'no-repair') { expect(answer).toBe(NO_MACHINE_GLOBAL_LOCK_REPAIR); return; }
                // ```
                if kind == "no-repair" {
                    assert!(answer.is_none(), "{}", case_name(item));
                    return;
                }
                // What: A repair case expects the planned step and previous locked version.
                // Why:
                //  The fixture records both fields.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // const repair = answer as MachineGlobalLockRepair;
                // ```
                let repair: MachineGlobalLockRepair = match answer {
                    Some(repair) => repair,
                    None => panic!("{} expected a repair", case_name(item)),
                };
                // What: Compare the older locked version.
                // Why:
                //  The install report names the version the row held.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // expect(repair.lockedVersion).toBe(expectedObject.lockedVersion);
                // ```
                assert_eq!(
                    Value::from(repair.locked_version.clone()),
                    expected_object["lockedVersion"],
                    "{}",
                    case_name(item)
                );
                // What: Serialize the planned step for comparison with the captured step object.
                // Why:
                //  Program, arguments, repository and markers must all match.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // expect(repair.step).toEqual(expectedObject.step);
                // ```
                let step_value: Value =
                    serde_json::to_value(&repair.step).expect("planned step serializes");
                assert_eq!(step_value, expected_object["step"], "{}", case_name(item));
                // What: Cast the step field type check to ensure typed step is used.
                // Why:
                //  `InstallStep` is the shared step record this test asserts.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // const step: InstallStep = repair.step;
                // ```
                let step: &InstallStep = &repair.step;
                // What: Check the step program is chromapm.
                // Why:
                //  The captured repair uses chromapm's one-row command.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // expect(step.program).toBe('chromapm');
                // ```
                assert_eq!(step.program, "chromapm");
            }
            Err(error) => {
                // What: Check the captured refusal with the disposable root normalized.
                // Why:
                //  Malformed lock JSON and malformed versions refuse with exact prefixes.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // assertCapturedError(error, item, scratch);
                // ```
                assert_captured_error(&error, item, Some(scratch.path()));
            }
        }
        return;
    }
    // What:
    //  An unknown operation must fail loudly.
    // Why:
    //  A fixture edit must not silently stop being replayed.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // throw new Error(`unknown operation ${which}`);
    // ```
    panic!("compare the captured global lock operation {which}");
}

/// What:
///  `replay_global_lock_operation` runs every captured case of one operation.
/// Why:
///  Named tests share the replay code with the full-corpus control.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function replayGlobalLockOperation(which: string): number { ... }
/// ```
fn replay_global_lock_operation(which: &str) -> usize {
    // What: `fixture` parses the captured machine-global lock file.
    // Why:
    //  It holds all operations and their cases.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const fixture = loadFixture('global-lock.json');
    // ```
    let fixture: Value = load_fixture("global-lock.json");
    // What: `seen` counts replayed cases.
    // Why:
    //  The caller asserts the operation was present.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // let seen = 0;
    // ```
    let mut seen: usize = 0;
    // What: `for` visits every captured case.
    // Why:
    //  Only the requested operation is replayed here.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // for (const item of cases(fixture)) { ... }
    // ```
    for item in cases(&fixture) {
        // What: Skip cases of another operation.
        // Why:
        //  Named tests target one operation at a time.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (operation(item) !== which) continue;
        // ```
        if operation(item) != which {
            continue;
        }
        // What: Replay this captured case.
        // Why:
        //  It asserts expected output and lock preservation.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // replayGlobalLockCase(item);
        // ```
        replay_global_lock_case(item);
        // What: Count one replayed case.
        // Why:
        //  The caller checks the filter matched.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // seen += 1;
        // ```
        seen += 1;
    }
    // What: Return the replayed count.
    // Why:
    //  The caller asserts it is nonzero.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return seen;
    // ```
    return seen;
}

/// What:
///  `captured_global_lock_cases_match_the_typescript_oracle` replays all lock cases.
/// Why:
///  The committed fixture must not contain an unreplayed operation.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// for (const item of cases(loadFixture('global-lock.json'))) replayGlobalLockCase(item);
/// ```
#[test]
fn captured_global_lock_cases_match_the_typescript_oracle() {
    // What: `fixture` parses the captured machine-global lock file.
    // Why:
    //  The loop covers every operation in it.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const fixture = loadFixture('global-lock.json');
    // ```
    let fixture: Value = load_fixture("global-lock.json");
    // What: `count` counts replayed cases.
    // Why:
    //  An empty fixture would make the replay vacuous.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // let count = 0;
    // ```
    let mut count: usize = 0;
    // What: `for` replays every captured case.
    // Why:
    //  Each case compares against its oracle.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // for (const item of cases(fixture)) { replayGlobalLockCase(item); count += 1; }
    // ```
    for item in cases(&fixture) {
        // What: Replay one captured machine-global lock case.
        // Why:
        //  It asserts expected output and preserves disposable lock bytes.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // replayGlobalLockCase(item);
        // ```
        replay_global_lock_case(item);
        count += 1;
    }
    // What: Assert at least one case was replayed.
    // Why:
    //  A zero-case fixture would pass silently otherwise.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // expect(count).toBeGreaterThan(0);
    // ```
    assert!(count > 0);
}

/// What:
///  `names_the_machine_global_lock_from_the_config_home_or_the_home_folder_and_reads_its_row_for_a_tool`
///  checks the captured lock path and row cases.
/// Why:
///  This replaces the TypeScript lock path and row reader control.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expect(globalLockPath({ environment: { HOME: '/x/home' } })).toBe(...);
/// expect(globalLockVersion(...)).toBe(...);
/// ```
#[test]
fn names_the_machine_global_lock_from_the_config_home_or_the_home_folder_and_reads_its_row_for_a_tool()
 {
    // What: Replay the path and row reader operations.
    // Why:
    //  The fixture includes absent rows, malformed JSON and folder precedence.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // expect(replayGlobalLockOperation('global-lock-path')).toBeGreaterThan(0);
    // expect(replayGlobalLockOperation('global-lock-version')).toBeGreaterThan(0);
    // ```
    assert!(replay_global_lock_operation("global-lock-path") > 0);
    assert!(replay_global_lock_operation("global-lock-version") > 0);
}

/// What:
///  `resolves_parent_and_dot_segments_in_lock_paths_like_node` checks path joining beyond the captured vectors.
/// Why:
///  Node's `path.join` also resolves parent and dot segments inside a folder value.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expect(globalLockPath({ environment: { XDG_CONFIG_HOME: '/x/config/../other/./' } })).toBe('/x/other/monochromatic-dev/toolchain/chromapm.lock.json');
/// ```
#[test]
fn resolves_parent_and_dot_segments_in_lock_paths_like_node() {
    // What: `absolute_environment` names an absolute config home with parent and dot segments.
    // Why:
    //  Node's path.join resolves them lexically without touching the filesystem.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const env = { XDG_CONFIG_HOME: '/x/config/../other/./' };
    // ```
    let absolute_environment: MachineGlobalEnvironment = MachineGlobalEnvironment {
        xdg_config_home: Some(String::from("/x/config/../other/./")),
        home: None,
    };
    // What: `absolute_path` resolves the normalized lock path.
    // Why:
    //  It checks both parent and dot segment handling.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const absolutePath = globalLockPath({ environment: env });
    // ```
    let absolute_path: String =
        global_lock_path(&absolute_environment).expect("config home names a root");
    // What: Compare the normalized absolute path.
    // Why:
    //  The parent segment must remove `config` and the dot segment must vanish.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // expect(absolutePath).toBe('/x/other/monochromatic-dev/toolchain/chromapm.lock.json');
    // ```
    assert_eq!(
        absolute_path,
        "/x/other/monochromatic-dev/toolchain/chromapm.lock.json"
    );
    // What: `relative_environment` names a relative config home starting with a parent segment.
    // Why:
    //  A relative path keeps its leading parent when there is no previous segment.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const relative = { XDG_CONFIG_HOME: '../config' };
    // ```
    let relative_environment: MachineGlobalEnvironment = MachineGlobalEnvironment {
        xdg_config_home: Some(String::from("../config")),
        home: None,
    };
    // What: Compare the relative normalized path.
    // Why:
    //  Node keeps the leading parent segment on a relative path.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // expect(globalLockPath({ environment: relative })).toBe('../config/monochromatic-dev/toolchain/chromapm.lock.json');
    // ```
    assert_eq!(
        global_lock_path(&relative_environment).expect("relative config home names a root"),
        "../config/monochromatic-dev/toolchain/chromapm.lock.json"
    );
}

/// What:
///  `plans_an_older_global_lock_row_and_leaves_equal_newer_or_missing_rows_alone`
///  checks the captured repair planner cases and lock preservation.
/// Why:
///  This replaces the TypeScript install controls around the machine-global lock row.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // The old row plans chromapm update --global; equal, newer or missing rows do not.
/// ```
#[test]
fn plans_an_older_global_lock_row_and_leaves_equal_newer_or_missing_rows_alone() {
    // What: Replay all captured repair planner cases.
    // Why:
    //  Each case uses a disposable root and asserts the lock bytes did not change.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // expect(replayGlobalLockOperation('machine-global-lock-repair')).toBeGreaterThan(0);
    // ```
    assert!(replay_global_lock_operation("machine-global-lock-repair") > 0);
}
