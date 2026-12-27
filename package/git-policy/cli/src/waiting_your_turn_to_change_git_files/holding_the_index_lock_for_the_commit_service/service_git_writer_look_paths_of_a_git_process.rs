//! What:
//!  The path matching the look at live Git processes uses to decide whether a process works in this index's Git directory:
//!  canonical paths within the worktree,
//!  worktree roots from Git directories and `.git` pointer files,
//!  and the command arguments `-C`,
//!  `--git-dir` and `--work-tree`.
//! Why:
//!  A foreign repository or linked worktree holds its own Git directory,
//!  and a path outside this worktree may sit on a stopped mount,
//!  so a path is walked only after its text proves it is inside this worktree.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const matches = worksInThisGitDir(cwd, args, worktreeRoot, gitDir);
//! ```

/// What:
///  The reader of a `.git` pointer file that never waits on a pipe.
/// Why:
///  A linked worktree's `.git` file names its Git directory,
///  and a named pipe at that name must not hold a removal.
use crate::waits_logs_names_and_checksums_used_everywhere::opening_only_a_plain_file_and_keeping_the_exact_bytes_of_a_path::plain_file::{
    GIT_FILE_LIMIT,
    read_plain_file,
};
/// What:
///  A borrowed filesystem path and its owned sibling.
/// Why:
///  The repository's paths are built here and kept while the walk runs.
use std::path::{
    Path,
    PathBuf,
};
/// What:
///  The Unix byte view of an OS string.
/// Why:
///  A command argument and a path are matched as bytes,
///  so a name that is not UTF-8 is still compared whole.
use std::os::unix::ffi::OsStrExt;

/// What:
///  A path as the kernel reports it,
///  canonical where the filesystem can resolve it and as written otherwise.
/// Why:
///  A working directory from `/proc` is usually already resolved,
///  while a Git directory built from an index path may hold a symbolic link.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// canonicalOrSelf(path) // realpathSync(path) ?? path
/// ```
pub(crate) fn canonical_or_self(path: &Path) -> PathBuf {
    return std::fs::canonicalize(path).unwrap_or_else(|_| return path.to_path_buf());
}

/// What:
///  The worktree root whose Git directory is `git_dir`,
///  when it can be read from the Git directory itself.
/// Why:
///  A linked worktree's Git directory is not named `.git` below the worktree;
///  its `gitdir` file names the worktree's `.git` file,
///  whose parent is the root.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// worktreeRootOfGitDir(gitDir) // readFileSync(gitDir + '/gitdir').trim() -> dirname, else gitDir endsWith '.git' ? dirname : undefined
/// ```
pub(crate) fn worktree_root_of_git_dir(git_dir: &Path) -> Option<PathBuf> {
    let pointer: PathBuf = git_dir.join("gitdir");
    if let Ok(bytes) = read_plain_file(pointer.as_path(), GIT_FILE_LIMIT) {
        let text: String = String::from_utf8_lossy(bytes.as_slice()).trim().to_owned();
        let dotgit: PathBuf = PathBuf::from(text);
        return dotgit
            .parent()
            .map(|parent| return canonical_or_self(parent));
    }
    if git_dir.file_name() == Some(std::ffi::OsStr::new(".git")) {
        return git_dir.parent().map(|parent| return parent.to_path_buf());
    }
    return None;
}

/// What:
///  Whether `path` names this index's Git directory,
///  without walking a path outside this worktree.
/// Why:
///  A path from another repository may sit on a stopped mount,
///  so only its text is compared until it proves to be inside this worktree.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// namesThisGitDir(path, root, gitDir) // path === gitDir || (path.startsWith(root) && realpath(path) === gitDir)
/// ```
fn names_this_git_dir(
    path: &Path,
    worktree_root: Option<&Path>,
    git_dir: &Path,
) -> bool {
    if path == git_dir {
        return true;
    }
    let Some(root) = worktree_root else {
        return false;
    };
    if !path.starts_with(root) {
        return false;
    }
    return canonical_or_self(path) == git_dir;
}

/// What:
///  Whether `start` lies in this worktree and its nearest `.git` entry resolves to `git_dir`.
/// Why:
///  A linked worktree below this root has its own `.git` entry and its own Git directory;
///  only paths inside this root are walked,
///  so a foreign path never reaches the file system.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// nearestIsThisGitDir(start, root, gitDir) // walk ancestors from start to root for .git, compare realpath
/// ```
fn nearest_is_this_git_dir(
    start: &Path,
    worktree_root: Option<&Path>,
    git_dir: &Path,
) -> bool {
    let Some(root) = worktree_root else {
        return start == git_dir;
    };
    if !start.starts_with(root) {
        return false;
    }
    for ancestor in start.ancestors() {
        if let Some(found) = git_dir_of_worktree_root(ancestor) {
            return found == git_dir;
        }
        if ancestor == root {
            break;
        }
    }
    return false;
}

/// What:
///  The Git directory a worktree root names in its `.git` entry.
/// Why:
///  A linked worktree's `.git` file points at its own Git directory below the common one,
///  and only that directory is the identity of its index.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// gitDirOfWorktreeRoot(root) // realpathSync(root/.git) or gitdir pointer resolved
/// ```
fn git_dir_of_worktree_root(root: &Path) -> Option<PathBuf> {
    let dotgit: PathBuf = root.join(".git");
    let metadata: std::fs::Metadata = std::fs::symlink_metadata(dotgit.as_path()).ok()?;
    if metadata.is_dir() {
        return Some(canonical_or_self(dotgit.as_path()));
    }
    if !metadata.is_file() {
        return None;
    }
    let bytes: Vec<u8> = read_plain_file(dotgit.as_path(), GIT_FILE_LIMIT).ok()?;
    let mut end: usize = bytes.len();
    while end > 0 && (bytes[end - 1] == b'\r' || bytes[end - 1] == b'\n') {
        end -= 1;
    }
    let line: &[u8] = &bytes[..end];
    let named: &[u8] = line.strip_prefix(b"gitdir: ")?;
    let destination: PathBuf = root.join(std::ffi::OsStr::from_bytes(named));
    return Some(canonical_or_self(destination.as_path()));
}

/// What:
///  The path a command option value names,
///  resolved against the process's working directory.
/// Why:
///  Git accepts relative paths in `-C`,
///  `--git-dir` and `--work-tree`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// resolveOptionPath(cwd, bytes) // path.resolve(cwd, bytes)
/// ```
fn resolve_option_path(
    cwd: Option<&Path>,
    bytes: &[u8],
) -> Option<PathBuf> {
    let value: &Path = Path::new(std::ffi::OsStr::from_bytes(bytes));
    if value.is_absolute() {
        return Some(value.to_path_buf());
    }
    let base: &Path = cwd?;
    return Some(base.join(value));
}

/// What:
///  Whether one Git process uses this index's Git directory through its working directory or global path options.
/// Why:
///  A path only names this repository when its nearest `.git` entry resolves to this index's Git directory.
///  A linked worktree below a main checkout resolves to its own Git directory,
///  not the main one,
///  and a foreign path is compared by its text alone so it is never walked.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// worksInThisGitDir(cwd, args, worktreeRoot, gitDir) // cwd, -C, --work-tree, or --git-dir matches
/// ```
pub(crate) fn works_in_this_git_dir(
    cwd: Option<&Path>,
    arguments: &[u8],
    worktree_root: Option<&Path>,
    git_dir: &Path,
) -> bool {
    if let Some(directory) = cwd
        && nearest_is_this_git_dir(directory, worktree_root, git_dir)
    {
        return true;
    }
    let parts: Vec<&[u8]> = arguments
        .split(|byte| return *byte == 0)
        .filter(|part| return !part.is_empty())
        .collect();
    let mut index: usize = 1;
    while index < parts.len() {
        let argument: &[u8] = parts[index];
        if argument == b"--" {
            break;
        }
        if argument == b"-C" || argument == b"--work-tree" {
            let Some(value) = parts.get(index + 1) else {
                break;
            };
            if let Some(path) = resolve_option_path(cwd, value)
                && nearest_is_this_git_dir(path.as_path(), worktree_root, git_dir)
            {
                return true;
            }
            index += 2;
            continue;
        }
        if argument == b"--git-dir" {
            let Some(value) = parts.get(index + 1) else {
                break;
            };
            if let Some(path) = resolve_option_path(cwd, value)
                && names_this_git_dir(path.as_path(), worktree_root, git_dir)
            {
                return true;
            }
            index += 2;
            continue;
        }
        if let Some(value) = argument.strip_prefix(b"-C")
            && !value.is_empty()
        {
            if let Some(path) = resolve_option_path(cwd, value)
                && nearest_is_this_git_dir(path.as_path(), worktree_root, git_dir)
            {
                return true;
            }
            index += 1;
            continue;
        }
        if let Some(value) = argument.strip_prefix(b"--work-tree=") {
            if let Some(path) = resolve_option_path(cwd, value)
                && nearest_is_this_git_dir(path.as_path(), worktree_root, git_dir)
            {
                return true;
            }
            index += 1;
            continue;
        }
        if let Some(value) = argument.strip_prefix(b"--git-dir=") {
            if let Some(path) = resolve_option_path(cwd, value)
                && names_this_git_dir(path.as_path(), worktree_root, git_dir)
            {
                return true;
            }
            index += 1;
            continue;
        }
        if argument == b"-c"
            || argument == b"--namespace"
            || argument == b"--config-env"
            || argument == b"--super-prefix"
        {
            index += 2;
            continue;
        }
        if argument.starts_with(b"-") {
            index += 1;
            continue;
        }
        break;
    }
    return false;
}
