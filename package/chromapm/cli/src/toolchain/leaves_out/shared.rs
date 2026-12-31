//! What:
//! The names and small readings the leave-out walk and the Cargo rules share.
//! Why:
//! One listing helper and one set of directory names keep both scans judging the same bytes.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const CACHE_NAMES = ['.pnpm-store', '.gradle', '.kotlin', '.zig-cache'];
//! ```

/// Imports `OsStrExt` for reading a directory entry's name as bytes.
use std::os::unix::ffi::OsStrExt as _;
/// Imports the borrowed path type and its owned sibling.
use std::path::{
    Path,
    PathBuf,
};

/// What:
/// Directory names that are caches wherever they sit below the source root.
/// Why:
/// A package-manager store or build tool's project cache is rebuilt by its tool.
pub(super) const CACHE_NAMES: [&[u8]; 4] = [b".pnpm-store", b".gradle", b".kotlin", b".zig-cache"];

/// What:
/// Directory names left out only inside a `target` directory.
/// Why:
/// Incremental state is tied to the source path and Zig's global cache is rebuilt.
pub(super) const TARGET_CACHE_NAMES: [&[u8]; 2] = [b"incremental", b"zig-global-cache"];

/// What:
/// Directory names holding the reports of earlier test,
/// mutation and lint runs.
/// Why:
/// Those records are the wrapper's to leave out or copy,
/// and chromapm names none of them.
const RUN_RECORD_NAMES: [&[u8]; 4] = [
    b"mutants.out",
    b"mutants.out.old",
    b"playwright-report",
    b"test-results",
];

/// What:
/// The prefix the wrapper gives a private stage container.
/// Why:
/// Another add's payload is the wrapper's own state and not package state of this source.
const STAGE_PREFIX: &[u8] = b".cli-git-worktree-copy-";

/// What:
/// The folder below which the wrapper keeps its per-add trash directories.
/// Why:
/// A trash directory is named by forty lowercase hexadecimal digits there.
const TRASH_PARENT: &[u8] = b".claude/cli-git-trash";

/// What:
/// One entry of a directory listing as the rules see it.
/// Why:
/// The walk needs a child's name and whether it is a folder or a plain file.
pub(super) struct ListedEntry {
    /// The entry's own name as bytes.
    pub(super) name: Vec<u8>,
    /// Whether the entry is a folder.
    pub(super) is_dir: bool,
    /// Whether the entry is a plain file.
    pub(super) is_file: bool,
}

/// What:
/// The packages and versions one `Cargo.lock` text names.
/// Why:
/// A package folder outside the lock and a unit folder of an older version are left out.
pub(super) struct PackageLock {
    /// Every package name the lock lists.
    pub(super) names: std::collections::BTreeSet<String>,
    /// Every `name\0version` pair the lock lists.
    pub(super) versions: std::collections::BTreeSet<String>,
}

/// What:
/// Lists one folder's entries as names and kinds.
/// Why:
/// The walk and the Cargo scans all judge a folder from one listing.
pub(super) fn listed_entries(directory: &Path) -> std::io::Result<Vec<ListedEntry>> {
    let mut entries: Vec<ListedEntry> = Vec::new();
    for item in std::fs::read_dir(directory)? {
        let entry: std::fs::DirEntry = item?;
        let kind: std::io::Result<std::fs::FileType> = entry.file_type();
        let is_dir: bool = kind.as_ref().is_ok_and(|found| return found.is_dir());
        let is_file: bool = kind.as_ref().is_ok_and(|found| return found.is_file());
        entries.push(ListedEntry {
            name: entry.file_name().as_bytes().to_vec(),
            is_dir,
            is_file,
        });
    }
    return Ok(entries);
}

/// What:
/// Whether one entry name is one of the given names.
/// Why:
/// The rules compare short byte names,
/// and one helper serves every list.
pub(super) fn is_named(
    name: &[u8],
    names: &[&[u8]],
) -> bool {
    for candidate in names {
        if name == *candidate {
            return true;
        }
    }
    return false;
}

/// What:
/// The folder part of a relative path,
/// or the empty slice at the root.
/// Why:
/// A rule that looks at a parent folder and the sibling manifest needs it.
pub(super) fn parent_bytes(relative: &[u8]) -> &[u8] {
    let Some(at) = relative.iter().rposition(|byte| return *byte == b'/') else {
        return b"";
    };
    return &relative[..at];
}

/// What:
/// The last name of a relative path.
/// Why:
/// The rules judge a directory by its own name.
pub(super) fn file_name_bytes(relative: &[u8]) -> &[u8] {
    let Some(at) = relative.iter().rposition(|byte| return *byte == b'/') else {
        return relative;
    };
    return &relative[at + 1..];
}

/// What:
/// The full path of one relative path below the root.
/// Why:
/// A listing needs a filesystem path rather than the relative bytes.
pub(super) fn path_of(
    root: &Path,
    relative: &[u8],
) -> PathBuf {
    if relative.is_empty() {
        return root.to_path_buf();
    }
    return root.join(std::ffi::OsStr::from_bytes(relative));
}

/// What:
/// Appends one child's name to a relative path with a slash between them.
/// Why:
/// Every rule works on slash-separated relative paths.
pub(super) fn join_relative(
    parent: &[u8],
    name: &[u8],
) -> Vec<u8> {
    let mut joined: Vec<u8> = parent.to_vec();
    if !joined.is_empty() {
        joined.push(b'/');
    }
    joined.extend_from_slice(name);
    return joined;
}

/// What:
/// Whether one listed folder holds the wrapper's `.git` marker.
/// Why:
/// Another checkout below the folder stays the wrapper's and is not walked.
pub(super) fn holds_git_marker(entries: &[ListedEntry]) -> bool {
    return entries.iter().any(|entry| return entry.name == b".git");
}

/// What:
/// Whether a name has the shape of a wrapper trash directory.
/// Why:
/// Only forty lowercase hexadecimal digits name a trash the wrapper made.
fn is_trash_name(name: &[u8]) -> bool {
    if name.len() != 40 {
        return false;
    }
    for byte in name {
        if !(byte.is_ascii_digit() || (b'a'..=b'f').contains(byte)) {
            return false;
        }
    }
    return true;
}

/// What:
/// Whether a relative path is the wrapper's private stage or trash.
/// Why:
/// Neither is package state,
/// and both can hold a whole ignored copy.
pub(super) fn is_wrappers_private(relative: &[u8]) -> bool {
    let name: &[u8] = file_name_bytes(relative);
    if name.starts_with(STAGE_PREFIX) {
        return true;
    }
    return parent_bytes(relative) == TRASH_PARENT && is_trash_name(name);
}

/// What:
/// Whether a relative path is a run record the wrapper keeps.
/// Why:
/// The wrapper leaves those out or copies them by its own answer,
/// never this command's.
pub(super) fn is_run_record(relative: &[u8]) -> bool {
    let name: &[u8] = file_name_bytes(relative);
    if is_named(name, &RUN_RECORD_NAMES) {
        return true;
    }
    let components: Vec<&[u8]> = relative.split(|byte| return *byte == b'/').collect();
    let Some(last) = components.last() else {
        return false;
    };
    if *last == b".monochromatic"
        && components[..components.len() - 1].contains(&b"node_modules".as_slice())
    {
        return true;
    }
    if components.len() >= 2 {
        let parent: &[u8] = components[components.len() - 2];
        if (*last == b"cache" && parent == b".serena")
            || (*last == b"verification" && parent == b"target")
        {
            return true;
        }
    }
    return false;
}

/// What:
/// Whether a relative directory path matches a store,
/// cache or target-cache rule.
/// Why:
/// One scan of the components answers every name those rules compare.
pub(super) fn matches_cache_rule(relative: &[u8]) -> bool {
    let mut below_target: bool = false;
    for (index, component) in relative.split(|byte| return *byte == b'/').enumerate() {
        if is_named(component, &CACHE_NAMES) {
            return true;
        }
        if component == b".cache" && index > 0 {
            return true;
        }
        if below_target && is_named(component, &TARGET_CACHE_NAMES) {
            return true;
        }
        if component == b"target" {
            below_target = true;
        }
    }
    return false;
}
