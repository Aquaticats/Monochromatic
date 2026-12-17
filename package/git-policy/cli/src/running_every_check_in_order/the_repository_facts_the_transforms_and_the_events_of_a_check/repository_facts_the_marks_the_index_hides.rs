//! What:
//!  The tracked entries an index mark hides a change behind:
//!  the paths whose entry the index marks assume-unchanged or skip-worktree,
//!  whose worktree file still stands there,
//!  and whose bytes or executable bit the entry's own object and mode do not match.
//! Why:
//!  `git status` does not compare the worktree copy of such an entry,
//!  so the policy's one dirtiness reading reports a clean worktree,
//!  and a form that writes that path leaves the person's bytes or mode nowhere:
//!  the run of 2026-11-15 put a same-length edit behind `--assume-unchanged`,
//!  restored the modification time,
//!  and a wrapped `git reset --hard` replaced it with no refusal,
//!  and a forced checkout set an executable bit the index marks back to the index's mode.
//!  So the bytes and the mode are what decide,
//!  never a time:
//!  the file is hashed the way Git hashes it when it fills the index,
//!  which applies the repository's own filters and line-ending rules,
//!  and the executable bit is compared while `core.filemode` records it,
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
/// The comparison of one marked entry with the worktree file,
///  the entry record,
///  and whether the repository records file modes.
use crate::running_every_check_in_order::the_repository_facts_the_transforms_and_the_events_of_a_check::repository_facts_the_marks_the_index_hides_worktree_file::{
    MarkedEntry,
    entry_holds_a_different_object,
    hashed,
    the_repository_records_file_modes,
};
/// The path and failure helpers other readers of this listing share.
pub(crate) use crate::running_every_check_in_order::the_repository_facts_the_transforms_and_the_events_of_a_check::repository_facts_the_marks_the_index_hides_worktree_file::{
    failed,
    native_path,
    text,
};
/// `OsString` is owned operating-system text of raw bytes (sibling `OsStr` is the borrowed one).
use std::ffi::OsString;
/// `Path` is a borrowed filesystem path of raw bytes.
use std::path::Path;

/// The mode it prints for a submodule,
/// whose own worktree another question reads.
const GITLINK_MODE: &[u8] = b"160000";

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
    // What: whether Git reads a worktree file's executable bit in this repository.
    // Why: with core.filemode false Git reads no mode difference and a forced form leaves the bit alone.
    let records_file_modes: bool =
        !entries.is_empty() && the_repository_records_file_modes(facts, top.as_path());
    // What: the entries whose bytes still have to be compared by Git.
    // Why: one query hashes many files at once, so the paths are collected and read in bounded starts below.
    let mut to_hash: Vec<MarkedEntry> = Vec::<MarkedEntry>::new();
    for entry in entries {
        let wanted: bool = (entry.assume_unchanged && marks.assume_unchanged)
            || (entry.skip_worktree && marks.skip_worktree);
        if !wanted {
            continue;
        }
        let changed: Option<bool> = entry_holds_a_different_object(
            facts,
            top.as_path(),
            &entry,
            &mut to_hash,
            records_file_modes,
        )?;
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

/// Reader controls stay out of the release executable.
#[cfg(test)]
#[path = "repository_facts_the_marks_the_index_hides_tests.rs"]
mod tests;
