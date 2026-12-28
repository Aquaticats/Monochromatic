//! What:
//!  Keeps a saved merge's commit on a side reference,
//!  so the record that names it outlives garbage collection.
//! Why:
//!   The record that names the merge is not enough;
//!  a name another command kept is never written over,
//!  and a deferred merge must still be finishable after the lock frees.
//!  Both the save and the putting back of an install name this one write,
//!  so it lives in its own file below both.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const sideRef = keepOnASideRef(session, mergeOid); // update-ref --no-deref refs/cli-git/kept/<ms+n> <oid> 0000...
//! ```

/// The merge command's session over real Git.
use crate::merging_without_touching_your_files::keeping_every_byte_of_the_persons_own_work_while_the_merge_lands::merge_isolation_git_reads::Session;
/// One Git command's output.
use crate::waits_logs_names_and_checksums_used_everywhere::the_hooks_off_arguments_and_the_request_and_reply_of_one_git_run::transaction_git_request_and_reply_types::GitOutput;
/// The clock a side ref's number starts from.
use std::time::SystemTime;

/// What:
///  How many names are tried when the merge is kept on a side ref.
/// Why:
///   A name a landing already kept is never written over;
/// the next number is tried instead,
/// and a host that took all of them is a refusal rather than a loop.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const SIDE_REF_ATTEMPTS = 8;
/// ```
const SIDE_REF_ATTEMPTS: u128 = 8;

/// What:
///  Keep the merge commit on `refs/cli-git/kept/<number>`,
/// which only a deletion removes,
/// and return the name it took.
/// Why:
///   The record that names the merge is not enough:
/// `git gc` collects a commit nothing points at,
/// and a deferred merge must still be finishable after the lock frees.
/// The write is an `update-ref` whose old value is all zeros,
/// so a name another command kept is never written over,
/// and the walk to the next number is bounded.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// keepOnASideRef(session, mergeOid): string | undefined; // update-ref --no-deref refs/cli-git/kept/<ms+n> <oid> 0000...
/// ```
pub(crate) fn keep_on_a_side_ref(
    session: &Session,
    merge_oid: &str,
) -> Option<String> {
    let zeros: String = "0".repeat(merge_oid.len());
    let first: u128 = SystemTime::now()
        .duration_since(SystemTime::UNIX_EPOCH)
        .ok()?
        .as_millis();
    for step in 0..SIDE_REF_ATTEMPTS {
        let name: String = format!("refs/cli-git/kept/{}", first + step);
        let made: GitOutput = session
            .run(&[
                "update-ref",
                "--no-deref",
                name.as_str(),
                merge_oid,
                zeros.as_str(),
            ])
            .ok()?;
        if made.succeeded() {
            return Some(name);
        }
    }
    return None;
}
