//! What:
//!  Pathnames as Git prints them:
//! one answer with its one terminator removed,
//! a pathname from the bytes of it,
//! the bytes of a file without the line breaks Git strips at their end,
//! and every value of `core.hooksPath` with the scope it came from,
//! with the answer whether such a value is one of the wrapper's own.
//! Why:
//!   A pathname is a byte string,
//! and a configured directory whose name holds a line feed or bytes that are not UTF-8
//!  is still a directory Git runs hooks in;
//! reading them as lines lost both,
//! and the listing of a path-valued key needs
//!  its scopes to tell the wrapper's own override from the person's.
//!  The report and its location questions share these,
//! and they are a file of their own so the report's own file stays within the package's size limit.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const value = withoutTheTerminator(await git(args)); const dir = pathAnswer(value);
//! ```

/// How the wrapper names its own data folder inside a Git directory,
///  and whether an identifier is one of its transaction names.
use crate::waits_logs_names_and_checksums_used_everywhere::saving_files_so_a_crash_leaves_no_half_file::random_names::is_canonical_uuid;
use crate::waits_logs_names_and_checksums_used_everywhere::every_name_this_program_answers_to_and_keeps_on_disk::wrapper_names_old_and_new::DATA_FOLDER;
/// The absent hooks directory the wrapper's own overrides use.
use crate::waits_logs_names_and_checksums_used_everywhere::the_hooks_off_arguments_and_the_request_and_reply_of_one_git_run::hooks_off::NO_HOOKS_DIRECTORY;
/// The two names the wrapper's shadow hooks-off path spells.
use crate::waits_logs_names_and_checksums_used_everywhere::naming_a_hidden_git_folder_and_the_requests_that_run_git_inside_it::shadow_git::{
    SHADOW_NO_HOOKS_NAME,
    SHADOW_ROOT_NAME,
};
/// `OsStr` is operating-system text;
/// `Path` is a borrowed filesystem path,
/// and `PathBuf` one owned and built from bytes here.
use std::ffi::OsStr;
use std::path::{
    Path,
    PathBuf,
};

/// The scope of a value that reaches Git as a `-c` option or through `GIT_CONFIG_PARAMETERS`,
/// which is the only place the wrapper's own overrides come from.
const COMMAND_SCOPE: &str = "command";

/// What:
///  One answer without the single line feed Git ends it with.
/// Why:
///   Exactly one line feed is the terminator;
/// a pathname that ends with a line feed of its own keeps it,
///  which trimming every trailing line feed threw away.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// bytes.endsWith('\n') ? bytes.slice(0, -1) : bytes
/// ```
pub(crate) fn without_the_terminator(answer: &[u8]) -> &[u8] {
    return match answer.strip_suffix(b"\n".as_slice()) {
        Some(body) => body,
        None => answer,
    };
}

/// What:
///  The bytes of a file Git wrote,
/// without the line breaks Git takes from their end.
/// Why:
///   Git's own reader of a `gitdir:` pointer (`read_gitfile_raw` in `setup.c`)
///  removes every trailing carriage return and line feed and nothing else,
/// so a directory whose name ends in a space is the directory the pointer names,
///  and taking more named a directory that does not exist.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// bytes.subarray(0, bytes.length - (/[\r\n]*$/.exec(bytes.toString('latin1'))?.[0].length ?? 0))
/// ```
pub(crate) fn without_trailing_newlines(bytes: &[u8]) -> &[u8] {
    let mut end: usize = bytes.len();
    while end > 0 && (bytes[end - 1] == b'\n' || bytes[end - 1] == b'\r') {
        end -= 1;
    }
    return &bytes[..end];
}

/// What:
///  A pathname from the bytes Git printed for it.
/// Why:
///   A pathname is a byte string here,
/// so a directory whose name is not UTF-8 is scanned like any other,
///  as Git runs the hooks in it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// Buffer.from(bytes); // Node pathnames are byte strings
/// ```
#[cfg(unix)]
pub(crate) fn path_answer(bytes: &[u8]) -> PathBuf {
    use std::os::unix::ffi::OsStrExt;
    return PathBuf::from(std::ffi::OsStr::from_bytes(bytes));
}

/// What:
///  A pathname from the bytes Git printed for it,
/// for a platform that spells pathnames in text.
/// Why:
///   Refusing a pathname Git named would hide a directory it runs hooks in,
/// and naming it approximately is
///  better than not looking at all.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// new TextDecoder().decode(bytes);
/// ```
#[cfg(not(unix))]
pub(crate) fn path_answer(bytes: &[u8]) -> PathBuf {
    return PathBuf::from(String::from_utf8_lossy(bytes).into_owned());
}

/// What:
///  Whether one byte of the listing is the NUL that ends a record.
/// Why:
///   The listing is split at that byte,
/// and the split takes a named rule rather than a closure that captures
///  nothing.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const isANulByte = (byte: number) => byte === 0;
/// ```
fn is_a_nul_byte(byte: &u8) -> bool {
    return *byte == 0;
}

/// What:
///  Whether a `core.hooksPath` value is one of the wrapper's own hooks-off values.
/// Why:
///   Every real Git the wrapper starts carries `core.hooksPath=/dev/null/cli-git-no-hooks`,
/// and its shadow commands carry `<git-common-dir>/monochromatic-git-policy-cli/shadow/<transaction>/no-hooks`;
/// a Git child that reads `GIT_CONFIG_PARAMETERS` sees them as `-c` values.
///  A command such as `git commit` run by such a child must not warn about a path the user never chose.
///  The predicate reads a value of the key this file is about,
/// so it stands beside the listing that asks it rather than in the file that words the warning.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// value === NO_HOOKS_DIRECTORY || /\/monochromatic-git-policy-cli\/shadow\/[0-9a-f-]{36}\/no-hooks$/.test(value)
/// ```
pub fn is_wrapper_hooks_path(
    scope: &str,
    value: &str,
) -> bool {
    // A value a configuration file holds is somebody's choice, whatever it spells; the wrapper writes no configuration,
    // so only a value that reached Git as a `-c` option or through the environment is its own.
    if scope != COMMAND_SCOPE {
        return false;
    }
    if value == NO_HOOKS_DIRECTORY {
        return true;
    }
    let path: &Path = Path::new(value);
    let Some(name) = path.file_name().and_then(OsStr::to_str) else {
        return false;
    };
    if name != SHADOW_NO_HOOKS_NAME {
        return false;
    }
    let Some(shadow) = path.parent() else {
        return false;
    };
    let Some(identifier) = shadow.file_name().and_then(OsStr::to_str) else {
        return false;
    };
    if !is_canonical_uuid(identifier) {
        return false;
    }
    let Some(root) = shadow.parent() else {
        return false;
    };
    if root.file_name() != Some(OsStr::new(SHADOW_ROOT_NAME)) {
        return false;
    }
    // The folder above `shadow` is the wrapper's own data folder inside the Git directory, whose name this build knows.
    // A path that merely ends in `shadow/<transaction>/no-hooks` belongs to whoever made it.
    return match root.parent().and_then(Path::file_name) {
        Some(folder) => {
            folder == OsStr::new(DATA_FOLDER.current) || folder == OsStr::new(DATA_FOLDER.earlier)
        }
        None => false,
    };
}

/// What:
///  The `core.hooksPath` directory the person configured,
/// when Git reports one that is not the wrapper's own.
/// Why:
///   Git reports every value of the key and the last one wins,
/// and a command-scope entry the wrapper injected travels into a child
///  Git,
/// so the wrapper's own hooks-off directory is last in a run inside one.
/// The person's value is the last one that
///  is not the wrapper's,
/// an empty one names no directory,
/// and a value that cannot be decoded is not read.
///   The values are read from the NUL-delimited listing Git was asked for:
/// a directory whose name holds a line break
///  is one value,
/// and splitting on line breaks read it as two,
/// the second of which named a directory the person
///  never chose.
///  Each record is `scope NUL value NUL`,
/// so the wrapper's own override is recognised by the scope it came from
/// (`is_wrapper_hooks_path`)
///  and a file that merely spells that path stays the person's.
///  A record that is not UTF-8 is no value the wrapper wrote,
/// and it names a directory Git runs,
/// so it  is kept as the bytes it arrived as.
///  An empty value is the person's own reset,
/// so it answers no directory.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const records = (await git(['config', '--type=path', '--null', '--show-scope', '--get-all', 'core.hooksPath'])).split('\0').slice(0, -1);
/// for (let at = 0; at + 1 < records.length; at += 2) if (!isWrapperHooksPath(records[at], records[at + 1])) chosen = records[at + 1];
/// ```
pub(crate) fn configured_hooks_directory(listing: &[u8]) -> Option<PathBuf> {
    // Git terminates every record with a NUL, so the empty piece after the last one is no record of its own.
    let body: &[u8] = match listing.strip_suffix(0u8.to_be_bytes().as_slice()) {
        Some(rest) => rest,
        None => listing,
    };
    if body.is_empty() {
        return None;
    }
    let mut chosen: Option<PathBuf> = None;
    let mut fields = body.split(is_a_nul_byte);
    while let (Some(scope), Some(value)) = (fields.next(), fields.next()) {
        let scope_text: &str = std::str::from_utf8(scope).unwrap_or_default();
        let wrapper_wrote_it: bool = match std::str::from_utf8(value) {
            Ok(text) => is_wrapper_hooks_path(scope_text, text),
            Err(_) => false,
        };
        if wrapper_wrote_it {
            continue;
        }
        chosen = Some(path_answer(value));
    }
    // An empty value is the person's own reset and names no directory, so it is no answer at all.
    return match chosen {
        Some(value) if value.as_os_str().is_empty() => None,
        other => other,
    };
}
