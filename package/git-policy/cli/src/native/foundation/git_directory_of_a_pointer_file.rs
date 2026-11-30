//! What:
//!  The Git directory a worktree's `.git` pointer file names,
//!  read by Git's own rule for that file.
//! Why:
//!  A linked worktree keeps no Git directory of its own:
//!  its `.git` is a plain file holding one line,
//!  `gitdir: <path>`,
//!  which is how Git finds the administrative directory of a worktree made with `git worktree add`,
//!  and how a checkout made with `git init --separate-git-dir` finds the one it was given.
//!  Git's reader checks the eight bytes `gitdir: `,
//!  then removes every carriage return and line feed at the file's end and keeps the bytes before them
//!  (`read_gitfile_raw`, `setup.c:1045` to `setup.c:1053` of Git 2.56.1,
//!  whose reader `read_gitfile_gently` calls it at `setup.c:971`),
//!  as these four statements of that function say:
//!
//!  ```text
//!  if (!starts_with(buf, "gitdir: ")) error_code = READ_GITFILE_ERR_INVALID_FORMAT;
//!  while (buf[len - 1] == '\n' || buf[len - 1] == '\r') len--;
//!  if (len < 9) error_code = READ_GITFILE_ERR_NO_PATH;
//!  strbuf_add(contents, buf+8, len-8);
//!  ```
//!
//!  So a directory whose name ends in a space is the directory Git names,
//!  a name that holds a newline is whole,
//!  and a name that ends in a tab keeps it.
//!  A reader that trimmed the whitespace Git keeps answered a path Git does not name
//!  (issue 6411,
//!  and the six readers `git_directory_of_a_pointer_file_tests.rs` lists).
//!  The writer beside that reader writes exactly those bytes:
//!  `write_worktree_linking_files` writes `gitdir: %s` (`worktree.c:1130` and `worktree.c:1133` of Git 2.56.1)
//!  through `write_file`, which ends the line with the one line feed Git's reader takes off again
//!  (`strbuf_complete_line`, `wrapper.c:778`).
//!  `git init --separate-git-dir` writes the same shape at `setup.c:2711`.
//!  The name is kept as bytes rather than as text,
//!  because a Git directory whose own path is no UTF-8 is still the directory the file names.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const directory = directoryNamedBy(worktree, readFileSync(join(worktree, '.git'))); // undefined where Git refuses the file
//! ```

/// What:
///  `std::ffi::OsStr` is borrowed operating-system text, which one part of a path is made of;
///  its siblings are `str`,
///  which holds UTF-8 text alone,
///  and `OsString`,
///  the owned version.
/// Why:
///  The file names a directory by bytes,
///  and a directory whose name is no UTF-8 text is still the one a command works in.
use std::ffi::OsStr;

/// What:
///  `std::os::unix::ffi::OsStrExt` is the Unix extension that builds an `OsStr` from bytes (`OsStr::from_bytes`),
///  where `String::from_utf8` refuses bytes that are no text.
/// Why:
///  It is the one place the bytes the file holds become a path part without asking whether they are text.
use std::os::unix::ffi::OsStrExt;

/// What:
///  `std::path::Path` is a borrowed filesystem path of raw OS bytes,
///  and `PathBuf` is its owned sibling a function returns.
/// Why:
///  The answer is a path this function builds and hands back,
///  so it owns it.
use std::path::{
    Path,
    PathBuf,
};

/// What:
///  The bytes every pointer file opens with, which Git requires and takes off before the path.
/// Why:
///  Git refuses a file that does not start with these exact eight bytes (`read_gitfile_raw`),
///  so a reader that accepts another spelling answers a directory Git names not at all.
const PREFIX: &[u8] = b"gitdir: ";

/// What:
///  The directory the worktree's `.git` pointer file's bytes name,
///  absolute whether the file writes it absolute or relative to the worktree that holds it,
///  or nothing when Git would refuse the file.
/// Why:
///  Every reader of that file asks this one question,
///  and each wrote the trimming again:
///  six of them trimmed whitespace Git keeps,
///  which answered a directory that is not the one Git uses
///  (issue 6411).
///  A relative name is resolved against the worktree,
///  which is the directory the file stands in,
///  as Git resolves it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function directoryNamedBy(worktree: string, pointer: Buffer): string | undefined
/// ```
pub(crate) fn directory_named_by(
    worktree: &Path,
    pointer: &[u8],
) -> Option<PathBuf> {
    // What:     the bytes after `gitdir: `, with Git's line endings at the end taken off.
    // Why:      Git checks nothing else in the file, so neither does this.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const named = namedBy(pointer);
    // ```
    let named: &[u8] = named_by(pointer)?;
    // What:     the path those bytes spell, built without a text conversion that a name outside UTF-8 would fail.
    // Why:      a Git directory whose name is no UTF-8 text still names the directory a command works in.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const namedPath = Buffer.from(named);
    // ```
    let named_path: PathBuf = PathBuf::from(OsStr::from_bytes(named));
    // What:     an absolute name is the answer itself, and Git prefixes only a relative one with the file's directory.
    // Why:      joining the worktree onto an absolute path is the same path, but saying which one this is keeps the rule
    //           Git's.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return isAbsolute(namedPath) ? namedPath : join(worktree, namedPath);
    // ```
    if named_path.is_absolute() {
        return Some(named_path);
    }
    return Some(worktree.join(named_path));
}

/// What:
///  The bytes a pointer file names, with Git's own ending taken off,
///  or nothing when the file is no pointer Git reads.
/// Why:
///  Git's reader is this function and nothing else:
///  the eight bytes `gitdir: `,
///  then every carriage return and line feed at the end removed,
///  and a name with nothing left of it is `READ_GITFILE_ERR_NO_PATH`.
///  A file whose bytes hold a newline in the middle names a path with that newline in it,
///  because Git removes only the ones at the end.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function namedBy(pointer: Buffer): Buffer | undefined {
///   if (!pointer.subarray(0, 8).equals(Buffer.from('gitdir: '))) return undefined;
///   let end = pointer.length;
///   while (end > 8 && (pointer[end - 1] === 10 || pointer[end - 1] === 13)) end--;
///   const named = pointer.subarray(8, end);
///   return named.length === 0 ? undefined : named;
/// }
/// ```
fn named_by(pointer: &[u8]) -> Option<&[u8]> {
    // What:     everything after the eight bytes Git requires, and nothing when the file does not open with them.
    // Why:      a file Git refuses names no directory, and the caller answers nothing rather than a guessed path.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const rest = pointer.subarray(8); // undefined when the file does not start with 'gitdir: '
    // ```
    let rest: &[u8] = pointer.strip_prefix(PREFIX)?;
    // What:     where the name ends: just past its last byte that is neither a carriage return nor a line feed.
    // Why:      these two bytes are the whole of what Git removes, so a space or a tab at the end stays part of the name.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // let end = rest.length;
    // while (end > 0 && (rest[end - 1] === 10 || rest[end - 1] === 13)) end--;
    // ```
    let mut end: usize = rest.len();
    while end > 0 && (rest[end - 1] == b'\r' || rest[end - 1] == b'\n') {
        end -= 1;
    }
    // What:     the name itself, lent from the bytes read rather than copied.
    // Why:      the caller builds a path from it at once, so one copy of the file's bytes is enough.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const named = rest.subarray(0, end);
    // ```
    let named: &[u8] = &rest[..end];
    // What:     an empty name is no name, which is Git's `READ_GITFILE_ERR_NO_PATH`.
    // Why:      `gitdir:` and a line feed alone would otherwise name the worktree itself, a directory Git never names.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return named.length === 0 ? undefined : named;
    // ```
    if named.is_empty() {
        return None;
    }
    return Some(named);
}

/// The rule is controlled in the test module.
#[cfg(test)]
#[path = "git_directory_of_a_pointer_file_tests.rs"]
mod tests;
