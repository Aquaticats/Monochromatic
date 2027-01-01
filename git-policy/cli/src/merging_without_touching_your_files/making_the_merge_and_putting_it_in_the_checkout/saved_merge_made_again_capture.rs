//! What:
//!  The captured work a saved merge keeps,
//!  with every layer the branch already holds removed:
//!  a merge saved behind a held commit captured the held commit's files as dirty,
//!  and after that commit lands only what differs from the head is the person's edit.
//! Why:
//!  The attempt that makes a saved merge again and the list it filters are apart,
//!  so each stays inside the package's code-line limit.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const filtered = captureWithoutHeadBytes(session, capture, oldOid, head);
//! ```

/// The person's work as the capture recorded it.
/// Running Git in the worktree.
use crate::merging_without_touching_your_files::keeping_every_byte_of_the_persons_own_work_while_the_merge_lands::merge_isolation_git_reads::Session;
/// The questions the steps of making a saved merge again share.
use crate::merging_without_touching_your_files::making_the_merge_and_putting_it_in_the_checkout::saved_merge_made_again_questions::GitStartFailure;

/// What:
///  The captured work with every path whose bytes and mode equal the head commit's entry removed.
/// Why:
///  A merge saved behind a held commit captured the held commit's files as dirty;
///  after the held commit lands those bytes are the branch's,
///  and only what differs from the head is the person's edit.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const captureWithoutHeadBytes = (session, capture, head) => { const headEntries = lsTree(head); return filterLayers(capture, (path, layer) => layer !== headEntries[path]); };
/// ```
pub(super) fn capture_without_head_bytes(
    session: &Session,
    capture: &crate::running_the_real_git_program::the_merge_command_line_its_values_and_the_record_of_a_persons_work::merge_isolation_carry_parts::Capture,
    old: &str,
    head: &str,
) -> Result<Option<crate::running_the_real_git_program::the_merge_command_line_its_values_and_the_record_of_a_persons_work::merge_isolation_carry_parts::Capture>, GitStartFailure>{
    let mut listings: Vec<Vec<u8>> = Vec::new();
    for commit in [old, head] {
        let output = session
            .run(&["ls-tree", "-r", "-z", "--full-tree", commit])
            .map_err(git_start_failure)?;
        if !output.succeeded() {
            return Ok(Some(capture.clone()));
        }
        listings.push(output.stdout);
    }
    return Ok(crate::merging_without_touching_your_files::finishing_or_saving_a_merge_another_command_left::stopped_merge_git_runs::capture_without_entries(
        capture,
        listings.first().map(Vec::as_slice).unwrap_or(&[]),
        listings.get(1).map(Vec::as_slice).unwrap_or(&[]),
    ));
}

/// The failure a Git that could not start gives the saved merge's attempt.
fn git_start_failure(why: String) -> GitStartFailure {
    return GitStartFailure {
        why,
    };
}
