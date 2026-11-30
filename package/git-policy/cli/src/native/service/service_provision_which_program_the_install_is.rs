//! What:
//!  Which file the installed wrapper is,
//!  for the repository the command runs in:
//!  the file the toolchain's launcher record names,
//!  or nothing where no such record is known.
//! Why:
//!  A program that is not the installed wrapper says one line when it moves the link this account's commit service is
//!  started from (`service_provision_the_line_a_program_that_is_not_the_install_says.rs`,
//!  the owner's answer of 2026-11-30 in
//!  `doc/decision/owner-answers-of-2026-11-29-the-zram-rule-mvm-backends-the-old-nvme-and-memory-tests.md`),
//!  and it can say that only by comparing itself with the file the account's install runs.
//!  `mpm-shadow` writes one record beside every launcher it installs,
//!  and the record's `real` field names the binary the toolchain's `current` link points at
//!  (`package/mpm-shadow/cli/src/toolchain/launcher.rs`,
//!  `LaunchRecord::real` and `render_record`).
//!  The toolchain's daily update owns that install and that link,
//!  the owner's answer of 2026-11-28
//!  (`doc/decision/owner-answers-of-2026-11-28-guests-swap-drives-removal-and-releases.md`,
//!  "The AppArmor rules follow the toolchain's launcher for the wrapper").
//!  The record read is the one of the checkout whose worktree the command runs in,
//!  found from the worktree's own Git directory and with no process started:
//!  Git's directory of a linked worktree is `<common>/worktrees/<name>`,
//!  and its `gitdir` file names that worktree's own `.git`,
//!  while a main worktree's Git directory is `<root>/.git` itself.
//!  No install is known,
//!  and then nothing is said,
//!  where none of that holds:
//!  a command outside a repository,
//!  a bare repository,
//!  a Git directory a `--separate-git-dir` put elsewhere,
//!  a checkout whose launcher folder no install made (a fresh clone,
//!  the container gate's tree),
//!  and a record that is not this tool's or that holds no `real`.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const install = installTheRecordNames(gitDir); // undefined: no install is known
//! ```

/// What:
///  The folder a checkout keeps the toolchain's launchers and their records in,
///  relative to the checkout's root (`package/mpm-shadow/cli/src/toolchain/launcher.rs`,
///  which writes a record beside the launcher it installs).
///       `&str` is borrowed text compiled into the program;
///       the sibling `String` would own a copy nothing needs.
/// Why:
///   The record sits beside a launcher of the checkout's own,
///  so the checkout's root is all a reader needs to find the file.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const LAUNCHERS = '.cache/toolchain-launchers';
/// ```
const LAUNCHERS: &str = ".cache/toolchain-launchers";

/// What:
///  The key of a launcher record that names the binary the install runs.
/// Why:
///   It is the field `mpm-shadow` writes the `current` link's target into,
///  and the one field this module needs.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const REAL_KEY = 'real';
/// ```
const REAL_KEY: &str = "real";

/// What:
///  The name Git gives a worktree's own Git directory inside the worktree's root.
/// Why:
///   A main worktree's Git directory is that folder,
///  and its parent is the root whose launcher record this module reads.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const GIT_DIR_NAME = '.git';
/// ```
const GIT_DIR_NAME: &str = ".git";

/// What:
///  The name of the file a linked worktree's Git directory keeps,
///  which holds the path of that worktree's own `.git`.
/// Why:
///   It is Git's own record of where the worktree is,
///  so the root is read from it rather than guessed from a path shape.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const POINTER_NAME = 'gitdir';
/// ```
const POINTER_NAME: &str = "gitdir";

/// What:
///  The file the toolchain's launcher record of this repository names,
///  which is the installed wrapper,
///  or nothing when no install is known here.
/// Why:
///  It is what a program compares itself with to know whether it may say that it is not the install;
///  an answer of nothing keeps a command quiet rather than guessing an install.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function installTheRecordNames(gitDir: string): string | undefined
/// ```
pub(crate) fn install_the_record_names(git_dir: &std::path::Path) -> Option<std::path::PathBuf> {
    // What: The root of the checkout the command runs in, from the worktree's own Git directory.
    // Why:  The record sits under that root, and a Git directory names no record by itself.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const root = checkoutRootOf(gitDir); if (root === undefined) return undefined;
    // ```
    let root: std::path::PathBuf = checkout_root_of(git_dir)?;
    // What: The record's path, and its bytes read bounded and without following a link
    //       (`crate::plain_file`, the reader every record beside a checkout goes through).
    // Why:  A record is a few hundred bytes and any process that may write the folder may replace it,
    //       so the type comes from the open handle and a huge file is refused rather than read whole.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const bytes = readPlainFile(recordOf(root), SMALL_FILE_LIMIT); if (!bytes) return undefined;
    // ```
    let bytes: Vec<u8> = crate::plain_file::read_plain_file(
        record_of(root.as_path()).as_path(),
        crate::plain_file::SMALL_FILE_LIMIT,
    )
    .ok()?;
    // What: A record of another tool, and bytes that are no record at all, name no install of this wrapper.
    // Why:  The launcher folder holds one record per tool,
    //       and the tool's id is what tells them apart (`crate::real_git_candidate::record_names_this_wrapper`).
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (!recordNamesThisWrapper(bytes, undefined)) return undefined;
    // ```
    if !crate::real_git_candidate::record_names_this_wrapper(bytes.as_slice(), None) {
        return None;
    }
    // What: The record as JSON, and the text of its `real` field.
    // Why:  The field is the only part of the record this module reads,
    //       and `serde_json` is what wrote it (`package/mpm-shadow/cli/src/toolchain/launcher.rs`).
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const real = JSON.parse(bytes.toString())['real']; if (typeof real !== 'string') return undefined;
    // ```
    let parsed: serde_json::Value = serde_json::from_slice(bytes.as_slice()).ok()?;
    let real: &str = parsed.get(REAL_KEY).and_then(serde_json::Value::as_str)?;
    // What: The install as a path; `PathBuf` owns the path it was built from (sibling `&Path` borrows one that ends here).
    // Why:  The caller compares it with its own executable after this record's bytes are gone.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return real;
    // ```
    return Some(std::path::PathBuf::from(real));
}

/// What:
///  The record of this tool inside a checkout's launcher folder.
/// Why:
///  The name is the tool's crate name and the record's suffix,
///  which is how `mpm-shadow` names the file beside the launcher it writes.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const recordOf = (root: string) => join(root, LAUNCHERS, `${crateName}.launch`);
/// ```
fn record_of(root: &std::path::Path) -> std::path::PathBuf {
    // What: `OsString` is operating-system text of raw bytes (sibling `String` must be UTF-8); `push` appends the suffix.
    // Why:  The launcher record's name is built the way the install builds it, from the tool's own name.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const name = crateName + LAUNCH_RECORD_SUFFIX;
    // ```
    let mut name: std::ffi::OsString = std::ffi::OsString::from(env!("CARGO_PKG_NAME"));
    name.push(crate::real_git_candidate::LAUNCH_RECORD_SUFFIX);
    // What: The folder of launchers under the root, and the record's name inside it.
    // Why:  One join names the file the install writes and this module reads.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return join(root, LAUNCHERS, name);
    // ```
    return root.join(LAUNCHERS).join(name);
}

/// What:
///  The root of the checkout a worktree's Git directory belongs to,
///  or nothing when the file system does not tie the two.
/// Why:
///   A linked worktree's Git directory keeps Git's own pointer to that worktree's `.git`,
///  and a main worktree's Git directory is `<root>/.git`;
///  anything else (a bare repository,
///  a separate Git directory) names no checkout,
///  and a guess there would read another repository's record.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function checkoutRootOf(gitDir: string): string | undefined
/// ```
fn checkout_root_of(git_dir: &std::path::Path) -> Option<std::path::PathBuf> {
    // What: The path a linked worktree's Git directory points at, which is that worktree's own `.git`.
    // Why:  Its parent is the checkout's root, and it is Git's answer rather than a path shape.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const pointer = pointerOfALinkedWorktree(gitDir); if (pointer) return dirname(pointer);
    // ```
    if let Some(pointer) = pointer_of_a_linked_worktree(git_dir) {
        return pointer.parent().map(std::path::Path::to_path_buf);
    }
    // What: Otherwise only a folder named `.git` is a checkout's own Git directory, and its parent is the root.
    // Why:  A bare repository and a separate Git directory keep another name or another place,
    //       and both must answer nothing rather than another checkout's record.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return basename(gitDir) === GIT_DIR_NAME ? dirname(gitDir) : undefined;
    // ```
    if git_dir
        .file_name()
        .is_some_and(|name| return name == GIT_DIR_NAME)
    {
        return git_dir.parent().map(std::path::Path::to_path_buf);
    }
    return None;
}

/// What:
///  The path the file `<git_dir>/gitdir` holds,
///  or nothing when there is no such readable file.
/// Why:
///   It is Git's own record of the worktree a linked worktree's Git directory serves,
///  written as one pathname and a line break
///  (`/home/user/Monochromatic/.git/worktrees/<name>/gitdir` holds one path and no prefix,
///  unlike the worktree's own `.git` file,
///  whose line starts `gitdir: `),
///  and that path may be relative.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function pointerOfALinkedWorktree(gitDir: string): string | undefined
/// ```
fn pointer_of_a_linked_worktree(git_dir: &std::path::Path) -> Option<std::path::PathBuf> {
    // The bytes of a pointer are read at the bound a worktree's `.git` is read at, and the path need not be text.
    use std::os::unix::ffi::OsStrExt as _;
    // What: The bytes of the pointer file, read bounded and without waiting on a name that is not a plain file.
    // Why:  The file is one line; a named pipe or a huge file at that name is nothing this read may wait for or hold.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const bytes = readPlainFile(join(gitDir, POINTER_NAME), SMALL_FILE_LIMIT); if (!bytes) return undefined;
    // ```
    let bytes: Vec<u8> = crate::plain_file::read_plain_file(
        git_dir.join(POINTER_NAME).as_path(),
        crate::plain_file::SMALL_FILE_LIMIT,
    )
    .ok()?;
    // What: The one pathname Git wrote, without its terminating line feed (`trim_ascii_end` borrows the bytes it reads).
    // Why:  A trailing newline is Git's line ending and no part of the path it names.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const named = bytes.toString().trimEnd();
    // ```
    let named: &[u8] = bytes.trim_ascii_end();
    // What: Nothing where the line is empty, which is no path and no root.
    // Why:  An empty line joined onto the Git directory would name the Git directory itself as the worktree.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (named.length === 0) return undefined;
    // ```
    if named.is_empty() {
        return None;
    }
    // What: The path as operating-system text, built from the bytes Git wrote (`OsStr::from_bytes`).
    // Why:  A worktree whose path is not UTF-8 must name its own root like any other, and `String` would refuse it.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const path = Buffer.from(named).toString();
    // ```
    let path: std::path::PathBuf = std::path::PathBuf::from(std::ffi::OsStr::from_bytes(named));
    // What: Git's relative pointer is read from the Git directory it sits in; an absolute one stands as written.
    // Why:  Git writes either, and a relative path joined anywhere else would name another file.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return isAbsolute(path) ? path : join(gitDir, path);
    // ```
    return Some(if path.is_absolute() {
        path
    } else {
        git_dir.join(path)
    });
}

/// Controls for which file the install is stay out of the release executable.
#[cfg(test)]
#[path = "service_provision_which_program_the_install_is_tests.rs"]
mod tests;
