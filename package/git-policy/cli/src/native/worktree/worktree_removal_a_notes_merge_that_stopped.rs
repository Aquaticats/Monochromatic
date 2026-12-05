//! What:
//!  The records a `git notes merge` that stopped keeps in a worktree's own Git directory,
//!  and the sentence a person reads about the commit one of them names.
//! Why:
//!  A `git notes merge` that meets conflicting notes for the same object stops rather than guessing,
//!  and keeps three records in the worktree's own Git directory:
//!  `NOTES_MERGE_PARTIAL`, which names the merged notes commit so far,
//!  `NOTES_MERGE_REF`, which names the notes reference the merge writes when it is committed,
//!  and `NOTES_MERGE_WORKTREE`, a directory holding the conflicting notes to resolve.
//!  The worktree is clean while the merge stands, so the proof of cleanliness does not refuse,
//!  and a removal deletes the record that names the partial commit with the worktree:
//!  one `git gc --prune=now` then takes that commit
//!  (measured with Git 2.56.1 on a rented machine;
//!  issue 6373, "a stopped `git notes merge` unguarded").
//!  The owner's rule is that no removal destroys a commit no reference holds
//!  (`doc/decision/cli-git-wrapper-owner-answers-2026-11-12.md`,
//!  "How far the protection of a worktree being removed reaches"),
//!  so this reading names the record and the two commands that finish the merge or end it.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const held: [object, holder][] = notesMergeNames(admin); // throws the reason
//! const said: string | undefined = theSentenceAStoppedNotesMergeReads(root, holder, short);
//! ```

// What:     `use super::worktree_removal_what_a_record_holds::{push_object_names, read_a_record_or_nothing};`
//           imports the read of one record that may not be there, and the object names one record's text holds.
// Why:      These two records are read the way every other record of the proof is read, so no second reader of a
//           record is written here.
//
// In TS you'd write (pseudocode):
// ```ts
// import { pushObjectNames, readARecordOrNothing } from './worktree_removal_what_a_record_holds';
// ```
use super::worktree_removal_what_a_record_holds::{
    push_object_names,
    read_a_record_or_nothing,
};
// What:     `use std::path::Path;` imports the borrowed path type (its owned sibling is `PathBuf`).
// Why:      the worktree's own Git directory and the worktree itself are lent to this reading, never kept.
//
// In TS you'd write (pseudocode):
// ```ts
// import type { Path } from '../paths';
// ```
use std::path::Path;

/// What:
///  The name of the record that holds the merged notes commit so far.
/// Why:
///  This is the one record of the three that names an object,
///  so it is the one a removal would strand a commit by deleting.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const A_PARTIAL_RECORD = 'NOTES_MERGE_PARTIAL';
/// ```
const A_PARTIAL_RECORD: &str = "NOTES_MERGE_PARTIAL";

/// What:
///  The name of the record that holds the notes reference the merge writes when it is committed.
/// Why:
///  It is read beside the partial record, so a merge whose reference record cannot be read keeps the worktree
///  rather than reading as one that names nothing.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const A_REFERENCE_RECORD = 'NOTES_MERGE_REF';
/// ```
const A_REFERENCE_RECORD: &str = "NOTES_MERGE_REF";

/// What:
///  The two records of a stopped notes merge that a reading of records takes:
///  the partial commit and the reference the merge writes.
/// Why:
///  `NOTES_MERGE_WORKTREE` is a directory of notes rather than a record naming an object,
///  and the merge that writes it writes these two before it,
///  so a worktree whose directory holds conflicting notes is kept by the record beside it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const THE_TWO_RECORDS = [A_PARTIAL_RECORD, A_REFERENCE_RECORD];
/// ```
const THE_TWO_RECORDS: &[&str] = &[A_PARTIAL_RECORD, A_REFERENCE_RECORD];

/// What:
///  What names one of these records in a sentence a person reads.
/// Why:
///  The sentence has to say what stands in the way,
///  and a person reading `NOTES_MERGE_PARTIAL` alone has to know it is Git's own record of a merge that stopped
///  rather than a file of their own.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const whatNamesTheRecord = (name) => `the record \`${name}\` of a \`git notes merge\` that stopped`;
/// ```
fn what_names_the_record(name: &str) -> String {
    // What:     the words a person reads, with the record's own name in them.
    // Why:      the sentence and the reason a refused read is said in then name the same record the same way.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return `the record \`${name}\` of a \`git notes merge\` that stopped`;
    // ```
    return format!("the record `{name}` of a `git notes merge` that stopped");
}

/// What:
///  Every object the two records of a stopped notes merge name here,
///  with the record that names it.
/// Why:
///  The partial commit is the merge's own work so far,
///  and it is named by nothing else:
///  a removal deletes the record with the worktree, and one collection then takes the commit.
///  The reference record holds the notes reference (`refs/notes/commits`),
///  which is no object name,
///  so it contributes no object and is read so that one that cannot be read is a reason to keep the worktree.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function notesMergeNames(admin): [object, holder][]; // throws the reason
/// ```
pub(super) fn notes_merge_names(admin: &Path) -> Result<Vec<(String, String)>, String> {
    // What:     the objects these records name, each with what names it.
    // Why:      the caller reads one list of names whatever record of the worktree named each.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const held: [string, string][] = [];
    // ```
    let mut held: Vec<(String, String)> = Vec::new();
    for name in THE_TWO_RECORDS {
        // What:     what names this record in a sentence, which is also the reason a refused read is said in.
        // Why:      a record that cannot be read stops the removal with words that name the record itself.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const holder = whatNamesTheRecord(name);
        // ```
        let holder: String = what_names_the_record(name);
        // What:     the record's bytes, or nothing when the worktree holds no such record.
        // Why:      `?` hands a record this cannot read back to the caller as the reason the removal keeps the worktree.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const text: Uint8Array = readARecordOrNothing(join(admin, name), holder);
        // ```
        let text: Vec<u8> = read_a_record_or_nothing(admin.join(name).as_path(), holder.as_str())?;
        // What:     every object name in the record's text, pushed with this record as what names it.
        // Why:      the partial record holds one object name, and a file Git tore may hold a line of them.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // pushObjectNames(held, text, holder);
        // ```
        push_object_names(&mut held, text.as_slice(), holder);
    }
    // What:     the names these two records hold, which is empty for a worktree with no notes merge record.
    // Why:      an empty answer is what lets the removal go on.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return held;
    // ```
    return Ok(held);
}

/// What:
///  The sentence a person reads about a commit a stopped notes merge holds,
///  or nothing when `holder` names no such record.
/// Why:
///  A branch is not what keeps this commit:
///  the merge is either committed, which writes the notes reference and leaves the commit nameable,
///  or aborted, which ends the merge.
///  Both commands run in the worktree the merge stands in,
///  so the sentence names it and the record the commit would go with.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function theSentenceAStoppedNotesMergeReads(root, holder, short): string | undefined;
/// ```
pub(super) fn the_sentence_a_stopped_notes_merge_reads(
    root: &Path,
    holder: &str,
    short: &str,
) -> Option<String> {
    // What:     whether the object this sentence is asked about is the one the partial record names.
    // Why:      the other record holds a reference rather than an object, and a sentence about it would name no commit.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (holder !== whatNamesTheRecord(A_PARTIAL_RECORD)) return undefined;
    // ```
    if holder != what_names_the_record(A_PARTIAL_RECORD) {
        // What:     no sentence of this reading, because the object is held by another record.
        // Why:      the caller then writes the sentence for the record that does name it.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return undefined;
        // ```
        return None;
    }
    // What:     the worktree's path, quoted for the shell the person copies the command into.
    // Why:      a path with a space, a quote, a dollar sign or a line break otherwise turns that command into another one.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const quoted: string = shellQuote(root);
    // ```
    let quoted: String = crate::shell_quote::shell_quote(root.as_os_str().as_encoded_bytes());
    // What:     the sentence: what names the commit, what a removal would lose, and the two commands that end the state.
    // Why:      the person has to finish or end their own merge before the worktree may go.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return `${holder} names the commit ${short}, ...`;
    // ```
    return Some(format!(
        "{holder} names the commit {short}, and no name that outlives the worktree reaches it, so a removal would \
         delete the only name it has and `git gc --prune=now` would take it. Finish the merge with `git notes merge \
         --commit`, or end it with `git notes merge --abort`, in {quoted}, then remove the worktree again"
    ));
}

/// The controls of this reading stay out of the release executable.
#[cfg(test)]
#[path = "worktree_removal_a_notes_merge_that_stopped_tests.rs"]
mod tests;
