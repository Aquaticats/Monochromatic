//! What:
//!  The ref a merge's command line named,
//!  as a record keeps it when the merge is saved beside an open merge.
//! Why:
//!  The owner decided on 2026-12-04 that such a save is merged again on the head the open merge concluded at,
//!  and making that merge again means resolving the name the person typed as it points by then
//!  (`doc/decision/owner-answers-of-2026-11-29-the-zram-rule-mvm-backends-the-old-nvme-and-memory-tests.md`,
//!  "After the open merge is concluded,
//!  the next git command merges the typed branch again").
//!  Only a name that is a ref of this repository is kept:
//!  a file Git repoints behind the person's back,
//!  such as `FETCH_HEAD`,
//!  would name another branch by the time the next command reads it.
//!  This is a file of its own so the save that calls it stays inside the code-line limit.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const typed: string | undefined = theRefThePersonTyped(session, reference);
//! ```

/// The questions an isolated merge asks Git.
use crate::merging_without_touching_your_files::keeping_every_byte_of_the_persons_own_work_while_the_merge_lands::merge_isolation_git_reads::Session;

/// What:
///  The full ref name the source of a merge names,
///  or nothing when it names no ref here.
/// Why:
///   A later command resolves this name again to make the merge on the head the branch moved to,
///  so it must be a ref name and not a commit:
/// `rev-parse --symbolic-full-name` answers `refs/heads/feature` for a branch,
///  `refs/tags/v1` for a tag and `FETCH_HEAD` for that file;
/// a name that is a commit,
///  or that resolves to no ref,
///  answers nothing,
/// and the merge is then left where it was saved.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function theRefThePersonTyped(session, reference) { const full = session.text(['rev-parse', '--symbolic-full-name', reference]); return full?.startsWith('refs/') ? full : undefined; }
/// ```
pub(crate) fn the_ref_the_person_typed(
    session: &Session,
    reference: &str,
) -> Option<String> {
    // What: `Option<String>` is Rust's "a String or nothing" (TS's `string | undefined`);
    //       `.ok()` turns Git's `Result<String, String>` into an `Option` that keeps the value and drops the error,
    //       and the `?` after it returns `None` from this function when there is no value at all.
    // Why:  a source Git cannot resolve here is no name a later command could use,
    //       and guessing one would be worse than leaving the merge where it was saved.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const full: string | undefined = tryOrUndefined(() => session.text(['rev-parse', '--symbolic-full-name', reference]));
    // ```
    let full: String = session
        .text(&["rev-parse", "--symbolic-full-name", reference])
        .ok()?;
    // What: `None` is the absent variant of `Option`:
    //       this function answers "no name a later command may use".
    // Why:  `FETCH_HEAD`, a commit name and a name Git resolved to no ref all answer with a word outside `refs/`,
    //       and each of them must leave the merge on its side ref.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (!full.startsWith('refs/')) return undefined;
    // ```
    if !full.starts_with("refs/") {
        return None;
    }
    // What: `Some(full)` is the present variant of `Option`, wrapping the name;
    //       it is the function's tail expression, so it is the return value.
    // Why:  the record keeps this name as it is, so the later command reads the same ref back.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return full;
    // ```
    return Some(full);
}

/// Controls for the name a save keeps.
#[cfg(test)]
#[path = "merge_isolation_save_records_the_ref_that_was_typed_tests.rs"]
mod tests;
