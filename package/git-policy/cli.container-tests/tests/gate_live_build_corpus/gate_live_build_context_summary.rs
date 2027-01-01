//! Minimal repository materialization and build context summary for the live path replay.

use std::fs;
use std::path::{
    Path,
    PathBuf,
};

use git_policy_cli_container_tests::container_image_settings_file::CURRENT_SETTINGS_FILE;
use git_policy_cli_container_tests::fuzz_options_snapshot::CRATE_ENTRIES;
use serde_json::Value;

use crate::gate_live_build_fixture_support::{
    json_object,
    json_text,
};

/// Materialize the minimal wrapper tree and root files the source snapshot copies.
pub fn materialize_minimal_repository(root: &Path) {
    fs::create_dir_all(root.join("doc/planning")).expect("planning folder exists");
    fs::write(root.join("clippy.toml"), "doc = false\n").expect("clippy.toml is written");
    fs::write(root.join(CURRENT_SETTINGS_FILE), "{}\n").expect("settings file is written");
    fs::write(
        root.join("doc/planning/cli-git-source-layout-groups.json"),
        "{}\n",
    )
    .expect("planning data is written");
    let sample: PathBuf = root.join("package/chromapm/cli/tests/what_other_programs_read");
    fs::create_dir_all(sample.as_path()).expect("sample exchange folder exists");
    fs::write(sample.join("case.txt"), "sample exchange\n")
        .expect("sample exchange file is written");
    for crate_entries in CRATE_ENTRIES {
        let crate_directory: PathBuf = root.join("package").join(crate_entries.crate_folder);
        fs::create_dir_all(crate_directory.as_path()).expect("crate directory exists");
        for name in crate_entries.names {
            let path: PathBuf = crate_directory.join(name);
            if *name == "Cargo.toml" {
                fs::write(path.as_path(), "[package]\nname = \"fixture\"\n")
                    .expect("crate manifest is written");
            } else if *name == "Cargo.lock" {
                fs::write(path.as_path(), "version = 3\n").expect("crate lock is written");
            } else {
                fs::create_dir_all(path.as_path()).expect("crate entry directory exists");
            }
        }
    }
    crate::recorded_wrapper_crates::declare_recorded_crates(&root.join("package"));
}

/// Collect every `.rs` file below the stand-in package tree in path order.
fn stub_files(context_path: &Path) -> Vec<Value> {
    let start: PathBuf = context_path.join("image-root/package");
    let mut stack: Vec<PathBuf> = vec![start];
    let mut files: Vec<(String, String)> = Vec::new();
    while let Some(directory) = stack.pop() {
        let entries = match fs::read_dir(directory.as_path()) {
            Ok(found) => found,
            Err(_error) => continue,
        };
        for entry in entries {
            let item = entry.expect("stub entry reads");
            let path: PathBuf = item.path();
            if path.is_dir() {
                stack.push(path);
                continue;
            }
            if path.extension().and_then(|value| return value.to_str()) != Some("rs") {
                continue;
            }
            let relative: String = path
                .strip_prefix(context_path)
                .expect("stub lies under the context")
                .to_string_lossy()
                .replace('\\', "/");
            let text: String = fs::read_to_string(path.as_path()).expect("stub text reads");
            files.push((relative, text));
        }
    }
    files.sort_by(|left, right| return left.0.cmp(&right.0));
    return files
        .into_iter()
        .map(|(path, text)| {
            return json_object(vec![
                ("path", json_text(path.as_str())),
                ("text", json_text(text.as_str())),
            ]);
        })
        .collect();
}

/// Build the normalized summary of one prepared context.
pub fn context_summary(context_path: &Path) -> Value {
    let mut top_level: Vec<String> = Vec::new();
    for entry in fs::read_dir(context_path).expect("context entries read") {
        let item = entry.expect("context entry reads");
        top_level.push(item.file_name().to_string_lossy().into_owned());
    }
    top_level.sort();
    let containerfile: String =
        fs::read_to_string(context_path.join("Containerfile")).expect("Containerfile reads");
    let cargo_config: String =
        fs::read_to_string(context_path.join("image-root/.cargo/config.toml"))
            .expect("vendor config reads");
    let top_level_values: Vec<Value> = top_level
        .iter()
        .map(|name| return json_text(name.as_str()))
        .collect();
    return json_object(vec![
        ("topLevelEntries", Value::Array(top_level_values)),
        ("containerfile", json_text(containerfile.as_str())),
        ("cargoConfig", json_text(cargo_config.as_str())),
        ("stubFiles", Value::Array(stub_files(context_path))),
    ]);
}
