//! What:
//!  The tracked entries an index mark hides a change behind:
//!  the paths whose entry the index marks assume-unchanged or skip-worktree,
//!  whose worktree file still stands there,
//!  and whose bytes the entry's own object does not match.
//! Why:
//!  `git status` does not compare the worktree copy of such an entry,
//!  so the policy's one dirtiness reading reports a clean worktree,
//!  and a form that writes that path leaves the person's bytes nowhere:
//!  the run of 2026-11-15 put a same-length edit behind `--assume-unchanged`,
//!  restored the modification time,
//!  and a wrapped `git reset --hard` replaced it with no refusal.
//!  So the bytes are what decides,
//!  never a time:
//!  the file is hashed the way Git hashes it when it fills the index,
//!  which applies the repository's own filters and line-ending rules,
//!  and a file that is not there is nothing to lose.
//!  A path the reading cannot compare is a failure and never a clean answer.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // changesTheIndexMarksHide(facts, { assumeUnchanged: true, skipWorktree: false })
//! //   => { assumeUnchanged: ['f.txt'], skipWorktree: [] }
//! ```

// What:
//  Whether a byte separates two fields of an entry's header.
// Why:
//  The mark,
//  the mode,
//  the object and the stage are separated by single spaces.
//
// The answer is the shared one: `is_space_byte`.
use crate::waits_logs_names_and_checksums_used_everywhere::answering_the_byte_questions_a_scan_of_git_output_asks::the_bytes_that_separate_lines_paths_and_words::is_space_byte;

/// The bound on one query's arguments and the exact bytes of a path in a text.
use crate::rules_about_what_a_command_may_do::rules_about_where_a_command_may_run::does_this_worktree_hold_uncommitted_state::{
    IGNORED_PATHS_QUERY_BYTES,
    nul_separated_paths,
};
/// The three byte questions this reading and the submodule reading share:
///  a tab,
///  a space and a newline.
/// The marks one form writes over.
use crate::rules_about_what_a_command_may_do::rules_about_where_a_command_may_run::rule_worktree_the_marks_the_index_hides::MarksTheFormWritesOver;
/// The top of the worktree,
///  which is where the entries' paths are read from.
use crate::running_every_check_in_order::the_repository_facts_the_transforms_and_the_events_of_a_check::repository_facts_abort_discard_worktree_entries::worktree_top;
/// The provider whose Git,
///  global options and environment answer the queries.
use crate::names_kept_from_the_earlier_release::the_provider_that_asks_real_git_for_a_repository_fact::repository_facts_git_provider::GitFacts;
/// The one entry of a `git ls-files --stage -v -z` answer this reading keeps.
use crate::reading_what_a_commit_would_save::the_facts_a_policy_asks_and_the_work_a_command_would_throw_away::the_facts_a_repository_reads::{
    HiddenChanges,
    WorkNoStatusNames,
};
/// `OsString` is owned operating-system text of raw bytes (sibling `OsStr` is the borrowed one).
use std::ffi::OsString;
/// `Path` is a borrowed filesystem path of raw bytes.
use std::path::Path;

/// The mode `git ls-files --stage` prints for a symbolic link,
/// whose entry's object holds the text of its target.
const SYMLINK_MODE: &[u8] = b"120000";

/// The mode it prints for a submodule,
/// whose own worktree another question reads.
const GITLINK_MODE: &[u8] = b"160000";

/// One index entry of a marked path,
///  as much of it as this reading uses.
///  A `struct` is a record with named fields.
/// Why:
///   The comparison needs the entry's object and whether its path is a link,
///  and the two marks decide which lists the answer fills.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type MarkedEntry = { path: Buffer; mode: Buffer; object: Buffer; assumeUnchanged: boolean; skipWorktree: boolean };
/// ```
#[derive(Clone, Debug, Eq, PartialEq)]
struct MarkedEntry {
    /// The path,
    ///  from the top of the worktree.
    path: Vec<u8>,
    /// The mode the index records,
    ///  which says whether the entry is a file,
    ///  a link or a submodule.
    mode: Vec<u8>,
    /// The object the index holds for it,
    ///  as hexadecimal text.
    object: Vec<u8>,
    /// Whether the index marks it assume-unchanged.
    assume_unchanged: bool,
    /// Whether the index marks it skip-worktree.
    skip_worktree: bool,
}

/// What:
///  The argument list that lists the index entries and their marks.
///  `&[OsString]` borrows the command's global options,
///  and `top` borrows the top of the worktree.
/// Why:
///   `-v` prints which entries an `assume-unchanged` or `skip-worktree` mark hides,
///  `--stage` adds the mode and the object each entry holds,
///  `-z` keeps every path's bytes exactly as they are,
///  and `--full-name` answers paths from the top of the worktree whatever the caller's directory.
///  `-C` the top is what makes the listing name every entry of the index:
///  typed below the top,
///  `ls-files` lists the caller's subtree alone,
///  while the forms this listing is read for write the whole worktree.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const arguments = [...globalPrefix, '-C', top, '--no-optional-locks', 'ls-files', '--cached', '--stage', '-v', '-z', '--full-name'];
/// ```
fn marked_entries_arguments(
    global_prefix: &[OsString],
    top: &Path,
) -> Vec<OsString> {
    let mut arguments: Vec<OsString> = global_prefix.to_vec();
    arguments.extend([OsString::from("-C"), top.as_os_str().to_os_string()]);
    for token in [
        "--no-optional-locks",
        "ls-files",
        "--cached",
        "--stage",
        "-v",
        "-z",
        "--full-name",
    ] {
        arguments.push(OsString::from(token));
    }
    return arguments;
}

/// What:
///  The entries of one `git ls-files --stage -v -z` answer that carry a mark.
///  `&[u8]` borrows the answer's standard output.
/// Why:
///   Each record is `<mark> <mode> <object> <stage>` and then a tab and the path,
///  lowercased letters are the entries the index marks assume-unchanged,
///  and `S`/`s` are the ones it marks skip-worktree;
///  an answer shaped otherwise is a failure,
///  never an empty listing.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function markedEntries(listing: Buffer): MarkedEntry[]; // throws
/// ```
fn marked_entries(listing: &[u8]) -> Result<(Vec<MarkedEntry>, Vec<Vec<u8>>), String> {
    let mut entries: Vec<MarkedEntry> = Vec::<MarkedEntry>::new();
    let mut submodules: Vec<Vec<u8>> = Vec::<Vec<u8>>::new();
    for path in nul_separated_paths(listing) {
        // The header is every byte before the first tab, so a path may hold any byte at all.
        let Some(tab) = path.iter().position(is_tab) else {
            return Err(String::from(
                "monochromatic-git-policy-cli could not read the listing of the index entries: an entry holds no path",
            ));
        };
        let header: &[u8] = &path[..tab];
        let mut fields = header.split(is_space_byte);
        let (Some(mark), Some(mode), Some(object), Some(stage), None) = (
            fields.next(),
            fields.next(),
            fields.next(),
            fields.next(),
            fields.next(),
        ) else {
            return Err(String::from(
                "monochromatic-git-policy-cli could not read the listing of the index entries: an entry holds no mark and object",
            ));
        };
        let Some(letter) = mark.first() else {
            return Err(String::from(
                "monochromatic-git-policy-cli could not read the listing of the index entries: an entry holds no mark",
            ));
        };
        // An unmerged path is a conflict's own state, which another question reads before any of this.
        if stage != b"0" {
            continue;
        }
        // A submodule's own worktree is another question's,
        //  and this listing names the paths that question asks about.
        if mode == GITLINK_MODE {
            submodules.push(path[tab + 1..].to_vec());
            continue;
        }
        let assume_unchanged: bool = letter.is_ascii_lowercase();
        let skip_worktree: bool = matches!(letter, b's' | b'S');
        if !assume_unchanged && !skip_worktree {
            continue;
        }
        entries.push(MarkedEntry {
            path: path[tab + 1..].to_vec(),
            mode: mode.to_vec(),
            object: object.to_vec(),
            assume_unchanged,
            skip_worktree,
        });
    }
    return Ok((entries, submodules));
}

/// What:
///  The work this worktree holds that no `git status` names:
///  the tracked entries one form would write over whose bytes the index's object does not match,
///  and the paths this repository records as submodules,
///  whose own worktrees another question asks about.
///  `MarksTheFormWritesOver` is that form's answer,
///  so a mark it does not write is never compared.
/// Why:
///  One listing of the index answers both,
///  so a form that asks either question costs one Git start and not two,
///  and yet each question still reads only what its own form can lose:
///  a large sparse checkout marks thousands of entries the form leaves alone,
///  and an entry whose file is not in the worktree holds nothing to lose
///  (a skip-worktree entry outside a sparse checkout's cone is exactly that).
///  The listing is asked from the top of the worktree,
///  where the entries' paths are read from:
///  asked in the directory the command runs in,
///  Git lists that directory's entries alone.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function indexWorkNoStatusNames(facts, marks): Promise<{ hidden: HiddenChanges; submodules: string[] }>;
/// ```
pub(crate) fn index_work_no_status_names(
    facts: &mut GitFacts,
    marks: MarksTheFormWritesOver,
) -> Result<WorkNoStatusNames, String> {
    let mut found: WorkNoStatusNames = WorkNoStatusNames {
        hidden: HiddenChanges {
            assume_unchanged: Vec::<String>::new(),
            skip_worktree: Vec::<String>::new(),
        },
        submodules: Vec::<String>::new(),
    };
    if !marks.assume_unchanged && !marks.skip_worktree {
        return Ok(found);
    }
    let Some(top) = worktree_top(facts) else {
        return Err(String::from(
            "monochromatic-git-policy-cli cannot name the top of this worktree, so it cannot tell whether an \
             entry the index marks holds a change",
        ));
    };
    let arguments: Vec<OsString> =
        marked_entries_arguments(facts.global_prefix.as_slice(), top.as_path());
    let listing: crate::running_the_real_git_program::the_decisions_records_and_answer_of_one_git_step::the_output_a_captured_query_gives::MetadataOutput =
        facts.query(arguments, "the entries the index marks hide")?;
    if !listing.success {
        return Err(failed(&listing, "the entries the index marks hide"));
    }
    let (entries, submodules): (Vec<MarkedEntry>, Vec<Vec<u8>>) =
        marked_entries(listing.stdout.as_slice())?;
    for path in submodules {
        found.submodules.push(text(path.as_slice()));
    }
    // What: the entries whose bytes still have to be compared by Git.
    // Why: one query hashes many files at once, so the paths are collected and read in bounded starts below.
    let mut to_hash: Vec<MarkedEntry> = Vec::<MarkedEntry>::new();
    for entry in entries {
        let wanted: bool = (entry.assume_unchanged && marks.assume_unchanged)
            || (entry.skip_worktree && marks.skip_worktree);
        if !wanted {
            continue;
        }
        let changed: Option<bool> =
            entry_holds_a_different_object(facts, top.as_path(), &entry, &mut to_hash)?;
        if changed == Some(true) {
            record(&mut found.hidden, &entry);
        }
    }
    for chunk in chunks_of(to_hash.as_slice()) {
        let compared: Vec<bool> = hashed(facts, top.as_path(), chunk)?;
        for (entry, differs) in chunk.iter().zip(compared) {
            if differs {
                record(&mut found.hidden, entry);
            }
        }
    }
    return Ok(found);
}

/// What:
///  Every chunk of the pending entries whose argument text fits one query.
///  `&[MarkedEntry]` borrows the pending entries.
/// Why:
///   One start carries what the system accepts (`IGNORED_PATHS_QUERY_BYTES`),
///  and a worktree whose marked paths are longer than that is hashed in as many bounded starts as it needs
///  instead of failing to start at all.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function chunksOf(pending: MarkedEntry[]): MarkedEntry[][];
/// ```
fn chunks_of(pending: &[MarkedEntry]) -> Vec<&[MarkedEntry]> {
    let mut starts: Vec<&[MarkedEntry]> = Vec::<&[MarkedEntry]>::new();
    let mut first: usize = 0;
    let mut carried: usize = 0;
    for (at, entry) in pending.iter().enumerate() {
        // A chunk that already holds a path opens a new one rather than overrunning the system's limit.
        if at > first && carried + entry.path.len() > IGNORED_PATHS_QUERY_BYTES {
            starts.push(&pending[first..at]);
            first = at;
            carried = 0;
        }
        carried += entry.path.len();
    }
    if first < pending.len() {
        starts.push(&pending[first..]);
    }
    return starts;
}

/// What:
///  Whether the worktree holds something other than the entry's own object at this path,
///  or nothing when the bytes have to be hashed by Git first.
///  The pending list is lent so an entry whose bytes must be hashed is added to it.
/// Why:
///   A path with no file at all holds nothing the form could lose,
///  which is what a sparse checkout's skip-worktree entries are;
///  a link whose entry is a file (or the other way round) is a change of its own;
///  and a regular file is compared by its hash,
///  which is the only reading a restored time cannot fool.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function entryHoldsADifferentObject(facts, top, entry, pending): Promise<boolean | undefined>;
/// ```
fn entry_holds_a_different_object(
    facts: &mut GitFacts,
    top: &Path,
    entry: &MarkedEntry,
    pending: &mut Vec<MarkedEntry>,
) -> Result<Option<bool>, String> {
    let path: OsString = native_path(&entry.path);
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
fn hashed(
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
    let mut lines = answer.stdout.split(|byte| return *byte == b'\n');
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
///  Add one changed entry to the list of the mark its form writes over.
/// Why:
///   The refusal names the mark it found,
///  and a path marked both ways is named under each list the form writes over.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function record(found: HiddenChanges, entry: MarkedEntry): void;
/// ```
fn record(
    found: &mut HiddenChanges,
    entry: &MarkedEntry,
) {
    if entry.assume_unchanged {
        found.assume_unchanged.push(text(entry.path.as_slice()));
    }
    if entry.skip_worktree {
        found.skip_worktree.push(text(entry.path.as_slice()));
    }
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
///  Whether a byte ends an entry's header and begins its path.
/// Why:
///  `git ls-files --stage -v -z` prints four fields and a tab before every path,
///  and a named function keeps the scan free of a closure that returns nothing.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const isTab = (byte: number) => byte === 0x09;
/// ```
pub(crate) fn is_tab(byte: &u8) -> bool {
    return *byte == b'\t';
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
pub(super) fn native_path(path: &[u8]) -> OsString {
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

/// Reader controls stay out of the release executable.
#[cfg(test)]
#[path = "repository_facts_the_marks_the_index_hides_tests.rs"]
mod tests;
