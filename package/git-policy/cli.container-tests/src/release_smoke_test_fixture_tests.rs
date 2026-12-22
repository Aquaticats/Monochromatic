//! Test-only fixture folder and real tar archive construction.
//! This file is compiled only for the crate's unit tests and is shared by the checks and archive controls.

use crate::release_smoke_running_a_command::{
    answer_text_of,
    run_command,
};
use std::fs;
use std::os::unix::fs::PermissionsExt;
use std::path::{
    Path,
    PathBuf,
};
use std::sync::atomic::{
    AtomicU64,
    Ordering,
};
use std::time::Duration;

/// What:
///  A disposable folder under this crate's build directory,
///  removed on drop.
///  `PathBuf` owns the folder path;
///  the sibling `&Path` cannot be stored by a
///  value that outlives one test statement.
/// Why:
///  Every control needs its own fixture folder and must leave none behind.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const folder = await mkdtemp(join(scratchParent, 'git-policy-release-archive-'));
/// await using disposable = { path: folder, async [Symbol.asyncDispose]() { await rm(folder, { recursive: true, force: true }); } };
/// ```
pub(crate) struct ScratchFolder {
    /// Absolute path of this control's fixture folder.
    pub path: PathBuf,
}

impl ScratchFolder {
    /// What:
    ///  `new` makes a uniquely named folder under the crate's build directory.
    /// Why:
    ///  Fixtures belong in the build directory and never in the system
    ///  temporary directory,
    ///  and two concurrent tests must not share one.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// async function createFixtureFolder(name: string): Promise<FixtureFolder>
    /// ```
    pub(crate) fn new(name: &str) -> Self {
        // `env!` embeds the crate folder at compile time so the path does not
        // depend on where nextest started.
        let base: PathBuf =
            Path::new(env!("CARGO_MANIFEST_DIR")).join("target/release-smoke-fixtures");
        fs::create_dir_all(base.as_path()).expect("fixture base is creatable");
        // `fetch_add` gives each folder in this test binary a unique number.
        let count: u64 = NEXT_FIXTURE.fetch_add(1, Ordering::Relaxed);
        // `format!` builds a unique folder name with the test's own label.
        let folder: PathBuf = base.join(format!("{name}-{}-{count}", std::process::id()));
        // `create_dir_all` makes the folder if a stale run left the base only.
        fs::create_dir_all(folder.as_path()).expect("fixture folder is creatable");
        // `Self { ... }` wraps the path for drop cleanup.
        return Self {
            path: folder,
        };
    }
}

impl Drop for ScratchFolder {
    /// What:
    ///  `drop` removes the whole fixture folder and its contents.
    /// Why:
    ///  A passing or failing test must leave no fixture behind under target.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// async [Symbol.asyncDispose]() { await rm(path, { recursive: true, force: true }); }
    /// ```
    fn drop(&mut self) {
        // A missing folder is already clean, so a removal error is ignored in drop.
        let removed = fs::remove_dir_all(self.path.as_path());
        if let Err(_error) = removed {
            // Nothing may panic in drop after the control already reported.
        }
    }
}

/// What:
///  The fixture base's unique folder counter.
/// Why:
///  Concurrent tests in one process share the base and need distinct names.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // mkdtemp already picks a unique name.
/// ```
static NEXT_FIXTURE: AtomicU64 = AtomicU64::new(0);

/// What:
///  `FixtureEntryKind` is the kind of one staged archive entry.
///  Its variants are the executable,
///  text,
///  symlink and directory shapes the
///  captured archive cases stage;
///  the sibling shape would be a raw tar header
///  written by the test,
///  which would hand-code an archive format.
/// Why:
///  One staging function can create each fixture entry safely from these typed
///  branches.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type ArchiveEntry = { kind: 'executable' | 'text'; relativePath: string; text: string; target?: string } | { kind: 'symlink' | 'directory'; relativePath: string; target?: string };
/// ```
pub(crate) enum FixtureEntryKind {
    /// A regular file with owner,
    /// group and other execute bits.
    Executable,
    /// A regular text file with the current creation mode.
    Text,
    /// A symbolic link to another staged path.
    Symlink,
    /// A directory.
    Directory,
}

/// What:
///  `FixtureEntry` is one entry a test stages inside the archive's top folder.
///  `String` owns the relative path and content;
///  the sibling `&str` would tie
///  the entry list to a caller's transient JSON value.
/// Why:
///  The archive cases are read from a JSON fixture at run time,
///  so their strings
///  must outlive the JSON value's borrow.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type ArchiveEntry = { readonly kind: ArchiveEntryKind; readonly relativePath: string; readonly text: string; readonly target: string };
/// ```
pub(crate) struct FixtureEntry {
    /// What kind of entry to stage.
    pub kind: FixtureEntryKind,
    /// Path inside the archive's one top folder.
    pub relative_path: String,
    /// File content for executable and text entries.
    pub text: String,
    /// Symlink target for symlink entries.
    pub target: String,
}

/// What:
///  `make_release_archive` stages entries under one top folder named after the
///  archive and packs them with GNU tar into a real gzip archive.
///  Returns the archive path;
///  a tar failure panics with tar's own answer.
/// Why:
///  The controls must exercise real gzip archives and real tar extraction,
///  not a description of one.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function createReleaseArchive({ parentFolder, archiveName, entries }) {
///   const folderName = basename(archiveName, '.tar.gz');
///   const stageFolder = join(parentFolder, folderName);
///   ... stage entries ...
///   const packing = await runReleaseSmokeCommand({ program: 'tar', args: ['--create', '--gzip', '--file', archivePath, '--directory', parentFolder, folderName], deadlineMilliseconds: 60_000 });
///   if (packing.status !== 0) throw new Error(...);
///   return archivePath;
/// }
/// ```
pub(crate) fn make_release_archive(
    parent_folder: &Path,
    archive_name: &str,
    entries: &[FixtureEntry],
) -> PathBuf {
    // `strip_suffix` removes the archive's extension for the one folder inside it.
    let folder_name: &str = archive_name
        .strip_suffix(".tar.gz")
        .expect("archive name ends with .tar.gz");
    // `join` places that folder directly under the caller's parent.
    let stage_folder: PathBuf = parent_folder.join(folder_name);
    // Remove a stale staged folder if a previous fixture used the same parent.
    let stale = fs::remove_dir_all(stage_folder.as_path());
    if let Err(_error) = stale {
        // Absent on a fresh fixture folder.
    }
    // `create_dir_all` makes the staged top folder.
    fs::create_dir_all(stage_folder.as_path()).expect("staged archive folder");
    for entry in entries {
        // `join` builds the entry's staged path inside the top folder.
        let staged_path: PathBuf = stage_folder.join(entry.relative_path.as_str());
        // `parent` returns the folder that must exist before writing the entry.
        let parent: Option<&Path> = staged_path.parent();
        if let Some(directory) = parent {
            // `create_dir_all` makes intermediate folders such as `extra`.
            fs::create_dir_all(directory).expect("entry parent folder");
        }
        // `match` applies the staging rule named by the entry kind.
        match entry.kind {
            FixtureEntryKind::Text => {
                // `write` creates the text file with its exact bytes.
                fs::write(staged_path.as_path(), entry.text.as_bytes()).expect("staged text entry");
            }
            FixtureEntryKind::Executable => {
                // `write` creates the executable entry's bytes.
                fs::write(staged_path.as_path(), entry.text.as_bytes())
                    .expect("staged executable entry");
                // `from_mode` sets execute bits explicitly, unaffected by umask.
                let mode = fs::Permissions::from_mode(0o755);
                fs::set_permissions(staged_path.as_path(), mode).expect("executable mode is set");
            }
            FixtureEntryKind::Symlink => {
                // `symlink` creates a real symbolic link entry for tar to pack.
                std::os::unix::fs::symlink(entry.target.as_str(), staged_path.as_path())
                    .expect("staged symlink entry");
            }
            FixtureEntryKind::Directory => {
                // `create_dir_all` makes the directory entry inside the top folder.
                fs::create_dir_all(staged_path.as_path()).expect("staged directory entry");
            }
        }
    }
    // `join` names the archive file the release would publish.
    let archive_path: PathBuf = parent_folder.join(archive_name);
    // `to_string_lossy` passes native paths as tar arguments.
    let archive_text: String = archive_path.to_string_lossy().into_owned();
    let parent_text: String = parent_folder.to_string_lossy().into_owned();
    // `vec!` builds tar's complete argument array with no shell in between.
    let arguments: Vec<String> = vec![
        String::from("--create"),
        String::from("--gzip"),
        String::from("--file"),
        archive_text,
        String::from("--directory"),
        parent_text,
        String::from(folder_name),
    ];
    // `run_command` packs the fixture through the bounded process supervisor.
    let packing = run_command("tar", arguments.as_slice(), Duration::from_secs(60));
    if packing.status != 0 {
        // `panic!` reports tar's own answer when a fixture could not be packed.
        panic!("fixture tar failed: {}", answer_text_of(&packing));
    }
    // `archive_path` is the staged real gzip archive.
    return archive_path;
}
