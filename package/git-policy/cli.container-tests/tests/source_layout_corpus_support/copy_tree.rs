//! Disposable fixture copies and tree materialization for the layout corpus.

use serde_json::Value;
use std::fs;
use std::path::Path;
use std::path::PathBuf;

/// Copy one fixture tree,
/// stripping the `.fixture` suffix from sample sources.
pub fn copy_fixture_tree(
    from: &Path,
    to: &Path,
) {
    fs::create_dir_all(to).expect("fixture target folder is created");
    let entries = fs::read_dir(from).expect("fixture folder is readable");
    for listed in entries {
        let entry = listed.expect("fixture entry is readable");
        let name: String = entry.file_name().to_string_lossy().into_owned();
        let target_name: String = match name.strip_suffix(".fixture") {
            Some(stripped) => stripped.to_string(),
            None => name,
        };
        let source: PathBuf = entry.path();
        let target: PathBuf = to.join(target_name.as_str());
        let kind = entry.file_type().expect("fixture entry type is readable");
        if kind.is_dir() {
            copy_fixture_tree(source.as_path(), target.as_path());
            continue;
        }
        if kind.is_symlink() {
            let link_target = fs::read_link(source.as_path()).expect("fixture link target reads");
            std::os::unix::fs::symlink(link_target, target.as_path())
                .expect("fixture link is written");
            continue;
        }
        if let Some(parent) = target.parent() {
            fs::create_dir_all(parent).expect("fixture parent folder is created");
        }
        let bytes = fs::read(source.as_path()).expect("fixture file reads");
        fs::write(target.as_path(), bytes).expect("fixture file is written");
    }
}

/// Write the files and symbolic links one tree request names.
pub fn materialize_tree(
    spec: &Value,
    root: &Path,
) {
    fs::create_dir_all(root).expect("tree root is created");
    if let Some(files) = spec["files"].as_array() {
        for entry in files {
            let relative = entry.as_str().expect("tree file is text");
            let path = root.join(relative);
            if let Some(parent) = path.parent() {
                fs::create_dir_all(parent).expect("tree file parent is created");
            }
            fs::write(path, "").expect("tree file is written");
        }
    }
    if let Some(links) = spec["symlinks"].as_array() {
        for entry in links {
            let relative = entry["path"].as_str().expect("tree link path is text");
            let target = entry["target"].as_str().expect("tree link target is text");
            let path = root.join(relative);
            if let Some(parent) = path.parent() {
                fs::create_dir_all(parent).expect("tree link parent is created");
            }
            std::os::unix::fs::symlink(target, path).expect("tree link is written");
        }
    }
}
