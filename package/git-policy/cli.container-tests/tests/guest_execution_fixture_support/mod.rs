//! Shared readers and disposable case builders for the guest execution fixtures.

// Import the guest refusal type for outcome records.
// Why: A refusal is compared by its class name and sentence.
//
// In TS you'd write (pseudocode):
// ```ts
// import type { GuestScriptRefusal } from './mvm-guest-error.ts';
// ```
use git_policy_cli_container_tests::guest_script_refusal::GuestScriptRefusal;

// Import JSON value and map types.
// Why: Fixture inputs and expected records are JSON.
//
// In TS you'd write (pseudocode):
// ```ts
// JSON.parse(readFileSync(path, 'utf8'));
// ```
use serde_json::{
    Map,
    Value,
};

// Import filesystem, permission and path pieces.
// Why: Each case gets a disposable folder with stand-in links and files.
//
// In TS you'd write (pseudocode):
// ```ts
// import { mkdirSync, writeFileSync } from 'node:fs';
// ```
use rustix::process::{
    Pid,
    test_kill_process,
};
use std::fs;
use std::os::unix::fs::PermissionsExt;
use std::path::{
    Path,
    PathBuf,
};
use std::time::{
    Duration,
    Instant,
};

/// The workspace fixture directory.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// join(import.meta.dirname, '../fixtures/guest-execution');
/// ```
pub fn fixture_root() -> PathBuf {
    // Resolve the fixture folder from this crate's manifest.
    // Why: Tests run from any working directory.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return join(import.meta.dirname, '../fixtures/guest-execution');
    // ```
    return Path::new(env!("CARGO_MANIFEST_DIR")).join("fixtures/guest-execution");
}

/// Read one fixture file as JSON.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// JSON.parse(readFileSync(join(fixtureRoot(), name), 'utf8'));
/// ```
pub fn fixture(name: &str) -> Value {
    // Read the fixture text and parse it.
    // Why: A malformed fixture must fail loudly.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return JSON.parse(readFileSync(join(fixtureRoot(), name), 'utf8'));
    // ```
    let path: PathBuf = fixture_root().join(name);
    let bytes: Vec<u8> = fs::read(path).expect("fixture file is readable");
    return serde_json::from_slice(bytes.as_slice()).expect("fixture file is valid JSON");
}

/// The case list of one fixture.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// fixture.cases;
/// ```
pub fn cases(fixture_value: &Value) -> &Vec<Value> {
    // Borrow the fixture's case array.
    // Why: Every fixture test walks its named cases.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return fixture.cases;
    // ```
    return fixture_value["cases"]
        .as_array()
        .expect("fixture cases are a list");
}

/// Read one string field of an object.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// value[key];
/// ```
pub fn field<'value>(
    value: &'value Value,
    key: &str,
) -> &'value str {
    // Borrow one required string field.
    // Why: Fixture field shapes are part of the boundary.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return value[key];
    // ```
    return value[key]
        .as_str()
        .unwrap_or_else(|| panic!("field {key} is a string"));
}

/// Read one integer field of an object.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// value[key];
/// ```
pub fn integer(
    value: &Value,
    key: &str,
) -> i64 {
    // Read one required integer field.
    // Why: Timeouts, statuses and list lengths are integers in the fixture.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return value[key];
    // ```
    return value[key]
        .as_i64()
        .unwrap_or_else(|| panic!("field {key} is an integer"));
}

/// Read a string array as owned words.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// value.map((word) => word);
/// ```
pub fn string_list(value: &Value) -> Vec<String> {
    // Copy every string element of one list.
    // Why: Request records own their argument words.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return value.map((word) => word);
    // ```
    let mut words: Vec<String> = Vec::new();
    for item in value.as_array().expect("value is a list") {
        words.push(item.as_str().expect("list item is a string").to_owned());
    }
    return words;
}

/// Replace one substring throughout a JSON value.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// JSON.parse(JSON.stringify(value).replaceAll(from, to));
/// ```
pub fn replace_text(
    value: &Value,
    from: &str,
    to: &str,
) -> Value {
    // Walk strings, arrays and objects and replace the known placeholder.
    // Why: Captured inputs use `<case>` and expected outputs use the same names.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return replaceAllInJson(value, from, to);
    // ```
    match value {
        Value::String(text) => return Value::String(text.replace(from, to)),
        Value::Array(items) => {
            let mut replaced: Vec<Value> = Vec::new();
            for item in items {
                replaced.push(replace_text(item, from, to));
            }
            return Value::Array(replaced);
        }
        Value::Object(members) => {
            let mut replaced: Map<String, Value> = Map::new();
            for (key, item) in members {
                replaced.insert(key.clone(), replace_text(item, from, to));
            }
            return Value::Object(replaced);
        }
        _ => return value.clone(),
    }
}

/// Replace the `<case>` and `<repo>` placeholders in one fixture input.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// materializeCase(input, caseDir);
/// ```
pub fn materialize(
    value: &Value,
    case_dir: &Path,
) -> Value {
    // Substitute the disposable folder and the repository root.
    // Why: The fixture stores logical paths and tests use real ones.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return replaceText(replaceText(value, '<case>', caseDir), '<repo>', repoRoot);
    // ```
    let with_case: Value = replace_text(value, "<case>", case_dir.to_string_lossy().as_ref());
    let repo_root: PathBuf = Path::new(env!("CARGO_MANIFEST_DIR"))
        .ancestors()
        .nth(3)
        .expect("repository root above this crate")
        .to_path_buf();
    return replace_text(&with_case, "<repo>", repo_root.to_string_lossy().as_ref());
}

/// Replace the disposable folder and repository root with fixture placeholders.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// normalize(actual, caseDir);
/// ```
pub fn normalize(
    value: &Value,
    case_dir: &Path,
) -> Value {
    // Substitute the actual paths back to their fixture names.
    // Why: Only those documented normalizations apply to expected records.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return replaceText(replaceText(value, caseDir, '<case>'), repoRoot, '<repo>');
    // ```
    let with_case: Value = replace_text(value, case_dir.to_string_lossy().as_ref(), "<case>");
    let repo_root: PathBuf = Path::new(env!("CARGO_MANIFEST_DIR"))
        .ancestors()
        .nth(3)
        .expect("repository root above this crate")
        .to_path_buf();
    return replace_text(&with_case, repo_root.to_string_lossy().as_ref(), "<repo>");
}

/// Create one disposable case folder with its log,
/// bin and stand-in folders.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// mkdtemp(join(packageTarget, 'guest-execution-'));
/// ```
pub fn fresh_case(prefix: &str) -> tempfile::TempDir {
    // Make a subfolder under this crate's target directory.
    // Why: Scratch never lives under the system temporary directory.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const parent = join(packageTarget, 'guest-execution-cases');
    // return mkdtemp(join(parent, prefix));
    // ```
    let parent: PathBuf = Path::new(env!("CARGO_MANIFEST_DIR")).join("target");
    fs::create_dir_all(parent.as_path()).expect("target folder exists");
    let scratch: tempfile::TempDir =
        tempfile::tempdir_in(parent.as_path()).expect("scratch folder is created");
    fs::create_dir_all(scratch.path().join("logs")).expect("logs folder is created");
    fs::create_dir_all(scratch.path().join("bin")).expect("bin folder is created");
    fs::create_dir_all(scratch.path().join("standins")).expect("standins folder is created");
    let _prefix: &str = prefix;
    return scratch;
}

/// Write one scripted stand-in program as a symlink to the native stand-in binary.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// writeFileSync(join(caseDir, 'bin', program), standInProgram, { mode: 0o700 });
/// ```
pub fn write_stand_in(
    case_dir: &Path,
    program: &str,
    answers: &Value,
) {
    // Write the answer list and link the stand-in binary under the program name.
    // Why: The production runner finds the program through the child's PATH.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // writeFileSync(join(caseDir, 'standins', `${program}.json`), JSON.stringify(answers));
    // symlink(standInBinary, join(caseDir, 'bin', program));
    // ```
    let answers_path: PathBuf = case_dir.join("standins").join(format!("{program}.json"));
    let text: String = format!("{answers}\n");
    fs::write(answers_path.as_path(), text).expect("stand-in answers are written");
    let link_path: PathBuf = case_dir.join("bin").join(program);
    let stand_in: &str = env!("CARGO_BIN_EXE_guest_execution_stand_in_program");
    std::os::unix::fs::symlink(stand_in, link_path.as_path()).expect("stand-in link is made");
}

/// Build the complete child environment for one case.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// { PATH: `${caseBin}:${existingPath}`, GUEST_EXECUTION_STANDIN_DIR: caseDir };
/// ```
pub fn environment_for(case_dir: &Path) -> Vec<(String, String)> {
    // Put the case's bin folder first on PATH and name the stand-in folder.
    // Why: Children run stand-ins in a disposable environment and no real home.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return [
    //   ['PATH', `${join(caseDir, 'bin')}:${process.env.PATH ?? ''}`],
    //   ['GUEST_EXECUTION_STANDIN_DIR', caseDir],
    //   ['HOME', join(caseDir, 'home')],
    // ];
    // ```
    let existing_path: String = std::env::var("PATH").unwrap_or_default();
    return vec![
        (
            String::from("PATH"),
            format!("{}:{existing_path}", case_dir.join("bin").to_string_lossy()),
        ),
        (
            String::from("GUEST_EXECUTION_STANDIN_DIR"),
            case_dir.to_string_lossy().into_owned(),
        ),
        (
            String::from("HOME"),
            case_dir.join("home").to_string_lossy().into_owned(),
        ),
        (
            String::from("XDG_RUNTIME_DIR"),
            case_dir.join("runtime").to_string_lossy().into_owned(),
        ),
    ];
}

/// Read the recorded stand-in calls as a JSON array.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// readFileSync(callsPath, 'utf8').trim().split('\n').map(JSON.parse);
/// ```
pub fn read_calls(case_dir: &Path) -> Value {
    // Read the JSON lines and turn them into an array.
    // Why: Each case compares program words and argument arrays in call order.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const lines = readFileSync(join(caseDir, 'standin-calls.jsonl'), 'utf8').split('\n').filter(Boolean);
    // return lines.map((line) => JSON.parse(line));
    // ```
    let calls_path: PathBuf = case_dir.join("standin-calls.jsonl");
    let text: String = match fs::read_to_string(calls_path.as_path()) {
        Ok(read) => read,
        Err(_missing) => return Value::Array(Vec::new()),
    };
    let mut calls: Vec<Value> = Vec::new();
    for line in text.split('\n') {
        if line.is_empty() {
            continue;
        }
        let parsed: Value = serde_json::from_str(line).expect("call line is JSON");
        calls.push(parsed);
    }
    return normalize(&Value::Array(calls), case_dir);
}

/// Describe one file or folder in a case directory as the captured record does.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// { path: `<case>/${relativePath}`, exists, mode, content }
/// ```
pub fn file_record(
    case_dir: &Path,
    relative_path: &str,
) -> Value {
    // Read existence, directory flag, mode and content for one relative path.
    // Why: Captured expectations compare the step log and kept failed log.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const stats = statSync(join(caseDir, relativePath));
    // return { path: `<case>/${relativePath}`, exists: true, mode: stats.mode & 0o777, content: readFileSync(..., 'utf8') };
    // ```
    let full: PathBuf = case_dir.join(relative_path);
    let mut record: Map<String, Value> = Map::new();
    record.insert(
        String::from("path"),
        Value::String(format!("<case>/{relative_path}")),
    );
    let metadata = match fs::symlink_metadata(full.as_path()) {
        Ok(found) => found,
        Err(_missing) => {
            record.insert(String::from("exists"), Value::Bool(false));
            return Value::Object(record);
        }
    };
    record.insert(String::from("exists"), Value::Bool(true));
    if metadata.is_dir() {
        record.insert(String::from("directory"), Value::Bool(true));
        return Value::Object(record);
    }
    let mode: u32 = metadata.permissions().mode() & 0o777;
    record.insert(String::from("mode"), Value::from(mode));
    let content: String = fs::read_to_string(full.as_path()).unwrap_or_default();
    record.insert(String::from("content"), Value::String(content));
    return Value::Object(record);
}

/// Build a JSON object from field pairs.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// Object.fromEntries(pairs);
/// ```
pub fn object_of(pairs: Vec<(&str, Value)>) -> Value {
    // Insert every field into a fresh map.
    // Why: Outcomes are compared as JSON objects.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return Object.fromEntries(pairs);
    // ```
    let mut map: Map<String, Value> = Map::new();
    for (key, value) in pairs {
        map.insert(key.to_owned(), value);
    }
    return Value::Object(map);
}

/// Build the JSON error object of one refusal.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// ({ name: refusal.name, message: refusal.message });
/// ```
pub fn error_object(refusal: &GuestScriptRefusal) -> Value {
    // Copy the class name and sentence.
    // Why: Fixture comparisons match the TypeScript error class and message.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return { name: refusal.name, message: refusal.message };
    // ```
    return object_of(vec![
        ("name", Value::from(refusal.name())),
        ("message", Value::from(refusal.message())),
    ]);
}

/// Build the JSON outcome of a void result.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// result.ok ? { ok: true } : { ok: false, error: { name, message } };
/// ```
pub fn void_outcome(result: &Result<(), GuestScriptRefusal>) -> Value {
    // Map success and refusal onto the captured outcome shape.
    // Why: Every fixture compares this one shape.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return result.ok ? { ok: true } : { ok: false, error: refusalOf(result) };
    // ```
    return match result {
        Ok(()) => object_of(vec![("ok", Value::Bool(true))]),
        Err(refusal) => object_of(vec![
            ("ok", Value::Bool(false)),
            ("error", error_object(refusal)),
        ]),
    };
}

/// Build the JSON outcome of a string result.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// result.ok ? { ok: true, value } : { ok: false, error };
/// ```
pub fn string_outcome(result: &Result<String, GuestScriptRefusal>) -> Value {
    // Map success text and refusal onto the captured outcome shape.
    // Why: Script and completion fixtures compare returned text or refusal.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return result.ok ? { ok: true, value: result.value } : { ok: false, error: refusal };
    // ```
    return match result {
        Ok(value) => object_of(vec![
            ("ok", Value::Bool(true)),
            ("value", Value::String(value.clone())),
        ]),
        Err(refusal) => object_of(vec![
            ("ok", Value::Bool(false)),
            ("error", error_object(refusal)),
        ]),
    };
}

/// Build the JSON outcome of an integer result.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// result.ok ? { ok: true, value } : { ok: false, error };
/// ```
pub fn status_outcome(result: &Result<i32, GuestScriptRefusal>) -> Value {
    // Map a returned status and refusal onto the captured outcome shape.
    // Why: Step executor fixtures compare statuses and refusals.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return result.ok ? { ok: true, value: result.value } : { ok: false, error: refusal };
    // ```
    return match result {
        Ok(status) => object_of(vec![
            ("ok", Value::Bool(true)),
            ("value", Value::from(*status)),
        ]),
        Err(refusal) => object_of(vec![
            ("ok", Value::Bool(false)),
            ("error", error_object(refusal)),
        ]),
    };
}

/// Check whether one process number is gone under a bounded deadline.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// try { process.kill(pid, 0); return false; } catch { return true; }
/// ```
pub fn process_is_gone(pid: u32) -> bool {
    // Poll the process number until kill(0) reports no such process.
    // Why: A group killed by SIGKILL is reaped a moment after its driver ends.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // while (alive && Date.now() < deadline) await sleep(20);
    // return !alive;
    // ```
    let deadline: Instant = Instant::now() + Duration::from_secs(10);
    let Some(raw_pid) = i32::try_from(pid).ok() else {
        return true;
    };
    let Some(process_id) = Pid::from_raw(raw_pid) else {
        return true;
    };
    while Instant::now() < deadline {
        match test_kill_process(process_id) {
            Ok(()) => {}
            Err(_gone) => return true,
        }
        std::thread::sleep(Duration::from_millis(20));
    }
    return false;
}

/// Materialize one fixture answer list with its case placeholders.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// answers.map((answer) => materialize(answer, caseDir));
/// ```
pub fn materialized_answers(
    answers: &Value,
    case_dir: &Path,
) -> Value {
    // Replace the case placeholder in every answer field.
    // Why: Scripted paths such as the written process number are real paths.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return materialize(answers, caseDir);
    // ```
    return materialize(answers, case_dir);
}
