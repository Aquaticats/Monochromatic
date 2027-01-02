//! What:
//!  The folders an item moves through (`pending`,
//! `claimed`,
//! `recovering`,
//! `done`,
//! `failed`),
//! the names of the claim files inside them (id,
//! generation,
//! reading),
//! the listing of a folder oldest first,
//! and the directory the plan of the pushes waiting for a new try is kept in.
//! Why:
//!  The queue of work items (`work_item.rs`),
//! the recovery of claims (`work_item_recovery.rs`) and the renewal of claims all read
//!  and write these names;
//! they sit in a file that uses none of them.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! stateDirectory(workDir, 'claimed'); claimFileName(id, generation, now); parseClaimName(name); entriesOldestFirst(workDir, state)
//! ```

use crate::waits_logs_names_and_checksums_used_everywhere::saving_files_so_a_crash_leaves_no_half_file::saving_private_files::is_a_staging_name;
use crate::waits_logs_names_and_checksums_used_everywhere::saving_files_so_a_crash_leaves_no_half_file::random_names::random_uuid;
use crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::the_names_states_lease_and_verdicts_of_a_queued_work_item::claim_time::ClaimTime;
use std::path::{
    Path,
    PathBuf,
};
use std::time::SystemTime;

/// Directory under the worktree's own Git directory (`WorkItem::git_dir`) that holds the state directories.
pub const WORK_DIRECTORY: &str = "monochromatic-git-policy-cli/work";

/// The state directories,
/// in the order an item moves through them.
pub const PENDING: &str = "pending";

/// The state of a work item whose producer has not approved it yet:
/// nothing drains it,
/// and only an explicit promotion makes it runnable.
/// It is where a landed commit's push waits for the post-commit gate.
pub const HELD: &str = "held";
/// Held by one consumer,
/// with a lease.
pub const CLAIMED: &str = "claimed";
/// Held by one instance that is returning an expired claim to `pending`;
/// see `requeue_with`.
pub const RECOVERING: &str = "recovering";
/// Finished.
pub const DONE: &str = "done";
/// Given up after too many tries.
pub const FAILED: &str = "failed";

/// Directory,
/// under the service instance's journal,
/// that holds the plan of the pushes waiting for a new try,
/// so that a restarted service keeps trying them.
pub const PLAN_DIRECTORY: &str = "push-retries";

/// The directory of one state.
pub fn state_directory(
    work_dir: &Path,
    state: &str,
) -> PathBuf {
    return work_dir.join(state);
}

/// What:
///  The order of two directory entries:
/// older first,
/// and by name when the times are equal.
/// Why:
///  `entries_oldest_first` sorts with it;
/// the sort is stable,
/// so equal entries keep their order.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// entries.sort((a, b) => a.time - b.time || (a.name < b.name ? -1 : a.name > b.name ? 1 : 0))
/// ```
pub(crate) fn oldest_first(
    left: &(String, SystemTime),
    right: &(String, SystemTime),
) -> std::cmp::Ordering {
    return match left.1.cmp(&right.1) {
        std::cmp::Ordering::Equal => left.0.cmp(&right.0),
        other => other,
    };
}

/// Separates the parts of a claim's file name;
/// an id is a kind and a hexadecimal object name and holds none.
pub(crate) const NAME_SEPARATOR: char = '~';

/// What:
///  The id an entry of `claimed` or `recovering` is the claim of:
/// the part of its name before the generation.
/// Why:
///   A claim by an earlier release is named by the id alone,
/// so a name with no separator is its own id.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// name.split('~')[0]
/// ```
pub fn id_of_entry(name: &str) -> &str {
    return match name.split_once(NAME_SEPARATOR) {
        Some((id, _generation)) => id,
        None => name,
    };
}

/// What:
///  The name of the file that holds the claim of `id` of the generation `token` as of the reading `stamp`.
/// Why:
///   The generation is unique to one acquisition and the reading says when the holder last proved it was alive,
/// so the name alone tells every other instance whose claim this is and whether it ran out,
/// and a rename of exactly that name is the only way to take it:
/// a holder that renews changes the name,
/// so a take made from an older look finds nothing to take.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// `${id}~${token}~${stamp.encode()}`
/// ```
pub fn claim_file_name(
    id: &str,
    token: &str,
    stamp: &ClaimTime,
) -> String {
    return format!(
        "{id}{NAME_SEPARATOR}{token}{NAME_SEPARATOR}{}",
        stamp.encode()
    );
}

/// The generation and the reading in a claim's file name,
/// or nothing for a name by an earlier release.
pub(crate) fn parse_claim_name(name: &str) -> Option<(&str, ClaimTime)> {
    let (_, rest) = name.split_once(NAME_SEPARATOR)?;
    let (token, stamp) = rest.split_once(NAME_SEPARATOR)?;
    if token.is_empty() || !token.as_bytes().iter().all(u8::is_ascii_hexdigit) {
        return None;
    }
    return Some((token, ClaimTime::decode(stamp)?));
}

/// What:
///  The generation in a claim's file name,
///  or nothing for a name of an earlier release.
/// Why:
///  A snapshot names its copied claim with a state prefix in front,
///  and asks which process that claim names without reading the clock.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// generationOfClaimName(name) // name.split('~')[1]
/// ```
pub(crate) fn generation_of_claim_name(name: &str) -> Option<&str> {
    // What: `split_once` cuts at the separator and `?` gives up on a name with none.
    // Why:  a name without the separator is one an earlier release wrote and names no process tag.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const rest = name.split('~')[1]; if (rest === undefined) return undefined;
    // ```
    let (_, rest) = name.split_once(NAME_SEPARATOR)?;
    // What: `split_once` cuts the generation from the clock reading after it.
    // Why:  the claim's generation is the part before the clock reading.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return rest.split('~')[0];
    // ```
    return Some(match rest.split_once(NAME_SEPARATOR) {
        Some((generation, _stamp)) => generation,
        None => rest,
    });
}

/// A fresh generation:
/// the tag of this process and 32 random hexadecimal digits.
/// The tag is how a later service tells whether the holder of a claim still runs
/// (`claimant_record_and_its_push_programs.rs`);
/// a process that could make none has a generation of the random digits alone,
/// which is judged by its lease.
pub(crate) fn new_generation() -> Result<String, String> {
    return match random_uuid() {
        // What: `unwrap_or("")` gives the empty text when there is no tag.
        // Why:  The generation must be made either way.
        Ok(uuid) => Ok(format!(
            "{}{}",
            crate::waits_logs_names_and_checksums_used_everywhere::who_claimed_a_queued_push_and_whether_it_still_runs::claimant_record_and_its_push_programs::process_tag().unwrap_or(""),
            uuid.replace('-', "")
        )),
        Err(error) => Err(format!(
            "making the generation of a claim failed: {}",
            error.0
        )),
    };
}

/// The names in a state directory with their modification times,
/// oldest first.
pub(crate) fn entries_oldest_first(
    work_dir: &Path,
    state: &str,
) -> Vec<(String, SystemTime)> {
    return matching_entries_oldest_first(work_dir, state, accept_every_name);
}

/// What:
///  Whether a listed name is one this reader takes.
/// Why:
///  `matching_entries_oldest_first` asks a named function rather than a closure this crate cannot keep.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function acceptEveryName(_name: string): boolean {
///   return true;
/// }
/// ```
fn accept_every_name(_name: &str) -> bool {
    return true;
}

/// What:
///  The published records matching a reader's names,
///  ordered by age and then name.
/// Why:
///  A command looking for refused removals shares this folder with unrelated work.
///  Checking the name before asking for its age leaves other jobs off the command's read path.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// list(state).filter(isPublished).filter(accept).map(withTime).sort(oldestFirst);
/// ```
pub(crate) fn matching_entries_oldest_first(
    work_dir: &Path,
    state: &str,
    accept: impl Fn(&str) -> bool,
) -> Vec<(String, SystemTime)> {
    #[cfg(test)]
    count_listing();
    let mut found: Vec<(String, SystemTime)> = Vec::new();
    if let Ok(listing) = std::fs::read_dir(state_directory(work_dir, state)) {
        for entry in listing.flatten() {
            let file_name = entry.file_name();
            let name = file_name.to_string_lossy();
            // A record is staged beside its own name and published over it, so a listing that runs while another
            //  command writes one meets that staging file. It is no record, and every reader here takes a name as
            //  the id of one: the writer publishes it over the record or removes it.
            if !accept(name.as_ref()) || is_a_staging_name(name.as_ref()) {
                continue;
            }
            // An entry whose time cannot be read counts as the oldest.
            let modified: SystemTime = match entry.metadata() {
                Ok(meta) => meta.modified().unwrap_or(SystemTime::UNIX_EPOCH),
                Err(_unreadable) => SystemTime::UNIX_EPOCH,
            };
            found.push((name.into_owned(), modified));
        }
    }
    found.sort_by(oldest_first);
    return found;
}

#[cfg(test)]
thread_local! {
    /// How many listings of a state directory this thread made since the last reading.
    static LISTINGS: std::cell::Cell<usize> = const { std::cell::Cell::new(0) };
}

/// In a control build,
/// count one listing of a state directory.
/// Why:
///   A control proves that a drain of many claims takes one listing per directory rather than one per claim (`RG2`).
///
/// In TS you'd write (pseudocode):
/// ```ts
/// listings += 1
/// ```
#[cfg(test)]
fn count_listing() {
    LISTINGS.with(|listings| {
        listings.set(listings.get() + 1);
    });
}

/// What:
///  How many listings of a state directory this thread made since the last reading,
/// the reading resetting the count.
/// Why:
///   The count is the listing the code itself makes,
/// so a control states how many passes over the queue a drain costs.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const count = listings; listings = 0; return count
/// ```
#[cfg(test)]
pub(crate) fn take_listings() -> usize {
    return LISTINGS.with(std::cell::Cell::take);
}

/// Controls stay out of the release executable.
#[cfg(test)]
#[path = "work_item_state_directories_and_claim_names_tests.rs"]
mod tests;
