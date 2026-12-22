//! What:
//!  Shared disposable case builders,
//!  path normalizers and stand-in call readers for the managed-Git-lock driver
//!  tests.
//! Why:
//!  Both the captured corpus test and the CLI caller tests build the same
//!  isolated case layout and compare normalized records without Node or shell
//!  programs.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const calls = readFileSync(join(caseDir, 'standin-calls.jsonl'), 'utf8');
//! ```

/// What:
///  The filesystem calls that build case folders,
///  stand-in links and read recorded calls.
///  They take borrowed paths (sibling owned `String` paths would lose
///  platform handling).
/// Why:
///  Every case has isolated home,
///  runtime,
///  temporary,
///  stand-in and provider-record folders.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { mkdirSync, writeFileSync, symlinkSync, readFileSync } from 'node:fs';
/// ```
use std::fs;
use std::os::unix::fs::{
    PermissionsExt,
    symlink,
};
/// What:
///  The borrowed and owned path types for fixture folders.
///  `Path` reads a path and `PathBuf` owns a joined path (sibling `String`
///  would lose path handling).
/// Why:
///  The fixture root,
///  fake package root and case directories are paths.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { join, resolve } from 'node:path';
/// ```
use std::path::{
    Path,
    PathBuf,
};

/// What:
///  The JSON value and map types for fixture records and call lines.
///  `Value` reads the captured JSON and `Map` builds normalized call objects
///  (sibling serde structs would need a mirrored type per fixture shape).
/// Why:
///  The captured corpus is JSON and each test compares JSON values.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// JSON.parse(readFileSync(path, 'utf8'));
/// ```
use serde_json::{
    Map,
    Value,
};

/// Replace the case and fake repository placeholders in an input text.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// text.split('<case>').join(caseDir).split('<repo>').join(repoRoot);
/// ```
pub fn materialize_text(
    text: &str,
    case_dir: &Path,
    fake_repo_root: &Path,
) -> String {
    let case_text: &str = case_dir.to_str().expect("case path is UTF-8");
    let repo_text: &str = fake_repo_root.to_str().expect("repository path is UTF-8");
    return text
        .replace("<case>", case_text)
        .replace("<repo>", repo_text);
}

/// Replace real and disposable paths with the captured placeholders.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// value.split(caseDir).join('<case>').split(repoRoot).join('<repo>');
/// ```
pub fn normalize_text(
    text: &str,
    case_dir: &Path,
    fake_repo_root: &Path,
    real_worktree_root: &Path,
) -> String {
    let case_text: &str = case_dir.to_str().expect("case path is UTF-8");
    let fake_text: &str = fake_repo_root.to_str().expect("fake repository path is UTF-8");
    let real_text: &str = real_worktree_root
        .to_str()
        .expect("worktree path is UTF-8");
    return text
        .replace(case_text, "<case>")
        .replace(fake_text, "<repo>")
        .replace(real_text, "<repo>");
}

/// The workspace root four levels above this sidecar crate.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// resolve(import.meta.dirname, '../../../..');
/// ```
pub fn repository_worktree_root() -> PathBuf {
    let manifest: &Path = Path::new(env!("CARGO_MANIFEST_DIR"));
    return manifest
        .ancestors()
        .nth(3)
        .expect("repository root above the crate")
        .to_path_buf();
}

/// Create the fixed executable folder with the three inert stand-in links.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// mkdirSync(binDir); for (const name of ['mvm', 'tar', 'node']) symlinkSync(standIn, join(binDir, name));
/// ```
pub fn prepare_fixed_bin(bin_dir: &Path) -> PathBuf {
    fs::create_dir_all(bin_dir).expect("fixed bin folder is created");
    let stand_in: &str = env!("CARGO_BIN_EXE_check_guest_git_lock_stand_in");
    for program in ["mvm", "tar", "node"] {
        symlink(stand_in, bin_dir.join(program)).expect("stand-in link is made");
    }
    return bin_dir.to_path_buf();
}

/// Make one disposable case layout and write its scripted stand-in answers.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// mkdirSync(caseDir); mkdirSync(join(caseDir, 'home')); writeFileSync(join(caseDir, 'standins', `${program}.json`), JSON.stringify(answers));
/// ```
pub fn write_case_layout(
    case_dir: &Path,
    standins: Option<&Value>,
    provider_records: Option<&Value>,
    fake_repo_root: &Path,
) {
    for relative in ["home", "runtime", "tmp", "standins"] {
        fs::create_dir_all(case_dir.join(relative)).expect("case folder is created");
    }
    fs::set_permissions(
        case_dir.join("runtime"),
        fs::Permissions::from_mode(0o700),
    )
    .expect("runtime folder mode is set");
    if let Some(programs) = standins.and_then(Value::as_object) {
        for (program, answers) in programs {
            let path: PathBuf = case_dir.join("standins").join(format!("{program}.json"));
            let text: String = format!(
                "{}\n",
                serde_json::to_string(answers).expect("answers serialize")
            );
            fs::write(path.as_path(), text).expect("stand-in answers are written");
        }
    }
    if let Some(records) = provider_records.and_then(Value::as_object) {
        let folder: PathBuf = case_dir.join("provider-records");
        fs::create_dir_all(folder.as_path()).expect("provider record folder is created");
        for (file_name, content) in records {
            let text: String = materialize_text(
                content.as_str().unwrap_or(""),
                case_dir,
                fake_repo_root,
            );
            fs::write(folder.join(file_name), text).expect("provider record is written");
        }
    }
}

/// Replace paths inside a JSON value.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// JSON.parse(JSON.stringify(value).split(caseDir).join('<case>'));
/// ```
pub fn normalize_value(
    value: &Value,
    case_dir: &Path,
    fake_repo_root: &Path,
    real_worktree_root: &Path,
) -> Value {
    match value {
        Value::String(text) => {
            return Value::String(normalize_text(
                text.as_str(),
                case_dir,
                fake_repo_root,
                real_worktree_root,
            ));
        }
        Value::Array(items) => {
            let mut normalized: Vec<Value> = Vec::new();
            for item in items {
                normalized.push(normalize_value(
                    item,
                    case_dir,
                    fake_repo_root,
                    real_worktree_root,
                ));
            }
            return Value::Array(normalized);
        }
        Value::Object(members) => {
            let mut normalized: Map<String, Value> = Map::new();
            for (key, item) in members {
                normalized.insert(
                    key.clone(),
                    normalize_value(item, case_dir, fake_repo_root, real_worktree_root),
                );
            }
            return Value::Object(normalized);
        }
        _ => return value.clone(),
    }
}

/// Read and normalize one case's recorded stand-in calls.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// readFileSync(join(caseDir, 'standin-calls.jsonl'), 'utf8').trim().split('\n').map(JSON.parse);
/// ```
pub fn read_calls(
    case_dir: &Path,
    fake_repo_root: &Path,
    real_worktree_root: &Path,
) -> Value {
    let path: PathBuf = case_dir.join("standin-calls.jsonl");
    let text: String = match fs::read_to_string(path.as_path()) {
        Ok(read) => read,
        Err(_missing) => return Value::Array(Vec::new()),
    };
    let mut calls: Vec<Value> = Vec::new();
    for line in text.split('\n') {
        if line.is_empty() {
            continue;
        }
        let parsed: Value = serde_json::from_str(line).expect("call line is JSON");
        calls.push(normalize_value(
            &parsed,
            case_dir,
            fake_repo_root,
            real_worktree_root,
        ));
    }
    return Value::Array(calls);
}
