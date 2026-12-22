//! What:
//!  Source guard over the fuzz sidecar script folders.
//! Why:
//!  Both TypeScript sidecars must be non-empty,
//!  import the shared base image module,
//!  and hold no non-comment bare image ID,
//!  digest or `FROM` instruction of their own.

/// Import filesystem helpers for reading sidecar folders and materializing cases.
use std::fs;
/// Import path types for folders and files.
use std::path::{
    Path,
    PathBuf,
};

/// Import JSON values for the captured guard cases.
use serde_json::Value;
/// Import the existing bare image ID scanner.
use git_policy_cli_container_tests::container_image_base_image_names::holds_a_bare_image_id;

/// One script file read from a sidecar folder.
#[derive(Debug, Clone)]
pub struct ScriptFile {
    /// File name inside the folder.
    pub name: String,
    /// Whole script text.
    pub text: String,
}

/// One sidecar folder with its scripts.
#[derive(Debug, Clone)]
pub struct SidecarFolder {
    /// Repository-relative folder path.
    pub path: String,
    /// TypeScript scripts in the folder.
    pub scripts: Vec<ScriptFile>,
}

/// Whether a line starts a comment as the TypeScript guard reads it.
pub fn is_comment_line(line: &str) -> bool {
    let trimmed: &str = line.trim_start();
    return trimmed.starts_with("//") || trimmed.starts_with('*') || trimmed.starts_with("/*");
}

/// Read one folder's `.ts` scripts in sorted name order.
pub fn read_scripts(folder_path: &Path) -> Vec<ScriptFile> {
    let entries = fs::read_dir(folder_path).expect("sidecar folder is readable");
    let mut names: Vec<String> = Vec::new();
    for entry_result in entries {
        let directory_entry = entry_result.expect("sidecar folder entry is readable");
        let name: String = directory_entry.file_name().to_string_lossy().into_owned();
        if name.ends_with(".ts") {
            names.push(name);
        }
    }
    names.sort();
    let mut scripts: Vec<ScriptFile> = Vec::new();
    for name in names {
        let file_path: PathBuf = folder_path.join(name.as_str());
        let text: String = fs::read_to_string(file_path.as_path())
            .expect("sidecar script text is readable");
        scripts.push(ScriptFile {
            name,
            text,
        });
    }
    return scripts;
}

/// Read each named sidecar folder under one repository root.
pub fn read_sidecar_folders(
    root: &Path,
    folder_paths: &[String],
) -> Vec<SidecarFolder> {
    let mut folders: Vec<SidecarFolder> = Vec::new();
    for folder in folder_paths {
        let folder_path: PathBuf = root.join(folder);
        let scripts: Vec<ScriptFile> = read_scripts(folder_path.as_path());
        folders.push(SidecarFolder {
            path: folder.clone(),
            scripts,
        });
    }
    return folders;
}

/// Materialize one fixture case's folders under a disposable root.
pub fn materialize_fixture_case(
    root: &Path,
    folders_value: &Value,
) {
    for folder_value in folders_value
        .as_array()
        .expect("fixture folder list is an array")
    {
        let folder_path: &str = folder_value["path"]
            .as_str()
            .expect("fixture folder path is text");
        let directory: PathBuf = root.join(folder_path);
        fs::create_dir_all(directory.as_path()).expect("fixture sidecar folder is made");
        for script_value in folder_value["scripts"]
            .as_array()
            .expect("fixture script list is an array")
        {
            let name: &str = script_value["name"]
                .as_str()
                .expect("fixture script name is text");
            let text: &str = script_value["text"]
                .as_str()
                .expect("fixture script text is text");
            fs::write(directory.join(name), text).expect("fixture sidecar script is written");
        }
    }
}

/// Every violation of the sidecar source guard in order.
pub fn sidecar_source_violations(
    folders: &[SidecarFolder],
    shared_module_import: &str,
) -> Vec<String> {
    let mut violations: Vec<String> = Vec::new();
    for folder in folders {
        if folder.scripts.is_empty() {
            violations.push(format!("{}: holds no TypeScript scripts", folder.path));
            continue;
        }
        let has_import: bool = folder
            .scripts
            .iter()
            .any(|script| return script.text.contains(shared_module_import));
        if !has_import {
            violations.push(format!(
                "{}: no script imports {shared_module_import}",
                folder.path
            ));
        }
        for script in &folder.scripts {
            for line in script.text.split('\n') {
                if is_comment_line(line) {
                    continue;
                }
                if holds_a_bare_image_id(line) {
                    violations.push(format!(
                        "{}/{}: a bare image ID: {}",
                        folder.path,
                        script.name,
                        line.trim()
                    ));
                }
                if line.contains("@sha256:") {
                    violations.push(format!(
                        "{}/{}: a digest: {}",
                        folder.path,
                        script.name,
                        line.trim()
                    ));
                }
                if line.contains("FROM ") {
                    violations.push(format!(
                        "{}/{}: a base instruction of its own: {}",
                        folder.path,
                        script.name,
                        line.trim()
                    ));
                }
            }
        }
    }
    return violations;
}
