//! Test-only fixture materialization for the source-move sweep corpus.

use git_policy_cli_container_tests::source_placement::{
    FilePlacement,
    PlacementAnswer,
    RefusedFile,
    SplitIndexPlacement,
};
use serde_json::Value;
use std::fs;
use std::path::Path;
use std::path::PathBuf;
use tempfile::TempDir;

pub fn fixture_root() -> PathBuf {
    return Path::new(env!("CARGO_MANIFEST_DIR")).join("fixtures/source-move-sweep");
}

pub fn read_json(path: &Path) -> Value {
    let text: String = fs::read_to_string(path).expect("fixture JSON is readable");
    return serde_json::from_str(text.as_str()).expect("fixture file is valid JSON");
}

pub fn scratch_parent() -> PathBuf {
    let parent: PathBuf = Path::new(env!("CARGO_MANIFEST_DIR")).join("target");
    fs::create_dir_all(&parent).expect("package target directory is created");
    return parent;
}

fn copy_tree(
    from: &Path,
    to: &Path,
) {
    let entries = fs::read_dir(from).expect("fixture directory is readable");
    for entry_result in entries {
        let entry = entry_result.expect("fixture entry is readable");
        let path: PathBuf = entry.path();
        // Fixture names ending `.fixture` lose the suffix in the disposable copy.
        let target: PathBuf = if path.extension().is_some_and(|ext| return ext == "fixture") {
            to.join(path.file_stem().expect("fixture filename has a stem"))
        } else {
            to.join(entry.file_name())
        };
        let file_type = entry.file_type().expect("fixture entry type is readable");
        if file_type.is_dir() {
            fs::create_dir_all(&target).expect("fixture subdirectory is created");
            copy_tree(&path, &target);
        } else if file_type.is_file() {
            if let Some(parent) = target.parent() {
                fs::create_dir_all(parent).expect("fixture parent directory is created");
            }
            let bytes = fs::read(&path).expect("fixture file is readable");
            fs::write(&target, bytes).expect("fixture file is written");
        }
    }
}

fn create_directories(
    root: &Path,
    meta_path: &Path,
) {
    let meta: Value = read_json(meta_path);
    if let Some(directories) = meta.get("directories").and_then(Value::as_array) {
        for directory in directories {
            let relative: &str = directory.as_str().expect("directory name is text");
            fs::create_dir_all(root.join(relative)).expect("fixture directory is created");
        }
    }
}

pub fn materialize_base(name: &str) -> TempDir {
    let temp = tempfile::Builder::new()
        .prefix("base-")
        .tempdir_in(scratch_parent())
        .expect("disposable base fixture is created");
    let source: PathBuf = fixture_root().join("bases").join(name);
    copy_tree(&source, temp.path());
    create_directories(temp.path(), &source.join("meta.json.fixture"));
    return temp;
}

pub fn materialize_named_tree(
    name: &str,
) -> TempDir {
    let temp = tempfile::Builder::new()
        .prefix(name)
        .tempdir_in(scratch_parent())
        .expect("disposable fixture directory is created");
    // The repository ignores build directories called target.
    // The captured tree keeps an inert name until it is materialized.
    let directory = if name == "target" { "target.fixture" } else { name };
    let source: PathBuf = fixture_root().join("trees").join(directory);
    copy_tree(&source, temp.path());
    create_directories(temp.path(), &source.join("meta.json.fixture"));
    return temp;
}

fn write_object_files(
    root: &Path,
    files: &Value,
) {
    if let Some(object) = files.as_object() {
        for (relative, content) in object {
            let text: &str = content.as_str().expect("overlay content is text");
            let path: PathBuf = root.join(relative);
            if let Some(parent) = path.parent() {
                fs::create_dir_all(parent).expect("overlay parent directory is created");
            }
            fs::write(&path, text).expect("overlay file is written");
        }
    }
}

pub fn materialize_command_fixture(
    case_name: &str,
    case: &Value,
) -> TempDir {
    let case_root: PathBuf = fixture_root().join("cases").join(case_name);
    let script: &Value = case.get("script").unwrap_or(&Value::Null);
    let overwrite: bool = script
        .get("overwriteBaseTree")
        .and_then(Value::as_bool)
        .unwrap_or(false);
    let temp = tempfile::Builder::new()
        .prefix("command-")
        .tempdir_in(scratch_parent())
        .expect("disposable command fixture is created");
    if !overwrite {
        let base_name: &str = case
            .get("base")
            .and_then(Value::as_str)
            .unwrap_or("main");
        // The base tree copied into the disposable root.
        let base_root: PathBuf = fixture_root().join("bases").join(base_name);
        copy_tree(&base_root, temp.path());
        create_directories(temp.path(), &base_root.join("meta.json.fixture"));
    }
    let overlay: PathBuf = case_root.join("files");
    if overlay.is_dir() {
        copy_tree(&overlay, temp.path());
    }
    if let Some(extra) = script.get("extraOverlay") {
        write_object_files(temp.path(), extra);
    }
    return temp;
}

fn strings_of(value: &Value) -> Vec<String> {
    let mut texts: Vec<String> = Vec::new();
    if let Some(items) = value.as_array() {
        for item in items {
            texts.push(item.as_str().unwrap_or("").to_string());
        }
    }
    return texts;
}

fn placement_of(value: &Value) -> FilePlacement {
    return FilePlacement {
        source: value
            .get("source")
            .and_then(Value::as_str)
            .unwrap_or("")
            .to_string(),
        module: value
            .get("module")
            .and_then(Value::as_str)
            .unwrap_or("")
            .to_string(),
        target: value
            .get("target")
            .and_then(Value::as_str)
            .unwrap_or("")
            .to_string(),
        target_module: value
            .get("targetModule")
            .and_then(Value::as_str)
            .unwrap_or("")
            .to_string(),
        target_folder: value
            .get("targetFolder")
            .and_then(Value::as_str)
            .unwrap_or("")
            .to_string(),
        module_path: value
            .get("modulePath")
            .and_then(Value::as_str)
            .unwrap_or("")
            .to_string(),
        shelf: value
            .get("shelf")
            .and_then(Value::as_str)
            .map(str::to_string),
        crate_name: value
            .get("crate")
            .and_then(Value::as_str)
            .unwrap_or("")
            .to_string(),
        rule: value
            .get("rule")
            .and_then(Value::as_str)
            .unwrap_or("")
            .to_string(),
    };
}

fn split_of(value: &Value) -> SplitIndexPlacement {
    return SplitIndexPlacement {
        source: value
            .get("source")
            .and_then(Value::as_str)
            .unwrap_or("")
            .to_string(),
        target_folder: value
            .get("targetFolder")
            .and_then(Value::as_str)
            .unwrap_or("")
            .to_string(),
        target: value
            .get("target")
            .and_then(Value::as_str)
            .unwrap_or("")
            .to_string(),
        module_path: value
            .get("modulePath")
            .and_then(Value::as_str)
            .unwrap_or("")
            .to_string(),
        text: value
            .get("text")
            .and_then(Value::as_str)
            .unwrap_or("")
            .to_string(),
        carried: strings_of(value.get("carried").unwrap_or(&Value::Null)),
        reexported_names: strings_of(value.get("reexportedNames").unwrap_or(&Value::Null)),
        old_paragraph: value
            .get("oldParagraph")
            .and_then(Value::as_str)
            .unwrap_or("")
            .to_string(),
        old_note_after_the_list: value
            .get("oldNoteAfterTheList")
            .and_then(Value::as_str)
            .unwrap_or("")
            .to_string(),
    };
}

pub fn parse_placement_answer(value: &Value) -> PlacementAnswer {
    let mut placements: Vec<FilePlacement> = Vec::new();
    if let Some(items) = value.get("placements").and_then(Value::as_array) {
        for item in items {
            placements.push(placement_of(item));
        }
    }
    let mut refused: Vec<RefusedFile> = Vec::new();
    if let Some(items) = value.get("refused").and_then(Value::as_array) {
        for item in items {
            refused.push(RefusedFile {
                source: item
                    .get("source")
                    .and_then(Value::as_str)
                    .unwrap_or("")
                    .to_string(),
                message: item
                    .get("message")
                    .and_then(Value::as_str)
                    .unwrap_or("")
                    .to_string(),
            });
        }
    }
    let mut split_indexes: Vec<SplitIndexPlacement> = Vec::new();
    if let Some(items) = value.get("splitIndexes").and_then(Value::as_array) {
        for item in items {
            split_indexes.push(split_of(item));
        }
    }
    // The target folders the placement answer names.
    let target_folders: Vec<String> = strings_of(value.get("targetFolders").unwrap_or(&Value::Null));
    // The old indexes a split replaced.
    let removed_indexes: Vec<String> = strings_of(value.get("removedIndexes").unwrap_or(&Value::Null));
    // The reported target folders of a split.
    let reported_target_folders: Vec<String> =
        strings_of(value.get("reportedTargetFolders").unwrap_or(&Value::Null));
    return PlacementAnswer {
        placements,
        refused,
        target_folders,
        split_indexes,
        removed_indexes,
        retired_index_top_docs: Vec::new(),
        reported_target_folders,
    };
}
