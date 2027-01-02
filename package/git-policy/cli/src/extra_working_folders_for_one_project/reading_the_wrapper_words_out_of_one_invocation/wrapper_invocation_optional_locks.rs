//! What:
//!  The subcommands of Git that take no lock,
//!  and whether an invocation disabled them.
//! Why:
//!  A command that writes none of Git's locks needs no sweep of them before it starts.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const disabled = optionalLocksAreDisabled(environment);
//! ```

/// Operating-system text of raw bytes.
use std::ffi::OsString;
/// The boolean spellings a Git setting accepts.
use crate::running_the_real_git_program::reading_one_git_setting_the_way_git_reads_it::config_snapshot_value_conversions::canonical_bool;

/// What:
///  The subcommands of Git that take no lock of the repository a command runs in,
///  so no lock of theirs can have been left behind by a killed command.
/// Why:
///  The wrapper's start clears the locks a killed command left,
///  and that pass costs what the repository holds:
///  a walk of its Git directories and one reading of its record folder.
///  These commands write neither the index,
///  nor a reference,
///  nor `HEAD`,
///  nor `packed-refs`,
///  nor the shallow file,
///  nor the list of the reftable backend's tables,
///  which are the locks that pass exists for,
///  so a command of theirs neither meets one of them nor leaves one,
///  and the pass buys it nothing.
///  Measured on a disposable fixture with its index stat-dirty,
///  under `strace --follow-forks` and real Git 2.56.1,
///  each word below opened no path ending in `.lock`,
///  where `git status --short`,
///  `git diff` and `git add` opened `.git/index.lock`
///  and `git commit` also opened `.git/HEAD.lock` and `.git/refs/heads/main.lock`
///  (`doc/which-forwarded-commands-take-no-lock.md`,
///  which names each word's own source).
///  Each of Git 2.56.0's own files for these words holds no occurrence of the word `lock` at all
///  (`repos/git/git@v2.56.0`:
///  `builtin/blame.c`,
///  `builtin/cat-file.c`,
///  `builtin/for-each-ref.c`,
///  `builtin/grep.c`,
///  `builtin/log.c`,
///  `builtin/ls-tree.c`,
///  `builtin/merge-base.c`,
///  `builtin/rev-list.c`,
///  `builtin/rev-parse.c` and `version.c`).
///  A word whose command has a form that writes is not here at all:
///  `git symbolic-ref HEAD` reads and `git symbolic-ref HEAD refs/heads/x` writes,
///  `git describe --dirty` takes the index lock where `git describe` does not
///  (`builtin/describe.c`,
///  `repo_hold_locked_index`),
///  and none of them is skipped.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const SUBCOMMANDS_THAT_TAKE_NO_LOCK = ['blame', 'cat-file', 'for-each-ref', 'grep', 'log', 'ls-tree', 'merge-base', 'rev-list', 'rev-parse', 'show', 'version'];
/// ```
pub(super) const SUBCOMMANDS_THAT_TAKE_NO_LOCK: [&[u8]; 11] = [
    // `git blame`: reads one file's history and lines, and writes no file of the repository.
    b"blame",
    // `git cat-file`: reads one object or one object's type, and writes the object store never.
    b"cat-file",
    // `git for-each-ref`: lists references, and takes no reference lock to do it.
    b"for-each-ref",
    // `git grep`: searches tracked files or objects, and takes no lock of the repository.
    b"grep",
    // `git log`: walks commits, and writes no file of the repository.
    b"log",
    // `git ls-tree`: prints one tree's entries, and writes nothing.
    b"ls-tree",
    // `git merge-base`: finds the common ancestor of two commits, and writes nothing.
    b"merge-base",
    // `git rev-list`: walks commits and prints them, and writes nothing.
    b"rev-list",
    // `git rev-parse`: reads a name and prints what it names, and writes nothing.
    b"rev-parse",
    // `git show`: prints one object, and writes nothing.
    b"show",
    // `git version`: prints the version, and reads no repository at all.
    b"version",
];

/// What:
///  Whether Git received a single false value for its optional locks switch.
/// Why:
///  An editor can request a read-only status through the environment.
///  An absent or malformed value cannot prove that the command skips the lock.
///  A duplicate could resolve differently when forwarded through a child process.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const disabled = values.length === 1 && canonicalBool(values[0]) === false;
/// ```
pub(super) fn optional_locks_are_disabled(environment: &[(OsString, OsString)]) -> bool {
    let mut value: Option<&OsString> = None;
    for (name, setting) in environment {
        if name == "GIT_OPTIONAL_LOCKS" {
            if value.is_some() {
                return false;
            }
            value = Some(setting);
        }
    }
    let Some(setting) = value else {
        return false;
    };
    return canonical_bool(Some(setting.as_encoded_bytes())) == Some(false);
}
