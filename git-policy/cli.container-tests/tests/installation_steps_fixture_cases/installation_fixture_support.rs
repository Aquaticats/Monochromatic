//! What:
//!  Shared reading of the committed installation-step fixture documents.
//! Why:
//!  Every replay test reads one JSON file,
//!  its cases and expected values through the same helpers.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! function loadFixture(name: string): unknown { return JSON.parse(readFileSync(name, 'utf8')); }
//! ```

/// Import the JSON value tree for fixture documents.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Value = unknown;
/// ```
use serde_json::Value;
/// Import `Path` and `PathBuf` for fixture and disposable-root paths.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { join } from 'node:path';
/// ```
use std::os::unix::fs::PermissionsExt;
use std::path::{
    Path,
    PathBuf,
};

/// What:
///  `load_fixture` parses one committed fixture file under `fixtures/installation-steps`.
/// Why:
///  The captured TypeScript outputs are the durable oracle for the Rust port.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function loadFixture(name: string): Value {
///   return JSON.parse(readFileSync(join(fixtureRoot(), name), 'utf8'));
/// }
/// ```
pub fn load_fixture(name: &str) -> Value {
    // What:
    //  `path` joins the crate manifest directory, the fixture folder and the file name.
    // Why:
    //  Nextest may run from another directory, so the fixture location is crate-relative.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const path = join(manifestDir, 'fixtures/installation-steps', name);
    // ```
    let path: PathBuf = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("fixtures")
        .join("installation-steps")
        .join(name);
    // What:
    //  `text` is the fixture file's owned UTF-8 text.
    // Why:
    //  JSON parsing reads the committed bytes.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const text = readFileSync(path, 'utf8');
    // ```
    let text: String = std::fs::read_to_string(path.as_path()).expect("fixture file is readable");
    // What:
    //  `serde_json::from_str` parses the text into a `Value` or an error.
    // Why:
    //  A malformed fixture must fail the test at once.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return JSON.parse(text);
    // ```
    return serde_json::from_str(text.as_str()).expect("fixture file is valid JSON");
}

/// What:
///  `cases` returns the fixture's `cases` array.
/// Why:
///  Every fixture stores one captured case per input and expected result.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function cases(fixture: Value): Value[] { return fixture.cases; }
/// ```
pub fn cases(fixture: &Value) -> &[Value] {
    // What:
    //  `Some(array)` extracts the JSON array reference from the optional lookup.
    // Why:
    //  The tests iterate each captured case.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const array = fixture.cases;
    // ```
    let Some(array) = fixture.get("cases").and_then(Value::as_array) else {
        panic!("fixture holds a cases array");
    };
    // What: `.as_slice()` borrows the vector's elements as a slice.
    // Why:
    //  Iteration only reads the captured cases.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return array;
    // ```
    return array.as_slice();
}

/// What:
///  `case_name` returns a captured case's stable name.
/// Why:
///  Assertion messages name which captured case failed.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function caseName(item: Value): string { return item.name; }
/// ```
pub fn case_name(item: &Value) -> &str {
    // What: `as_str()` borrows a JSON string value.
    // Why:
    //  The fixture name identifies one case in failure output.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return item.name;
    // ```
    return item
        .get("name")
        .and_then(Value::as_str)
        .expect("fixture case has a string name");
}

/// What:
///  `operation` returns a captured case's operation name.
/// Why:
///  Each test selects only the cases belonging to the function it exercises.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function operation(item: Value): string { return item.operation; }
/// ```
pub fn operation(item: &Value) -> &str {
    // What: `as_str()` borrows the operation string.
    // Why:
    //  Dispatch compares operation names without allocation.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return item.operation;
    // ```
    return item
        .get("operation")
        .and_then(Value::as_str)
        .expect("fixture case has a string operation");
}

/// What:
///  `case_input` borrows a captured case's `input` member.
/// Why:
///  Operation inputs vary by function and are read as JSON values.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function inputOf(item: Value): Value { return item.input; }
/// ```
pub fn case_input(item: &Value) -> &Value {
    // What: `Some(input)` extracts the case's input member.
    // Why:
    //  Every captured case names its function input.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const input = item.input;
    // ```
    let Some(input) = item.get("input") else {
        panic!("fixture case {} holds an input", case_name(item));
    };
    // What: Return the borrowed JSON input member.
    // Why:
    //  Callers read typed fields from it.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return input;
    // ```
    return input;
}

/// What:
///  `expected` borrows a captured case's `expected` member.
/// Why:
///  Each case records either a success value or a refusal name and message.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function expectedOf(item: Value): Value { return item.expected; }
/// ```
pub fn expected(item: &Value) -> &Value {
    // What: `Some(value)` extracts the expected member.
    // Why:
    //  Every captured case records its oracle.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const expected = item.expected;
    // ```
    let Some(value) = item.get("expected") else {
        panic!("fixture case {} holds an expected member", case_name(item));
    };
    // What: Return the borrowed expected member.
    // Why:
    //  Tests compare actual results against it.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return value;
    // ```
    return value;
}

/// What:
///  `expected_value` borrows a success case's recorded `value`.
/// Why:
///  Successful results are compared against one JSON value.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function expectedValue(item: Value): Value { return item.expected.value; }
/// ```
pub fn expected_value<'a>(item: &'a Value) -> &'a Value {
    // What: `Some(value)` extracts the expected success value.
    // Why:
    //  A case without one is rejected, not silently matched.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const value = item.expected.value;
    // ```
    let Some(value) = expected(item).get("value") else {
        panic!("fixture case {} expects a value", case_name(item));
    };
    // What: Return the borrowed success value.
    // Why:
    //  The comparison reads it directly.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return value;
    // ```
    return value;
}

/// What:
///  `expected_error` borrows a rejected case's recorded name and message.
/// Why:
///  Rejected inputs must match both the refusal class and the captured sentence.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function expectedError(item: Value): { name: string; message: string }
/// ```
pub fn expected_error<'a>(item: &'a Value) -> (&'a str, &'a str) {
    // What: `Some(error_object)` extracts the expected refusal object.
    // Why:
    //  Every refusal case records one.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const errorObject = item.expected.error;
    // ```
    let Some(error_object) = expected(item).get("error") else {
        panic!("fixture case {} expects an error", case_name(item));
    };
    // What: `name` borrows the recorded refusal class name.
    // Why:
    //  Captured rejections name `NativeGateError`.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const name = errorObject.name;
    // ```
    let name: &str = error_object
        .get("name")
        .and_then(Value::as_str)
        .expect("expected error has a string name");
    // What: `message` borrows the recorded refusal sentence.
    // Why:
    //  The port must reproduce the sentence before any documented normalization.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const message = errorObject.message;
    // ```
    let message: &str = error_object
        .get("message")
        .and_then(Value::as_str)
        .expect("expected error has a string message");
    // What: Return the borrowed name and message pair.
    // Why:
    //  Callers compare both against the produced error.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return [name, message];
    // ```
    return (name, message);
}

/// What:
///  `disposable_fixture_parent` creates and returns the per-account scratch parent for fixtures.
/// Why:
///  `ATH` places scratch under `${HOME}/temp/agent`,
///  and these fixtures need a root outside any Git repository so Git reports
///  "not a git repository" for the plain folder instead of finding the monorepo above it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function fixtureParent(): string {
///   const parent = join(homedir(), 'temp', 'agent');
///   mkdirSync(parent, { recursive: true, mode: 0o700 });
///   return parent;
/// }
/// ```
pub fn disposable_fixture_parent() -> PathBuf {
    // What: `home` reads the current account's home directory.
    // Why:
    //  Scratch belongs under this account's home rather than the repository tree.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const home = os.homedir();
    // ```
    let home: PathBuf = match std::env::var_os("HOME") {
        Some(value) => PathBuf::from(value),
        None => panic!("HOME names the account home for fixture scratch"),
    };
    // What: `parent` joins the home folder with `temp` and `agent`.
    // Why:
    //  Every fixture scratch belongs under this one folder.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const parent = join(home, 'temp', 'agent');
    // ```
    let parent: PathBuf = home.join("temp").join("agent");
    // What: `create_dir_all` makes the parent folder when it is absent.
    // Why:
    //  `tempfile::tempdir_in` requires its parent to exist.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // mkdirSync(parent, { recursive: true });
    // ```
    std::fs::create_dir_all(parent.as_path()).expect("fixture scratch parent is created");
    // What: `permissions` stores owner-only access bits for the scratch parent.
    // Why:
    //  The rule asks for mode `0700` on the scratch folder.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // chmodSync(parent, 0o700);
    // ```
    let permissions: std::fs::Permissions = std::fs::Permissions::from_mode(0o700);
    // What: `set_permissions` applies owner-only mode to the scratch parent.
    // Why:
    //  Other accounts cannot read fixture files.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // fs.chmodSync(parent, permissions);
    // ```
    std::fs::set_permissions(parent.as_path(), permissions)
        .expect("fixture scratch parent is private");
    // What: Return the scratch parent path.
    // Why:
    //  Each test creates a uniquely named disposable child inside it.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return parent;
    // ```
    return parent;
}

/// What:
///  `string_field` borrows one named string field of a JSON object.
/// Why:
///  Captured inputs name their fields with strings and tests read them without cloning.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function stringField(object: Value, name: string): string { return object[name]; }
/// ```
pub fn string_field<'a>(
    object: &'a Value,
    name: &str,
) -> &'a str {
    // What: `Some(text)` extracts the named string field.
    // Why:
    //  A missing or non-string captured field must fail the test loudly.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const text = object[name];
    // ```
    let Some(text) = object.get(name).and_then(Value::as_str) else {
        panic!("fixture field {name} is a string");
    };
    // What: Return the borrowed field text.
    // Why:
    //  The caller passes it to the ported function.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return text;
    // ```
    return text;
}
