//! What:
//!  Whether the worktree holds something other than its index entry at a path an index mark hides:
//!  a link's target,
//!  a regular file's bytes,
//!  and the executable bit the index records when the repository's `core.filemode` says Git reads it.
//! Why:
//!  `git status` does not compare the worktree copy of an entry the index marks assume-unchanged or skip-worktree,
//!  so this reading decides every comparison the discarding guard makes behind such a mark,
//!  and a form that writes the path would leave the person's bytes or mode nowhere.
//!  A restored modification time proves nothing about bytes,
//!  and Git hashes bytes alone,
//!  so the mode is compared here from the worktree file's own permissions.
//!  Where `core.filemode` is false Git reads no mode difference and a forced form leaves the bit alone,
//!  so the mode is not compared there.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // await entryHoldsADifferentObject(facts, top, entry, pending, recordsFileModes)
//! ```

/// The provider whose Git,
///  global options and environment answer the queries.
use crate::names_kept_from_the_earlier_release::the_provider_that_asks_real_git_for_a_repository_fact::repository_facts_git_provider::GitFacts;
/// The byte question that ends one printed object name.
use crate::waits_logs_names_and_checksums_used_everywhere::answering_the_byte_questions_a_scan_of_git_output_asks::the_bytes_that_separate_lines_paths_and_words::is_line_feed_byte;
/// `OsString` is owned operating-system text of raw bytes (sibling `OsStr` is the borrowed one).
use std::ffi::OsString;
/// `Path` is a borrowed filesystem path of raw bytes.
use std::path::Path;

/// The mode `git ls-files --stage` prints for a symbolic link,
/// whose entry's object holds the text of its target.
const SYMLINK_MODE: &[u8] = b"120000";

/// The index mode of a regular file whose owner execute bit is set,
///  the only other canonical mode a regular entry of an index holds.
#[cfg(unix)]
const EXECUTABLE_FILE_MODE: &[u8] = b"100755";

/// The permission bit Git records as a file's executable bit.
#[cfg(unix)]
const EXECUTABLE_BIT: u32 = 0o100;

/// One index entry of a marked path,
///  as much of it as this reading uses.
///  A `struct` is a record with named fields.
/// Why:
///   The comparison needs the entry's mode and object,
///  and the two marks decide which lists the answer fills.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type MarkedEntry = { path: Buffer; mode: Buffer; object: Buffer; assumeUnchanged: boolean; skipWorktree: boolean };
/// ```
#[derive(Clone, Debug, Eq, PartialEq)]
pub(super) struct MarkedEntry {
    /// The path,
    ///  from the top of the worktree.
    pub(super) path: Vec<u8>,
    /// The mode the index records,
    ///  which says whether the entry is a file,
    ///  a link or a submodule.
    pub(super) mode: Vec<u8>,
    /// The object the index holds for it,
    ///  as hexadecimal text.
    pub(super) object: Vec<u8>,
    /// Whether the index marks it assume-unchanged.
    pub(super) assume_unchanged: bool,
    /// Whether the index marks it skip-worktree.
    pub(super) skip_worktree: bool,
}

/// What:
///  Whether the repository's `core.filemode` makes Git read the executable bit of a worktree file.
///  `&mut GitFacts` borrows the provider that answers the query,
///  and `top` borrows the top of the worktree.
/// Why:
///   With `core.filemode` false Git takes no mode difference at all and a forced form leaves the bit as it is,
///  so comparing it there would refuse a form that loses nothing;
///  a value Git does not answer for counts as recorded,
///  which is Git's default and the strict answer.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function theRepositoryRecordsFileModes(facts, top): boolean; // git config --bool core.filemode !== 'false'
/// ```
pub(super) fn the_repository_records_file_modes(
    facts: &mut GitFacts,
    top: &Path,
) -> bool {
    let mut arguments: Vec<OsString> = facts.global_prefix.to_vec();
    arguments.push(OsString::from("-C"));
    arguments.push(top.as_os_str().to_os_string());
    for token in ["--no-optional-locks", "config", "--bool", "core.filemode"] {
        arguments.push(OsString::from(token));
    }
    let Ok(answer) = facts.query(arguments, "whether the repository records file modes") else {
        return true;
    };
    if !answer.success {
        return true;
    }
    return String::from_utf8_lossy(answer.stdout.as_slice()).trim() != "false";
}

/// What:
///  Whether the worktree file's executable bit disagrees with the mode the index records.
///  `index_mode` borrows the mode `git ls-files --stage` printed,
///  and `held` borrows the metadata of the worktree entry.
/// Why:
///   Git's canonical regular modes are `100644` and `100755`,
///  and it treats a file as executable when the owner execute bit is set,
///  so a group or other execute bit alone is no change.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const executable = (held.mode & 0o100) !== 0; const recorded = indexMode === '100755'; return executable !== recorded;
/// ```
#[cfg(unix)]
fn entry_mode_differs_from_the_worktree(
    index_mode: &[u8],
    held: &std::fs::Metadata,
) -> bool {
    let executable: bool =
        std::os::unix::fs::PermissionsExt::mode(&held.permissions()) & EXECUTABLE_BIT != 0;
    let recorded: bool = index_mode == EXECUTABLE_FILE_MODE;
    return executable != recorded;
}

/// What:
///  On a system with no owner execute bit this answers that the mode agrees.
///  `index_mode` borrows the mode the listing printed,
///  and `held` borrows the metadata of the worktree entry.
/// Why:
///   No gate compiles or runs this branch,
///  and the crate records no executable bit on such a system.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function entryModeDiffersFromTheWorktree(indexMode, held): boolean { return false; }
/// ```
#[cfg(not(unix))]
fn entry_mode_differs_from_the_worktree(
    index_mode: &[u8],
    held: &std::fs::Metadata,
) -> bool {
    let _ = (index_mode, held);
    return false;
}

/// What:
///  Whether the worktree holds something other than the entry's own object and mode at this path,
///  or nothing when the bytes have to be hashed by Git first.
///  The pending list is lent so an entry whose bytes must be hashed is added to it.
///  `records_file_modes` says whether Git reads the executable bit in this repository.
/// Why:
///   A path with no file at all holds nothing the form could lose,
///  which is what a sparse checkout's skip-worktree entries are;
///  a link whose entry is a file (or the other way round) is a change of its own;
///  a regular file whose executable bit differs from the index's mode is a change
///  a forced form sets back without keeping the person's bit;
///  and a regular file whose mode agrees is compared by its hash,
///  which is the only reading a restored time cannot fool.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function entryHoldsADifferentObject(facts, top, entry, pending, recordsFileModes): Promise<boolean | undefined>;
/// ```
pub(super) fn entry_holds_a_different_object(
    facts: &mut GitFacts,
    top: &Path,
    entry: &MarkedEntry,
    pending: &mut Vec<MarkedEntry>,
    records_file_modes: bool,
) -> Result<Option<bool>, String> {
    let path: OsString = native_path(entry.path.as_slice());
    let held: std::fs::Metadata = match std::fs::symlink_metadata(top.join(path.as_os_str())) {
        Ok(metadata) => metadata,
        // A path with no entry holds nothing the form could write over.
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => return Ok(None),
        Err(error) => {
            return Err(format!(
                "monochromatic-git-policy-cli could not read the worktree entry `{}`: {error}",
                text(entry.path.as_slice())
            ));
        }
    };
    if entry.mode == SYMLINK_MODE {
        if !held.file_type().is_symlink() {
            return Ok(Some(true));
        }
        let target: std::path::PathBuf = match std::fs::read_link(top.join(path.as_os_str())) {
            Ok(target) => target,
            Err(error) => {
                return Err(format!(
                    "monochromatic-git-policy-cli could not read the link `{}`: {error}",
                    text(entry.path.as_slice())
                ));
            }
        };
        let stored: Vec<u8> = held_object(facts, top, entry.object.as_slice())?;
        return Ok(Some(stored != target.into_os_string().as_encoded_bytes()));
    }
    if held.file_type().is_symlink() || held.is_dir() {
        return Ok(Some(true));
    }
    if records_file_modes && entry_mode_differs_from_the_worktree(entry.mode.as_slice(), &held) {
        return Ok(Some(true));
    }
    pending.push(entry.clone());
    return Ok(None);
}

/// What:
///  The bytes of one object of the repository.
///  `&[u8]` borrows the object's name,
///  which the index printed as hexadecimal text.
/// Why:
///   A link's entry holds the text of its target as its object,
///  and `git hash-object` follows a link instead of reading that text,
///  so the object is read whole and compared with the link.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const stored = git(['cat-file', 'blob', object]).stdout; // throws when Git answered with an error
/// ```
fn held_object(
    facts: &mut GitFacts,
    top: &Path,
    object: &[u8],
) -> Result<Vec<u8>, String> {
    let mut arguments: Vec<OsString> = facts.global_prefix.to_vec();
    arguments.push(OsString::from("-C"));
    arguments.push(top.as_os_str().to_os_string());
    for token in ["--no-optional-locks", "cat-file", "blob"] {
        arguments.push(OsString::from(token));
    }
    arguments.push(OsString::from(text(object)));
    let answer: crate::running_the_real_git_program::the_decisions_records_and_answer_of_one_git_step::the_output_a_captured_query_gives::MetadataOutput =
        facts.query(arguments, "the object an entry the index marks holds")?;
    if !answer.success {
        return Err(failed(&answer, "the object an entry the index marks holds"));
    }
    return Ok(answer.stdout);
}

/// What:
///  For each pending entry,
///  whether the worktree's bytes hash to something other than its entry's object,
///  in one query per bounded chunk.
///  `&[MarkedEntry]` borrows the paths and the object each is compared against.
/// Why:
///   `git hash-object` reads a file the way Git fills the index,
///  so a file a line-ending or filter rule leaves equal to its entry is not a change,
///  and `-C <top>` makes each path mean what the index means by it whatever directory the command runs in.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function hashed(facts, top, chunk: MarkedEntry[]): Promise<boolean[]>; // throws
/// ```
pub(super) fn hashed(
    facts: &mut GitFacts,
    top: &Path,
    chunk: &[MarkedEntry],
) -> Result<Vec<bool>, String> {
    let mut arguments: Vec<OsString> = facts.global_prefix.to_vec();
    arguments.push(OsString::from("-C"));
    arguments.push(top.as_os_str().to_os_string());
    for token in ["--no-optional-locks", "hash-object", "--"] {
        arguments.push(OsString::from(token));
    }
    for entry in chunk {
        arguments.push(native_path(entry.path.as_slice()));
    }
    let answer: crate::running_the_real_git_program::the_decisions_records_and_answer_of_one_git_step::the_output_a_captured_query_gives::MetadataOutput =
        facts.query(arguments, "the objects the worktree holds")?;
    if !answer.success {
        return Err(failed(&answer, "the objects the worktree holds"));
    }
    // What: one line per object, so a name is read from the newline that ends it.
    // Why: `git hash-object` prints one object name per line, and a line ending writes no byte of its own.
    let mut lines = answer.stdout.split(is_line_feed_byte);
    let mut compared: Vec<bool> = Vec::<bool>::with_capacity(chunk.len());
    for entry in chunk {
        let Some(line) = lines.next() else {
            return Err(String::from(
                "monochromatic-git-policy-cli read fewer objects than the worktree has entries whose index mark hides \
                 a change, so it cannot tell what those entries hold",
            ));
        };
        compared.push(line != entry.object.as_slice());
    }
    return Ok(compared);
}

/// What:
///  The first line of a failed query's standard error.
/// Why:
///  A question Git never answered is never read as "nothing is hidden",
///  and the message names what Git said.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function failed(answer: MetadataOutput, fact: string): string;
/// ```
pub(crate) fn failed(
    answer: &crate::running_the_real_git_program::the_decisions_records_and_answer_of_one_git_step::the_output_a_captured_query_gives::MetadataOutput,
    fact: &str,
) -> String {
    let detail: String = String::from_utf8_lossy(answer.stderr.as_slice())
        .lines()
        .next()
        .unwrap_or_default()
        .trim()
        .to_string();
    return format!("Git could not read {fact}: {detail}");
}

/// What:
///  One repository path as the operating system takes it.
/// Why:
///   A path is bytes and not text,
/// so a name that is not UTF-8 reaches Git and the file system unchanged.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const native = Buffer.from(path);
/// ```
pub(crate) fn native_path(path: &[u8]) -> OsString {
    #[cfg(unix)]
    {
        use std::os::unix::ffi::OsStringExt;
        return OsString::from_vec(path.to_vec());
    }
    // UNTESTED ON WINDOWS: no gate compiles or runs this branch (the crate does not build for Windows; README, Requirements).
    #[cfg(not(unix))]
    {
        return OsString::from(String::from_utf8_lossy(path).into_owned());
    }
}

/// What:
///  One path as a rejection text names it.
/// Why:
///   Every text this crate prints is text,
/// and a name that is not UTF-8 is shown with the replacement character.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const shown = path.toString('utf8');
/// ```
pub(crate) fn text(path: &[u8]) -> String {
    return String::from_utf8_lossy(path).into_owned();
}
