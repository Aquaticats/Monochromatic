//! What:
//!  Snapshot entries and worktree-relative names for the worktree archive a rented machine receives.
//! Why:
//!  The wrapper and its path crates,
//!  the repository root files and the fuzz sidecar are copied by the same list the container gate uses,
//!  and every name must sit inside the worktree.
//!  Captured from `package/git-policy/cli/bin/native-rented-machine-worktree-snapshot.ts`.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // repositoryRootEntries({ root }), sidecarEntriesOf({ root }), rentedSnapshotEntries({ root }), snapshotEntryNames({ root, entries }), snapshotTarWordsOf(...)
//! ```

/// What:
/// imports crate::container_image_settings_file::repository_settings_file_name_of.
/// Why:
/// the module keeps each helper it reads named at its boundary.
use crate::container_image_settings_file::repository_settings_file_name_of;
/// What:
/// imports crate::fuzz_options_inputs::SnapshotEntry.
/// Why:
/// the module keeps each helper it reads named at its boundary.
use crate::fuzz_options_inputs::SnapshotEntry;
/// What:
/// imports crate::fuzz_options_paths::path_text.
/// Why:
/// the module keeps each helper it reads named at its boundary.
use crate::fuzz_options_paths::path_text;
/// What:
/// imports crate::fuzz_options_snapshot::wrapper_snapshot_entries.
/// Why:
/// the module keeps each helper it reads named at its boundary.
use crate::fuzz_options_snapshot::wrapper_snapshot_entries;
/// What:
/// imports crate::release_smoke_paths::resolve_path.
/// Why:
/// the module keeps each helper it reads named at its boundary.
use crate::release_smoke_paths::resolve_path;
/// What:
/// imports git_policy_rented_try::rented_commit_error::RentedMachineError.
/// Why:
/// the module keeps each helper it reads named at its boundary.
use git_policy_rented_try::rented_commit_error::RentedMachineError;
/// What:
/// imports std::path::Component.
/// Why:
/// the module keeps each helper it reads named at its boundary.
use std::path::Component;
/// What:
/// imports std::path::Path.
/// Why:
/// the module keeps each helper it reads named at its boundary.
use std::path::Path;
/// What:
/// imports std::path::PathBuf.
/// Why:
/// the module keeps each helper it reads named at its boundary.
use std::path::PathBuf;

/// What:
///  `SNAPSHOT_ARCHIVE` is the archive name inside the machine's shared folder.
/// Why:
///  mvm push writes this file and the action unpacks it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const SNAPSHOT_ARCHIVE = 'subject.tar.gz';
/// ```
pub const SNAPSHOT_ARCHIVE: &str = "subject.tar.gz";

/// What:
///  `SIDECAR_CRATE` is the fuzz sidecar's folder below `package`.
/// Why:
///  The check action compiles the sidecar in this folder.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const sidecarCrate = 'git-policy/cli.fuzz';
/// ```
pub const SIDECAR_CRATE: &str = "git-policy/cli.fuzz";

/// What:
///  `PLANNING_DATA_NAME` is the placement data path below the repository root.
/// Why:
///  Source-guard tests read it from the unpacked tree.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const planningDataName = 'doc/planning/cli-git-source-layout-groups.json';
/// ```
const PLANNING_DATA_NAME: &str = "doc/planning/cli-git-source-layout-groups.json";

/// What:
///  `SIDECAR_ENTRY_NAMES` lists the sidecar files and folders a compile and its controls read.
/// Why:
///  Cargo.toml,
///  lock,
///  examples,
///  fuzz_targets,
///  seed and src are copied in this order.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const sidecarEntryNames = ['Cargo.lock', 'Cargo.toml', 'examples', 'fuzz_targets', 'seed', 'src'] as const;
/// ```
const SIDECAR_ENTRY_NAMES: [&str; 6] = [
    "Cargo.lock",
    "Cargo.toml",
    "examples",
    "fuzz_targets",
    "seed",
    "src",
];

/// What:
///  `resolve_inside` resolves one relative name against a root the way Node's path.resolve does.
/// Why:
///  Entries carry normalized absolute paths in these fixtures.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// resolve(root, name);
/// ```
fn resolve_inside(
    root: &Path,
    name: &str,
) -> Result<PathBuf, std::io::Error> {
    return resolve_path(root.join(name).as_path());
}

/// What:
///  `repository_root_entries` returns the four repository root files the crate and placement controls read.
/// Why:
///  The unpacked tree has no repository above it,
///  so clippy.toml,
///  rustfmt.toml,
///  planning data and the settings file travel with the snapshot.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function repositoryRootEntries({ root }): Promise<SnapshotEntry[]>
/// ```
pub fn repository_root_entries(root: &Path) -> Result<Vec<SnapshotEntry>, std::io::Error> {
    let settings_file: String = repository_settings_file_name_of(root)?;
    let names: [&str; 4] = [
        "clippy.toml",
        PLANNING_DATA_NAME,
        "rustfmt.toml",
        settings_file.as_str(),
    ];
    let mut entries: Vec<SnapshotEntry> = Vec::new();
    for name in names {
        let path: PathBuf = resolve_inside(root, name)?;
        entries.push(SnapshotEntry {
            from: path.clone(),
            to: path,
        });
    }
    return Ok(entries);
}

/// What:
///  `sidecar_entries_of` returns the sidecar's manifest,
///  lock,
///  sources,
///  targets,
///  example and seed entries.
/// Why:
///  The check action compiles the sidecar and its controls read these paths.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function sidecarEntriesOf({ root }): SnapshotEntry[]
/// ```
pub fn sidecar_entries_of(root: &Path) -> Result<Vec<SnapshotEntry>, std::io::Error> {
    let mut entries: Vec<SnapshotEntry> = Vec::new();
    for name in SIDECAR_ENTRY_NAMES {
        let path_input: PathBuf = root.join("package").join(SIDECAR_CRATE).join(name);
        let path: PathBuf = resolve_path(path_input.as_path())?;
        entries.push(SnapshotEntry {
            from: path.clone(),
            to: path,
        });
    }
    return Ok(entries);
}

/// What:
///  `rented_snapshot_entries` returns every entry a rented machine's snapshot carries.
/// Why:
///  Wrapper crates,
///  repository root files and the sidecar form one ordered list.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function rentedSnapshotEntries({ root }): Promise<SnapshotEntry[]>
/// ```
pub fn rented_snapshot_entries(root: &Path) -> Result<Vec<SnapshotEntry>, std::io::Error> {
    let package_root: PathBuf = root.join("package");
    return rented_snapshot_entries_after(
        root,
        wrapper_snapshot_entries(package_root.as_path(), root),
    );
}

/// What:
///  `rented_snapshot_entries_after` adds the repository root files and the sidecar to the wrapper's entries.
///  `Vec<SnapshotEntry>` is taken over,
///  not borrowed:
///  the caller's list is extended and handed back.
/// Why:
///  A test replaying a recorded run hands in the wrapper entries the record holds.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function rentedSnapshotEntriesAfter(root: string, wrapperEntries: SnapshotEntry[]): SnapshotEntry[]
/// ```
pub fn rented_snapshot_entries_after(
    root: &Path,
    wrapper_entries: Vec<SnapshotEntry>,
) -> Result<Vec<SnapshotEntry>, std::io::Error> {
    let mut entries: Vec<SnapshotEntry> = wrapper_entries;
    entries.extend(repository_root_entries(root)?);
    entries.extend(sidecar_entries_of(root)?);
    return Ok(entries);
}

/// What:
///  `relative_path_components` returns the lexical relative path from one absolute path to another.
/// Why:
///  Node's path.relative compares path components and prefixes `..` when the target is outside.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// relative(from, to);
/// ```
pub(crate) fn relative_path_components(
    from: &Path,
    to: &Path,
) -> String {
    let from_components: Vec<Component<'_>> = from.components().collect();
    let to_components: Vec<Component<'_>> = to.components().collect();
    let mut common: usize = 0;
    while common < from_components.len()
        && common < to_components.len()
        && from_components[common] == to_components[common]
    {
        common += 1;
    }
    let mut parts: Vec<String> = Vec::new();
    let mut index: usize = common;
    while index < from_components.len() {
        parts.push(String::from(".."));
        index += 1;
    }
    index = common;
    while index < to_components.len() {
        if let Component::Normal(name) = to_components[index] {
            parts.push(name.to_string_lossy().into_owned());
        }
        index += 1;
    }
    return parts.join("/");
}

/// What:
///  `snapshot_entry_names` returns each entry's path relative to the worktree.
/// Why:
///  tar reads these names from a list file and refuses any path outside the worktree.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function snapshotEntryNames({ root, entries }): string[]
/// ```
pub fn snapshot_entry_names(
    root: &Path,
    entries: &[SnapshotEntry],
) -> Result<Vec<String>, RentedMachineError> {
    let root_absolute: PathBuf = match resolve_path(root) {
        Ok(path) => path,
        Err(error) => return Err(RentedMachineError::new(error.to_string())),
    };
    let mut names: Vec<String> = Vec::new();
    for entry in entries {
        let from_absolute: PathBuf = match resolve_path(entry.from.as_path()) {
            Ok(path) => path,
            Err(error) => return Err(RentedMachineError::new(error.to_string())),
        };
        let relative: String =
            relative_path_components(root_absolute.as_path(), from_absolute.as_path());
        if Path::new(relative.as_str()).is_absolute() || relative.starts_with("..") {
            return Err(RentedMachineError::new(format!(
                "the snapshot entry {} is not inside the worktree {}",
                path_text(entry.from.as_path()),
                path_text(root)
            )));
        }
        names.push(relative);
    }
    return Ok(names);
}

/// What:
///  `snapshot_tar_words_of` returns tar's argument words for the worktree archive.
/// Why:
///  tar reads the names themselves from the worktree and keeps each file's own time.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function snapshotTarWordsOf({ archivePath, listPath, root }): string[]
/// ```
pub fn snapshot_tar_words_of(
    archive_path: &str,
    list_path: &str,
    root: &str,
) -> Vec<String> {
    return vec![
        String::from("--create"),
        String::from("--gzip"),
        String::from("--file"),
        archive_path.to_owned(),
        String::from("--directory"),
        root.to_owned(),
        String::from("--files-from"),
        list_path.to_owned(),
    ];
}
