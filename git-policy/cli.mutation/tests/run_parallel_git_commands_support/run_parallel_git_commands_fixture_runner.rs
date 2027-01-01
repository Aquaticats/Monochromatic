//! What:
//!  Fixture materialization,
//!  closed fake `PATH` setup and observation for the parallel Git worker cases.
//! Why:
//!  Every captured TypeScript case runs against the compiled Rust executable with native inert stand-ins only.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // materialize(case.input); runBinary(args, env); normalize(root, output);
//! ```

/// Import the parsed JSON value and object types.
use serde_json::Value;
/// Import file creation,
/// symlink and reading calls.
use std::fs;
/// Import the Unix symlink call that places the native stand-in under each role name.
use std::os::unix::fs::symlink;
/// Import borrowed and owned path types.
use std::path::{
    Path,
    PathBuf,
};
/// Import the child process builder.
use std::process::Command;
/// Import the disposable directory builder.
use tempfile::{
    Builder,
    TempDir,
};

/// What:
///  Load the committed parallel Git worker cases document.
/// Why:
///  The captured TypeScript corpus is the oracle replayed by the executable test.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// JSON.parse(await readFile(casesPath, 'utf8'))
/// ```
pub fn load_fixture() -> Value {
    let text: &str = include_str!("../../fixtures/run-parallel-git-commands/cases.json");
    return serde_json::from_str(text).expect("the parallel fixture cases are JSON");
}

/// What:
///  Create one disposable case folder below the package target directory.
/// Why:
///  Tests never use the system temporary folder or shared fixture paths.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// mkdtemp(join(packageRoot, 'target/run-parallel-git-commands-tests/...'))
/// ```
pub fn scratch(prefix: &str) -> TempDir {
    let base: PathBuf = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("target")
        .join("run-parallel-git-commands-tests");
    fs::create_dir_all(base.as_path()).expect("the fixture scratch parent exists");
    return Builder::new()
        .prefix(prefix)
        .tempdir_in(base.as_path())
        .expect("the case scratch folder is created");
}

/// What:
///  Return the canonical repository checkout path.
/// Why:
///  Paths in captured call arguments normalize the checkout root to `<repo>`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// resolve(crateRoot, '../../..')
/// ```
pub fn repository_root() -> PathBuf {
    let joined: PathBuf = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("..")
        .join("..")
        .join("..");
    return fs::canonicalize(joined.as_path()).expect("the repository root is canonical");
}

/// What:
///  Read a string array field from one fixture value.
/// Why:
///  Arguments and observed directory names keep their captured order.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// value.map((entry) => String(entry))
/// ```
pub fn string_array(value: &Value) -> Vec<String> {
    let entries: &Vec<Value> = value.as_array().expect("fixture value is a string array");
    let mut texts: Vec<String> = Vec::with_capacity(entries.len());
    for entry in entries {
        texts.push(String::from(
            entry.as_str().expect("fixture array entry is text"),
        ));
    }
    return texts;
}

/// What:
///  Read a JSON object of string values into pairs.
/// Why:
///  Case-specific environment additions are injected without reading process state.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// Object.entries(record).map(([name, value]) => [name, String(value)])
/// ```
pub fn string_pairs(value: &Value) -> Vec<(String, String)> {
    let object = value.as_object().expect("fixture environment is an object");
    let mut pairs: Vec<(String, String)> = Vec::new();
    for (name, entry) in object {
        pairs.push((
            String::from(name.as_str()),
            String::from(entry.as_str().expect("fixture environment value is text")),
        ));
    }
    return pairs;
}

/// What:
///  Replace the documented path placeholders with one case's actual folders.
/// Why:
///  Materialized inputs and arguments use the same placeholders the capture normalized.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// text.split('<root>').join(root).split('<repo>').join(repo)
/// ```
pub fn expand_placeholders(
    text: &str,
    root_text: &str,
    repo_text: &str,
) -> String {
    return text
        .replace("<root>", root_text)
        .replace("<repo>", repo_text);
}

/// What:
///  Materialize directories,
///  files,
///  inert role links,
///  stand-in configuration and image registry for one case.
/// Why:
///  The compiled executable sees exactly the closed fake `PATH` and fixture state of the TypeScript capture.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// writeStandIns(root); writeConfig(root); writeImages(root); writeInputFiles(root);
/// ```
pub fn materialize_case(
    root: &Path,
    input: &Value,
) {
    let folders: [&str; 5] = ["work", "home", "runtime", "fake-bin", "fake-state"];
    for folder in folders {
        fs::create_dir_all(root.join(folder)).expect("the fixture folder is created");
    }
    let stand_in: &str = env!("CARGO_BIN_EXE_run_parallel_git_commands_inert_program");
    let roles: [&str; 3] = ["podman", "systemd-run", "systemctl"];
    for role in roles {
        symlink(stand_in, root.join("fake-bin").join(role)).expect("the inert role link is made");
    }
    let config_text: String =
        serde_json::to_string(&input["standIns"]).expect("stand-in config serializes");
    fs::write(
        root.join("fake-state").join("config.json"),
        config_text.as_bytes(),
    )
    .expect("the stand-in config is written");
    let images_text: String =
        serde_json::to_string(&input["images"]).expect("image registry serializes");
    fs::write(
        root.join("fake-state").join("images.json"),
        images_text.as_bytes(),
    )
    .expect("the image registry is written");
    fs::write(root.join("fake-state").join("calls.jsonl"), b"")
        .expect("the empty call log is written");
    let files = input["files"]
        .as_object()
        .expect("fixture input files are an object");
    for (relative, entry) in files {
        let target: PathBuf = root.join(relative.as_str());
        if let Some(parent) = target.parent() {
            fs::create_dir_all(parent).expect("the fixture file parent is created");
        }
        let text: &str = entry.as_str().expect("fixture file text is text");
        fs::write(target.as_path(), text.as_bytes()).expect("the fixture file is written");
    }
}

/// What:
///  Normalize the generated launch token in one string.
/// Why:
///  The control unit name carries a random 32 hex token the capture replaced with `<launch-token>`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// text.replace(/(-planted-[0-9a-f]{12}-)[0-9a-f]{32}/g, '$1<launch-token>')
/// ```
pub fn normalize_launch_token(text: &str) -> String {
    let bytes: &[u8] = text.as_bytes();
    let marker: &str = "-planted-";
    let mut output: String = String::new();
    let mut copied: usize = 0;
    let mut search: usize = 0;
    while let Some(relative) = text[search..].find(marker) {
        let marker_at: usize = search + relative;
        let image_hex_start: usize = marker_at + marker.len();
        let separator: usize = image_hex_start + 12;
        let token_start: usize = separator + 1;
        let token_end: usize = token_start + 32;
        let mut shape_matches: bool = token_end <= bytes.len() && bytes[separator] == b'-';
        if shape_matches {
            for byte in bytes.iter().take(separator).skip(image_hex_start) {
                if !byte.is_ascii_hexdigit() {
                    shape_matches = false;
                    break;
                }
            }
        }
        if shape_matches {
            for byte in bytes.iter().take(token_end).skip(token_start) {
                if !byte.is_ascii_hexdigit() {
                    shape_matches = false;
                    break;
                }
            }
        }
        if shape_matches {
            output.push_str(&text[copied..token_start]);
            output.push_str("<launch-token>");
            copied = token_end;
            search = token_end;
        } else {
            search = image_hex_start;
        }
    }
    output.push_str(&text[copied..]);
    return output;
}

/// What:
///  Normalize every string inside one JSON value.
/// Why:
///  Call records carry paths and unit tokens that normalize exactly as stdout does.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// recursively replace normalizeText in every string value and key
/// ```
pub fn normalize_value(
    value: &Value,
    root_text: &str,
    repo_text: &str,
) -> Value {
    return match value {
        Value::String(text) => Value::String(normalize_text(text.as_str(), root_text, repo_text)),
        Value::Array(entries) => {
            let mut normalized: Vec<Value> = Vec::with_capacity(entries.len());
            for entry in entries {
                normalized.push(normalize_value(entry, root_text, repo_text));
            }
            Value::Array(normalized)
        }
        Value::Object(entries) => {
            let mut normalized: serde_json::Map<String, Value> = serde_json::Map::new();
            for (name, entry) in entries {
                normalized.insert(
                    normalize_text(name.as_str(), root_text, repo_text),
                    normalize_value(entry, root_text, repo_text),
                );
            }
            Value::Object(normalized)
        }
        _other => value.clone(),
    };
}

/// What:
///  Normalize one output or call text with root,
///  repository and launch-token replacements.
/// Why:
///  Only the documented capture replacements are applied before comparison.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// text.split(root).join('<root>').split(repo).join('<repo>')
/// ```
pub fn normalize_text(
    text: &str,
    root_text: &str,
    repo_text: &str,
) -> String {
    let root_replaced: String = text.replace(root_text, "<root>");
    let repo_replaced: String = root_replaced.replace(repo_text, "<repo>");
    return normalize_launch_token(repo_replaced.as_str());
}

/// What:
///  Adjust one actual systemctl call for the shared Rust inspector flag.
/// Why:
///  The shared inspector passes `--no-ask-password` after `--user` while the captured TypeScript call did not.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// call.args = call.args.filter((word) => word !== '--no-ask-password')
/// ```
pub fn normalize_shared_inspector_call(value: Value) -> Value {
    let mut changed: Value = value;
    let is_systemctl: bool = changed["program"].as_str() == Some("systemctl");
    if !is_systemctl {
        return changed;
    }
    let arguments: &mut Vec<Value> = match changed["args"].as_array_mut() {
        Some(found) => found,
        None => return changed,
    };
    assert_eq!(
        arguments.first().and_then(Value::as_str),
        Some("--user"),
        "shared systemctl call starts with --user"
    );
    assert_eq!(
        arguments.get(1).and_then(Value::as_str),
        Some("--no-ask-password"),
        "shared systemctl call adds --no-ask-password after --user"
    );
    arguments.remove(1);
    return changed;
}

/// What:
///  Run one materialized case through the compiled Rust executable.
/// Why:
///  The product process sees a closed fake `PATH` and only the documented environment.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// spawn(binary, args, { cwd: root/work, env: { PATH: root/fake-bin, ... } })
/// ```
pub fn run_case(
    root: &Path,
    root_text: &str,
    repo_text: &str,
    input: &Value,
) -> std::process::Output {
    let mut arguments: Vec<String> = Vec::new();
    for argument in string_array(&input["args"]) {
        arguments.push(expand_placeholders(argument.as_str(), root_text, repo_text));
    }
    let fake_bin: String = expand_placeholders("<root>/fake-bin", root_text, repo_text);
    let home: String = expand_placeholders("<root>/home", root_text, repo_text);
    let runtime_directory: String = expand_placeholders("<root>/runtime", root_text, repo_text);
    let fake_directory: String = expand_placeholders("<root>/fake-state", root_text, repo_text);
    let mut command: Command = Command::new(env!("CARGO_BIN_EXE_launch_git_workers"));
    command.current_dir(root.join("work"));
    command.env_clear();
    command.env("PATH", fake_bin);
    command.env("HOME", home);
    command.env("XDG_RUNTIME_DIR", runtime_directory);
    command.env("FAKE_DIR", fake_directory);
    for (name, value) in string_pairs(&input["environment"]) {
        command.env(
            name,
            expand_placeholders(value.as_str(), root_text, repo_text),
        );
    }
    command.args(arguments);
    return command
        .output()
        .expect("the launch_git_workers executable starts");
}
