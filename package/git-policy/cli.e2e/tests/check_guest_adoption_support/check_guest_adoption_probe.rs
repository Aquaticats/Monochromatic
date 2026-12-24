//! Trace,
//! artifact,
//! process and snapshot fixtures for the adoption guest tests.

use crate::support::{
    CaseFolder,
    RecordedArtifacts,
    RecordedCommand,
    RecordedFile,
    ReferenceCase,
    SAMPLE_MANIFEST_FIXTURE,
    SAMPLE_RUST_FIXTURE,
};
use git_policy_cli_container_tests::container_image_base_image::locked_rust_toolchain_from_text;
use std::collections::BTreeMap;
use std::fs;
use std::os::unix::fs::PermissionsExt;
use std::path::{
    Path,
    PathBuf,
};
use std::process::{
    Command,
    Output,
};

/// The repository root above the sidecar package.
pub fn work_root() -> PathBuf {
    let manifest: &Path = Path::new(env!("CARGO_MANIFEST_DIR"));
    return match manifest.ancestors().nth(3) {
        Some(root) => root.to_path_buf(),
        None => manifest.to_path_buf(),
    };
}

/// The Rust release the repository's `chromapm.lock.json` pins today.
///
/// The daily toolchain update moves it,
/// so a recording names it `<lockedRust>` and the comparison puts the current one there.
fn rust_release_of_the_repository_lock() -> String {
    let lock_text: String = fs::read_to_string(work_root().join("chromapm.lock.json"))
        .expect("the repository lock is readable");
    return locked_rust_toolchain_from_text(lock_text.as_str())
        .expect("the repository lock pins a Rust release");
}

/// Normalize one case path,
/// the repository path and the Rust release the repository pins.
pub fn normalize(
    text: &str,
    case_root: &Path,
) -> String {
    let case_text: String = case_root.to_string_lossy().into_owned();
    let work_text: String = work_root().to_string_lossy().into_owned();
    return text
        .replace(case_text.as_str(), "<case>")
        .replace(work_text.as_str(), "<work>")
        .replace(
            rust_release_of_the_repository_lock().as_str(),
            "<lockedRust>",
        );
}

/// Read the JSON-line trace the inert stand-in wrote.
pub fn read_commands(
    trace_path: &Path,
    case_root: &Path,
) -> Vec<RecordedCommand> {
    let Ok(text) = fs::read_to_string(trace_path) else {
        return Vec::new();
    };
    let mut commands: Vec<RecordedCommand> = Vec::new();
    for line in text.lines() {
        if line.trim().is_empty() {
            continue;
        }
        let words: Vec<String> =
            serde_json::from_str(line).expect("trace line is a JSON string array");
        let Some((program, arguments)) = words.split_first() else {
            continue;
        };
        commands.push(RecordedCommand {
            program: normalize(program.as_str(), case_root),
            arguments: arguments
                .iter()
                .map(|word| return normalize(word.as_str(), case_root))
                .collect(),
        });
    }
    return commands;
}

/// Four octal digits of one path's permissions.
fn mode_text(path: &Path) -> String {
    let mode: u32 = fs::metadata(path)
        .expect("path metadata is read")
        .permissions()
        .mode()
        & 0o777;
    return format!("{mode:04o}");
}

/// Collect the log directory's directories,
/// modes and files.
pub fn collect_artifacts(
    base: &Path,
    case_root: &Path,
) -> RecordedArtifacts {
    let mut directories: BTreeMap<String, String> = BTreeMap::new();
    let mut files: BTreeMap<String, RecordedFile> = BTreeMap::new();
    if !base.exists() {
        return RecordedArtifacts {
            directories,
            files,
        };
    }
    directories.insert(String::from("."), mode_text(base));
    let mut pending: Vec<(PathBuf, String)> = vec![(base.to_path_buf(), String::new())];
    while let Some((directory, relative)) = pending.pop() {
        let mut entries: Vec<_> = fs::read_dir(directory.as_path())
            .expect("log directory is read")
            .map(|entry| return entry.expect("directory entry is read"))
            .collect();
        entries.sort_by_key(|entry| return entry.file_name());
        for entry in entries {
            let name: String = entry.file_name().to_string_lossy().into_owned();
            let full: PathBuf = entry.path();
            let rel: String = if relative.is_empty() {
                name
            } else {
                format!("{relative}/{name}")
            };
            if rel == "snapshot" || rel.starts_with("snapshot/") {
                continue;
            }
            let metadata = fs::metadata(full.as_path()).expect("entry metadata is read");
            if metadata.is_dir() {
                directories.insert(rel.clone(), mode_text(full.as_path()));
                pending.push((full, rel));
            } else if metadata.is_file() {
                let bytes: Vec<u8> = fs::read(full.as_path()).expect("artifact is read");
                let raw: String = String::from_utf8_lossy(&bytes).into_owned();
                files.insert(
                    rel,
                    RecordedFile {
                        mode: mode_text(full.as_path()),
                        content: normalize(raw.as_str(), case_root),
                    },
                );
            }
        }
    }
    return RecordedArtifacts {
        directories,
        files,
    };
}

/// Run the real CLI binary with one case's arguments and fixed environment.
pub fn run_cli(
    case: &ReferenceCase,
    folder: &CaseFolder,
) -> Output {
    let case_text: String = folder.path().to_string_lossy().into_owned();
    let mut command: Command = Command::new(env!("CARGO_BIN_EXE_check_guest_adoption"));
    for word in &case.argv {
        command.arg(word.replace("<case>", case_text.as_str()));
    }
    command.current_dir(folder.path());
    command.env_clear();
    for (name, value) in &folder.environment {
        command.env(name, value);
    }
    return command.output().expect("adoption CLI binary starts");
}

/// Create the minimal package tree the snapshot copy reads.
pub fn materialize_package_root(case_root: &Path) -> PathBuf {
    let package: PathBuf = case_root.join("package");
    let crates: [&str; 12] = [
        "disposable-test-folders/core-rust",
        "git-policy/cli",
        "jsonc-edit/core-rust",
        "dependent-version-bump-check/core-rust",
        "parallel-work-within-a-budget/core-rust",
        "starting-and-watching-programs/core-rust",
        "fix-packages-after-copying-a-folder/core-rust",
        "catalog-specifier/core-rust",
        "forbidden-strings/cli",
        "forbidden-strings/core",
        "linter/monochromatic-lint",
        "zfs/request-to-openzfs-kernel-device",
    ];
    let directories: [&str; 7] = [
        "src",
        "e2e",
        "fixtures",
        "data",
        "layout-allow-list",
        "layout-placement",
        ".config",
    ];
    let files: [&str; 6] = [
        "Cargo.toml",
        "Cargo.lock",
        "README.md",
        "SPEC.md",
        "clippy.toml",
        "build.rs",
    ];
    for crate_name in crates {
        let crate_folder: PathBuf = package.join(crate_name);
        for directory in directories {
            fs::create_dir_all(crate_folder.join(directory))
                .expect("sample package directory is made");
        }
        for file in files {
            let content: &str = if file == "Cargo.toml" {
                SAMPLE_MANIFEST_FIXTURE
            } else {
                "sample\n"
            };
            fs::write(crate_folder.join(file).as_path(), content.as_bytes())
                .expect("sample package file is written");
        }
        fs::write(
            crate_folder.join("src").join("sample_library.rs").as_path(),
            SAMPLE_RUST_FIXTURE.as_bytes(),
        )
        .expect("sample Rust source is written");
    }
    return package;
}
