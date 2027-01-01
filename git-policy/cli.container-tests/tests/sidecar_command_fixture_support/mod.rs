//! Shared disposable fixture preparation for the sidecar command tests.

use serde_json::Value;
use std::collections::BTreeMap;
use std::os::unix::fs::symlink;
use std::path::Path;
use std::path::PathBuf;

fn fixture_root() -> PathBuf {
    return Path::new(env!("CARGO_MANIFEST_DIR")).join("fixtures/check-sidecar-programs");
}

pub fn read_fixture_json(name: &str) -> Value {
    let bytes: Vec<u8> =
        std::fs::read(fixture_root().join(name)).expect("fixture file is readable");
    return serde_json::from_slice(&bytes).expect("fixture file is valid JSON");
}

fn copy_fixture_tree(
    source: &Path,
    target: &Path,
) {
    std::fs::create_dir_all(target).expect("fixture target directory exists");
    let entries = std::fs::read_dir(source).expect("fixture source directory is readable");
    for entry_result in entries {
        let entry = entry_result.expect("fixture entry is readable");
        let name: String = entry.file_name().to_string_lossy().into_owned();
        let source_path: PathBuf = entry.path();
        if entry.file_type().expect("entry type is readable").is_dir() {
            copy_fixture_tree(source_path.as_path(), target.join(&name).as_path());
            continue;
        }
        let Some(stripped) = name.strip_suffix(".fixture") else {
            panic!("committed fixture file {name} carries the .fixture suffix");
        };
        std::fs::copy(source_path.as_path(), target.join(stripped))
            .expect("fixture file is copied");
    }
}

pub struct PreparedFixture {
    pub _temp: tempfile::TempDir,
    pub root: PathBuf,
    pub standin_path: PathBuf,
    pub record_dir: PathBuf,
}

pub fn prepare_fixture(
    tree: &str,
    plan: &Value,
) -> PreparedFixture {
    let target: PathBuf = Path::new(env!("CARGO_MANIFEST_DIR")).join("target");
    std::fs::create_dir_all(target.as_path()).expect("target folder exists");
    let temp = tempfile::tempdir_in(target.as_path()).expect("scratch folder is created");
    let root: PathBuf = temp.path().to_path_buf();
    copy_fixture_tree(
        fixture_root().join("crates").join(tree).as_path(),
        root.join("package/git-policy").as_path(),
    );
    let standin_directory: PathBuf = root.join("standin-bin");
    std::fs::create_dir_all(standin_directory.as_path()).expect("stand-in directory exists");
    let standin_path: PathBuf = standin_directory.join("cargo");
    symlink(
        env!("CARGO_BIN_EXE_sidecar_command_cargo_stand_in"),
        standin_path.as_path(),
    )
    .expect("stand-in cargo link exists");
    let plan_path: PathBuf = standin_directory.join("plan.json");
    let plan_bytes: Vec<u8> = serde_json::to_vec(plan).expect("plan serializes");
    std::fs::write(plan_path.as_path(), plan_bytes).expect("plan file is written");
    let record_dir: PathBuf = standin_directory.join("record");
    std::fs::create_dir_all(record_dir.as_path()).expect("record directory exists");
    let empty_bin: PathBuf = root.join("empty-bin");
    std::fs::create_dir_all(empty_bin.as_path()).expect("empty bin directory exists");
    return PreparedFixture {
        _temp: temp,
        root,
        standin_path,
        record_dir,
    };
}

pub fn normalized_roots(root: &Path) -> Vec<String> {
    let raw: String = root.to_string_lossy().into_owned();
    let canonical: String = std::fs::canonicalize(root)
        .expect("fixture root is readable")
        .to_string_lossy()
        .into_owned();
    let mut roots: Vec<String> = vec![raw, canonical];
    roots.sort_by(|left, right| -> std::cmp::Ordering {
        return right.len().cmp(&left.len());
    });
    roots.dedup();
    return roots;
}

pub fn normalize_text(
    text: &str,
    roots: &[String],
) -> String {
    let mut normalized: String = text.to_string();
    for root in roots {
        normalized = normalized.replace(root.as_str(), "<fixture>");
    }
    return normalized;
}

pub fn read_invocations(
    record_dir: &Path,
    roots: &[String],
) -> Value {
    let mut invocations: BTreeMap<String, Value> = BTreeMap::new();
    let entries = std::fs::read_dir(record_dir).expect("record directory is readable");
    for entry_result in entries {
        let entry = entry_result.expect("record entry is readable");
        let name: String = entry.file_name().to_string_lossy().into_owned();
        if !name.ends_with(".json") {
            continue;
        }
        let bytes: Vec<u8> = std::fs::read(entry.path()).expect("invocation record is readable");
        let record: Value = serde_json::from_slice(&bytes).expect("invocation record is JSON");
        let cwd: &str = record
            .get("cwd")
            .and_then(Value::as_str)
            .expect("invocation cwd");
        let key: String = Path::new(cwd)
            .file_name()
            .expect("invocation cwd has a base name")
            .to_string_lossy()
            .into_owned();
        let normalized_cwd: Value = Value::from(normalize_text(cwd, roots));
        let args: &Vec<Value> = record
            .get("args")
            .and_then(Value::as_array)
            .expect("invocation args");
        let mut normalized_args: Vec<Value> = Vec::new();
        for arg in args {
            let text: &str = arg.as_str().expect("invocation argument is a string");
            normalized_args.push(Value::from(normalize_text(text, roots)));
        }
        let mut entry_object: BTreeMap<String, Value> = BTreeMap::new();
        entry_object.insert("cwd".to_string(), normalized_cwd);
        entry_object.insert("args".to_string(), Value::Array(normalized_args));
        invocations.insert(key, Value::Object(entry_object.into_iter().collect()));
    }
    return Value::Object(invocations.into_iter().collect());
}
