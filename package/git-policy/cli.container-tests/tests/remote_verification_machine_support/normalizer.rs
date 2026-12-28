//! Materializing inputs and normalizing outputs against the committed corpus.

use std::fs;
use std::path::{
    Path,
    PathBuf,
};

use serde_json::{
    Map,
    Value,
};

/// Replace the disposable and fixed capture values with their placeholders.
pub struct Normalizer {
    replacements: Vec<(String, String)>,
}

impl Normalizer {
    pub fn new(
        case_dir: &Path,
        snapshot_root: &Path,
        token: Option<&str>,
    ) -> Self {
        let mut replacements: Vec<(String, String)> = vec![
            (
                snapshot_root.to_string_lossy().into_owned(),
                String::from("<snapshotRoot>"),
            ),
            (
                case_dir.to_string_lossy().into_owned(),
                String::from("<case>"),
            ),
            (
                crate::corpus::repository_root()
                    .to_string_lossy()
                    .into_owned(),
                String::from("<root>"),
            ),
            // The daily toolchain update moves this release, so no recording may hold one of its own.
            (
                crate::corpus::rust_release_of_the_repository_lock(),
                String::from("<lockedRust>"),
            ),
        ];
        // The daily toolchain update moves these locked tools too,
        // so the replay masks the values this checkout's lock pins and keeps a wrong script value visible.
        let pins = git_policy_cli_container_tests::remote_prepare_machine_pins::repository_rented_machine_pins()
            .expect("the repository lock records the rented machine tools");
        replacements.extend([
            (pins.nextest, String::from("<lockedNextestRelease>")),
            (pins.pnpm.release, String::from("<lockedPnpmRelease>")),
            (pins.pnpm.tarball_sha256, String::from("<lockedPnpmSha256>")),
            (pins.node.release, String::from("<lockedNodeRelease>")),
            (pins.node.tarball_sha256, String::from("<lockedNodeSha256>")),
            (pins.lint.release, String::from("<lockedLintRelease>")),
            (pins.lint.tarball_sha256, String::from("<lockedLintSha256>")),
            (pins.pants.release, String::from("<lockedPantsRelease>")),
            (
                pins.pants.tarball_sha256,
                String::from("<lockedPantsSha256>"),
            ),
            (pins.pwsh.release, String::from("<lockedPwshRelease>")),
            (
                pins.pwsh.tarball_sha256,
                String::from("<lockedPwshSha256>"),
            ),
        ]);
        if let Some(value) = token {
            replacements.push((value.to_owned(), String::from("<callToken>")));
        }
        return Self {
            replacements,
        };
    }

    pub fn text(
        &self,
        original: &str,
    ) -> String {
        let mut value: String = original.to_owned();
        for (from, to) in &self.replacements {
            value = value.replace(from.as_str(), to.as_str());
        }
        return value;
    }

    pub fn value(
        &self,
        original: &Value,
    ) -> Value {
        return match original {
            Value::String(text) => Value::String(self.text(text.as_str())),
            Value::Array(items) => {
                Value::Array(items.iter().map(|item| return self.value(item)).collect())
            }
            Value::Object(members) => {
                let mut map: Map<String, Value> = Map::new();
                for (key, item) in members {
                    map.insert(key.clone(), self.value(item));
                }
                Value::Object(map)
            }
            _ => original.clone(),
        };
    }
}

/// Materialize the placeholders in one case input.
pub fn materialize_input(
    input: &Value,
    case_dir: &str,
    snapshot_root: &str,
    token: &str,
) -> Value {
    let mut value: String = input.to_string();
    value = value.replace("<case>", case_dir);
    value = value.replace("<snapshotRoot>", snapshot_root);
    value = value.replace("<callToken>", token);
    value = value.replace(
        "<root>",
        crate::corpus::repository_root().to_string_lossy().as_ref(),
    );
    return serde_json::from_str(value.as_str()).expect("materialized input is JSON");
}

/// Read the stand-in calls recorded by one case.
pub fn read_calls(
    case_dir: &Path,
    normalizer: &Normalizer,
) -> Value {
    let path: PathBuf = case_dir.join("standin-calls.jsonl");
    let mut calls: Vec<Value> = Vec::new();
    if let Ok(content) = fs::read_to_string(path.as_path()) {
        for line in content.split('\n') {
            if line.is_empty() {
                continue;
            }
            let parsed: Value = serde_json::from_str(line).expect("recorded call is JSON");
            calls.push(normalizer.value(&parsed));
        }
    }
    return Value::Array(calls);
}

/// Read the random preparation token a case wrote into its log names.
pub fn prepare_token_of(logs: &Path) -> Option<String> {
    let entries = fs::read_dir(logs).ok()?;
    for entry in entries {
        let name: String = entry.ok()?.file_name().to_string_lossy().into_owned();
        let Some(rest) = name.strip_prefix("rented-prepare-") else {
            continue;
        };
        let Some(end) = rest.find(".log") else {
            continue;
        };
        return Some(rest[..end].to_owned());
    }
    return None;
}

/// Read the files left in one case's log folder.
pub fn read_files(
    logs: &Path,
    normalizer: &Normalizer,
) -> Value {
    let mut names: Vec<String> = Vec::new();
    if let Ok(entries) = fs::read_dir(logs) {
        for entry in entries {
            names.push(
                entry
                    .expect("log entry reads")
                    .file_name()
                    .to_string_lossy()
                    .into_owned(),
            );
        }
    }
    names.sort();
    let mut files: Vec<Value> = Vec::new();
    for name in names {
        let path: PathBuf = logs.join(name.as_str());
        let metadata = fs::metadata(path.as_path()).expect("log metadata reads");
        let mode: u32 = std::os::unix::fs::PermissionsExt::mode(&metadata.permissions()) & 0o777;
        let body: String = if metadata.is_file() {
            fs::read_to_string(path.as_path()).unwrap_or_default()
        } else {
            String::new()
        };
        files.push(crate::json_object::object_value(vec![
            ("name", Value::String(normalizer.text(name.as_str()))),
            ("mode", Value::from(u64::from(mode))),
            ("text", Value::String(normalizer.text(body.as_str()))),
        ]));
    }
    return Value::Array(files);
}
