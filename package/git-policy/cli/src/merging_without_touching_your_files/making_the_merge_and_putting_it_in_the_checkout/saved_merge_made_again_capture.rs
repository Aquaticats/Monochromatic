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
use crate::running_the_real_git_program::the_merge_command_line_its_values_and_the_record_of_a_persons_work::merge_isolation_carry_parts::Capture;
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
            .map_err(|why| {
                return GitStartFailure {
                    why,
                };
            })?;
        if !output.succeeded() {
            return Ok(Some(capture.clone()));
        }
        listings.push(output.stdout);
    }
    return Ok(capture_without_entries(
        capture,
        listings.first().map(Vec::as_slice).unwrap_or(&[]),
        listings.get(1).map(Vec::as_slice).unwrap_or(&[]),
    ));
}

/// What:
///  The captured work with every layer equal to an old or new head entry removed,
///  in one pass over each listing and one map lookup per listing entry.
/// Why:
///  A repository has many more entries than a capture has paths,
///  so looking through every entry for each captured path is quadratic work.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const captureWithoutEntries = (capture, oldListing, headListing) => { const byPath = new Map(capture.paths.map((p, i) => [p.path, i])); for (const entry of records(oldListing).concat(records(headListing))) { const at = byPath.get(entry.path); if (at !== undefined) matchLayers(capture.paths[at], entry); } return capture; };
/// ```
pub(super) fn capture_without_entries(
    capture: &crate::running_the_real_git_program::the_merge_command_line_its_values_and_the_record_of_a_persons_work::merge_isolation_carry_parts::Capture,
    old_listing: &[u8],
    head_listing: &[u8],
) -> Option<crate::running_the_real_git_program::the_merge_command_line_its_values_and_the_record_of_a_persons_work::merge_isolation_carry_parts::Capture>{
    let mut by_path: std::collections::HashMap<&[u8], usize> = std::collections::HashMap::new();
    for (at, path) in capture.paths.iter().enumerate() {
        by_path.insert(path.path.as_slice(), at);
    }
    let mut worktree_matches: Vec<bool> = vec![false; capture.paths.len()];
    let mut index_matches: Vec<bool> = vec![false; capture.paths.len()];
    for listing in [old_listing, head_listing] {
        for (path, before) in crate::merging_without_touching_your_files::finishing_or_saving_a_merge_another_command_left::stopped_merge_git_runs::records(listing) {
            #[cfg(test)]
            {
                crate::merging_without_touching_your_files::making_the_merge_and_putting_it_in_the_checkout::saved_merge_made_again_capture::CAPTURE_LOOKUPS
                    .fetch_add(1, std::sync::atomic::Ordering::SeqCst);
            }
            let Some(at): Option<&usize> = by_path.get(path.as_slice()) else {
                continue;
            };
            let mut words = before.split(|byte| return *byte == b' ');
            let Some(mode): Option<&[u8]> = words.next() else {
                continue;
            };
            let Some(_kind): Option<&[u8]> = words.next() else {
                continue;
            };
            let Some(oid): Option<&[u8]> = words.next() else {
                continue;
            };
            let captured = &capture.paths[*at];
            if let Some(file) = &captured.worktree
                && file.mode.as_bytes() == mode
                && file.blob.as_bytes() == oid
            {
                worktree_matches[*at] = true;
            }
            if let Some(entry) = &captured.index
                && entry.mode.as_bytes() == mode
                && entry.oid.as_bytes() == oid
            {
                index_matches[*at] = true;
            }
        }
    }
    let mut paths = Vec::new();
    for (at, captured) in capture.paths.iter().enumerate() {
        let worktree = if worktree_matches[at] {
            None
        } else {
            captured.worktree.clone()
        };
        let index = if index_matches[at] {
            None
        } else {
            captured.index.clone()
        };
        if worktree.is_some() || index.is_some() {
            paths.push(crate::running_the_real_git_program::the_merge_command_line_its_values_and_the_record_of_a_persons_work::merge_isolation_carry_parts::CapturedPath {
                path: captured.path.clone(),
                worktree,
                index,
            });
        }
    }
    if paths.is_empty() {
        return None;
    }
    return Some(crate::running_the_real_git_program::the_merge_command_line_its_values_and_the_record_of_a_persons_work::merge_isolation_carry_parts::Capture {
        commit: capture.commit.clone(),
        reference: capture.reference.clone(),
        paths,
    });
}

/// How many listing entries the capture filter looked up in the test build.
#[cfg(test)]
pub(super) static CAPTURE_LOOKUPS: std::sync::atomic::AtomicUsize =
    std::sync::atomic::AtomicUsize::new(0);
