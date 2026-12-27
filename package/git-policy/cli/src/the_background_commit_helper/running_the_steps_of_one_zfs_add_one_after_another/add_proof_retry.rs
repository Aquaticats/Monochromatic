//! What:
//!  How many times one ZFS add proves a fresh snapshot after the frozen proof refused,
//!  the durable marker that tells a later command which settle it interrupts,
//!  and the lines a person reads while it happens.
//! Why:
//!  One write to the main checkout between a capture and its snapshot refuses the clone
//!  (`doc/decision/cli-git-zfs-dirty-main-restore-fallback-proof-window-and-slot.md`),
//!  and a batch of adds meets such a write in ordinary work (issue 6974).
//!  Settling only what this add made and proving a second record and snapshot
//!  costs far less than the ignored-file copy it avoids,
//!  while the proof keeps its whole strength.
//!  The marker is written before any destructive step,
//!  so a command killed during a retry or a fallback settle is finished by the next add at the slot,
//!  and it names this add's nonce so another add's marker proves nothing.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const next = nextAfterProofRefusal(attempt, PROOF_ATTEMPT_BOUND); // 'retry' | 'fallback'
//! const marker = readSettleMarker(home, slot, nonce);
//! ```

use super::add_proof_objects::recorded_tree_of_the_mounted_clone;
use crate::extra_working_folders_for_one_project::what_one_zfs_add_asks_the_pool_proves_and_writes_down::add_route_steps_facts_and_refusal::{
    StepRefusal,
    Steps,
};
use crate::making_and_mounting_a_worktree_clone::making_a_clone_of_a_worktree_with_zfs::add_capture_store::settle_name;
use crate::making_and_mounting_a_worktree_clone::the_record_and_the_lock_the_zfs_clone_route_keeps::binding_record::BindingRecord;
use crate::making_and_mounting_a_worktree_clone::the_receipts_and_requests_of_a_clone_mount::request_nonce::RequestNonce;
use crate::waits_logs_names_and_checksums_used_everywhere::saving_files_so_a_crash_leaves_no_half_file::a_record_read_with_the_reason_it_was_refused::{
    ReadRefusal,
    read_regular_file,
};
use crate::waits_logs_names_and_checksums_used_everywhere::saving_files_so_a_crash_leaves_no_half_file::private_storage_replacing_a_record::replace_private_file;
use std::path::{
    Path,
    PathBuf,
};

/// What:
///  How many attempts one add makes before it finishes with Git's own checkout.
/// Why:
///  Two:
///  the first attempt and one retry.
///  The incident of 2026-12-15 measured two adds finishing the clone route in 42 s each,
///  while nine adds whose clone the proof refused took 268 s each and copied 308,351 ignored entries each
///  (issue 6974).
///  One retry costs a clone-sized wait and up to one extra clone to avoid a 268 s ignored-file copy,
///  and a successful second snapshot also keeps the copied tree out of every later snapshot.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const PROOF_ATTEMPT_BOUND = 2;
/// ```
pub(crate) const PROOF_ATTEMPT_BOUND: u32 = 2;

/// The most bytes of one settle marker this reader takes.
const SETTLE_MARKER_LIMIT: u64 = 8 * 1024;

/// The most bytes of the refusal reason the marker keeps.
const SETTLE_REASON_LIMIT: usize = 1024;

/// What:
///  Which settle a marker says an interrupted add was in.
/// Why:
///  A retry settles only this attempt and takes a new record and snapshot;
///  a fallback destroys what the add made and finishes with Git's own checkout.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type SettleNext = 'retry' | 'fallback' | 'fill';
/// ```
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) enum SettleNext {
    /// Settle this attempt and take a new record and snapshot.
    Retry,
    /// Destroy what the add made and finish with Git's own checkout.
    Fallback,
    /// Another mount namespace holds the clone,
    /// so the add keeps it mounted and fills it in place.
    Fill,
}

impl SettleNext {
    /// The word the marker writes.
    pub(crate) fn word(self) -> &'static str {
        return match self {
            SettleNext::Retry => "retry",
            SettleNext::Fallback => "fallback",
            SettleNext::Fill => "fill",
        };
    }

    /// The arm one marker word names.
    pub(crate) fn parse(word: &str) -> Option<SettleNext> {
        return match word {
            "retry" => Some(SettleNext::Retry),
            "fallback" => Some(SettleNext::Fallback),
            "fill" => Some(SettleNext::Fill),
            _ => None,
        };
    }
}

/// What:
///  The one settle marker a killed add left.
/// Why:
///  A later add at the slot reads which settle it continues
///  and how many attempts the killed command had already made.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type SettleMarker = { next: SettleNext; attempt: number; reason: string };
/// ```
#[derive(Clone, Debug, Eq, PartialEq)]
pub(crate) struct SettleMarker {
    /// Which settle the interrupted add was in.
    pub(crate) next: SettleNext,
    /// The attempt the refused proof belonged to.
    pub(crate) attempt: u32,
    /// The proof refusal's own words,
    /// on one line.
    pub(crate) reason: String,
    /// The tree digest the refused attempt left while its clone stood mounted,
    /// or nothing when the clone was already unmounted.
    pub(crate) tree: Option<String>,
}

/// What:
///  Whether a proof refusal at `attempt` retries or falls back.
/// Why:
///  The bound is one rule in one place,
///  so no caller can retry past it or fall back early.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const next = nextAfterProofRefusal(attempt, bound);
/// ```
pub(crate) fn next_after_proof_refusal(
    attempt: u32,
    bound: u32,
) -> SettleNext {
    return match attempt < bound {
        true => SettleNext::Retry,
        false => SettleNext::Fallback,
    };
}

/// The one line of text a marker's reason field carries.
fn reason_on_one_line(reason: &str) -> String {
    let mut kept: String = String::new();
    for character in reason.chars() {
        if kept.len() + character.len_utf8() > SETTLE_REASON_LIMIT {
            break;
        }
        kept.push(match character {
            '\n' | '\r' => ' ',
            other => other,
        });
    }
    return kept;
}

/// What:
///  Publish this add's settle marker before its first destructive step.
/// Why:
///  A kill after this write leaves a state the next add finishes,
///  and the marker carries the nonce,
///  the next settle and the proof refusal's words.
///
/// # Errors
/// The marker cannot be written.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// writeSettleMarker(home, slot, nonce, next, attempt, reason);
/// ```
pub(crate) fn write_settle_marker(
    home: &Path,
    slot: &str,
    nonce: &RequestNonce,
    next: SettleNext,
    attempt: u32,
    reason: &str,
    tree: Option<&str>,
) -> Result<PathBuf, String> {
    let path: PathBuf = home.join(settle_name(slot));
    let mut text: String = format!(
        "nonce={}\nnext={}\nattempt={}\nreason={}\n",
        nonce.as_str(),
        next.word(),
        attempt,
        reason_on_one_line(reason)
    );
    if let Some(digest) = tree {
        text.push_str(format!("tree={digest}\n").as_str());
    }
    if let Err(error) = replace_private_file(path.as_path(), text.as_bytes()) {
        return Err(format!(
            "the settle marker {} cannot be written ({error}), so the add changed nothing",
            path.display()
        ));
    }
    return Ok(path);
}

/// What:
///  Read the settle marker this add's nonce names,
///  or nothing when no marker of this add stands.
/// Why:
///  Another add's leftover marker is not this add's state,
///  and a marker whose lines do not parse is refused rather than guessed at.
///
/// # Errors
/// The marker cannot be read or its lines are not this grammar.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const marker = readSettleMarker(home, slot, nonce); // null when none or another's
/// ```
pub(crate) fn read_settle_marker(
    home: &Path,
    slot: &str,
    nonce: &RequestNonce,
) -> Result<Option<SettleMarker>, String> {
    let path: PathBuf = home.join(settle_name(slot));
    let bytes: Vec<u8> = match read_regular_file(path.as_path(), SETTLE_MARKER_LIMIT) {
        Ok(found) => found,
        Err(ReadRefusal::Missing) => return Ok(None),
        Err(refusal) => {
            return Err(format!(
                "the settle marker {} cannot be read ({refusal:?})",
                path.display()
            ));
        }
    };
    let text: String = match String::from_utf8(bytes) {
        Ok(text) => text,
        Err(_not_text) => return Err(format!("the settle marker {} is not text", path.display())),
    };
    let mut marker_nonce: Option<String> = None;
    let mut next: Option<SettleNext> = None;
    let mut attempt: Option<u32> = None;
    let mut reason: String = String::new();
    let mut tree: Option<String> = None;
    for line in text.lines() {
        let Some((key, value)) = line.split_once('=') else {
            return Err(format!(
                "the settle marker {} holds a line without `=`",
                path.display()
            ));
        };
        match key {
            "nonce" => marker_nonce = Some(String::from(value)),
            "next" => {
                let Some(parsed) = SettleNext::parse(value) else {
                    return Err(format!(
                        "the settle marker {} names next `{value}`, which is neither retry nor fallback",
                        path.display()
                    ));
                };
                next = Some(parsed);
            }
            "attempt" => {
                let parsed = match value.parse::<u32>() {
                    Ok(number) => number,
                    Err(_not_number) => {
                        return Err(format!(
                            "the settle marker {} names attempt `{value}`, which is not a number",
                            path.display()
                        ));
                    }
                };
                attempt = Some(parsed);
            }
            "reason" => reason = String::from(value),
            "tree" => tree = Some(String::from(value)),
            _other => {}
        }
    }
    if marker_nonce.as_deref() != Some(nonce.as_str()) {
        return Ok(None);
    }
    let Some(settle_next) = next else {
        return Err(format!(
            "the settle marker {} names no next settle",
            path.display()
        ));
    };
    let Some(attempt_number) = attempt else {
        return Err(format!(
            "the settle marker {} names no attempt",
            path.display()
        ));
    };
    return Ok(Some(SettleMarker {
        next: settle_next,
        attempt: attempt_number,
        reason,
        tree,
    }));
}

/// Remove the settle marker at the slot,
/// reading a name already gone as done.
pub(crate) fn remove_settle_marker(
    home: &Path,
    slot: &str,
) -> Result<(), String> {
    let path: PathBuf = home.join(settle_name(slot));
    return match std::fs::remove_file(path.as_path()) {
        Ok(()) => Ok(()),
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => Ok(()),
        Err(error) => Err(format!(
            "the settle marker {} cannot be removed ({error})",
            path.display()
        )),
    };
}

/// What:
///  The line a person waiting on the add sees when its copy cannot be put away because something holds it,
///  so the clone stays mounted and the add finishes the worktree from it.
///  It names each process the search for holders found.
/// Why:
///  The person reads why the second snapshot is not taken and which route makes the worktree.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const line = kept_clone_started_line(slot, holders);
/// ```
pub(crate) fn kept_clone_started_line(
    slot: &str,
    holders: &[String],
) -> String {
    // What: `if` as a value, TypeScript's `? :`; `join` glues the list into one text.
    // Why:  a search that names nobody adds no words about who.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const by = holders.length === 0 ? '' : ` by ${holders.join(' and ')}`;
    // ```
    let by: String = if holders.is_empty() {
        String::new()
    } else {
        format!(" by {}", holders.join(" and "))
    };
    return format!(
        "monochromatic-git-policy-cli: the clone for `{slot}` is still held{by}, so the clone stays mounted and this add finishes the worktree from it with Git's own checkout\n"
    );
}

/// What:
///  The line a person waiting on the add sees when it settles a refused attempt and runs the next.
/// Why:
///  It names which attempt runs,
///  what refused the one before,
///  and what the add does before the next proof,
///  so a long wait is never silent about a retry.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const line = retry_started_line(slot, attempt, bound, reason);
/// ```
pub(crate) fn retry_started_line(
    slot: &str,
    refused_attempt: u32,
    next_attempt: u32,
    bound: u32,
    reason: &str,
) -> String {
    return format!(
        "monochromatic-git-policy-cli: the frozen proof refused attempt {refused_attempt} of {bound} for `{slot}`: {reason}\nmonochromatic-git-policy-cli: settling this attempt's clone and snapshot and taking a new record and snapshot for attempt {next_attempt} of {bound}\n"
    );
}

/// What:
///  The line a person waiting on the add sees when the bound is spent and Git's own checkout starts.
/// Why:
///  The fallback can take as long as a checkout,
///  so the person reads that every proof attempt was refused and which route is now making the worktree.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const line = fallback_started_line(slot, bound, reason);
/// ```
pub(crate) fn fallback_started_line(
    slot: &str,
    bound: u32,
    reason: &str,
) -> String {
    return format!(
        "monochromatic-git-policy-cli: the frozen proof refused all {bound} attempts for `{slot}`; settling this attempt's clone and snapshot and finishing the worktree with Git's own checkout (last refusal: {reason})\n"
    );
}

/// What:
///  The last line of an add that finished with Git's own checkout after every proof attempt refused.
/// Why:
///  It names the route that made the worktree,
///  how many attempts refused,
///  the last refusal,
///  and what a person can do at this name now;
///  it never sends them to repeat the add with nothing writing the main checkout.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const line = fallback_route_line(slot, bound, reason);
/// ```
pub(crate) fn fallback_route_line(
    slot: &str,
    bound: u32,
    reason: &str,
    after_copy: &str,
) -> String {
    let why: String = format!("the frozen proof refused all {bound} attempts");
    return settled_fallback_line(slot, why.as_str(), reason, after_copy);
}

/// What:
///  The last line of an add that finished with Git's own checkout after a settle,
///  for the settle that names its own cause.
/// Why:
///  A fallback from a retry settle says the retry settle ended,
///  not that every proof attempt was refused.
pub(crate) fn settled_fallback_line(
    slot: &str,
    cause: &str,
    reason: &str,
    after_copy: &str,
) -> String {
    let next_name: String = format!("{slot}-2");
    return format!(
        "monochromatic-git-policy-cli: made the worktree at `{slot}` with Git's own checkout, because {cause}; the last refusal was: {reason}. {after_copy} A ZFS clone later needs a different worktree name such as `{next_name}`, because the root record keeps this folder's identity and `git worktree remove` does not clear it.\n"
    );
}

/// What:
///  The refusal when a settle of this add could not finish,
///  naming the slot and the two commands that get it out of its state.
/// Why:
///  The marker makes the next add at the same name continue the settle,
///  and the removal's own command gets the slot out of a half-filled worktree,
///  so both commands are named in one line a person can follow.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const line = settleRefusedLine(slot, reason);
/// ```
pub(crate) fn settle_refused_line(
    slot: &str,
    reason: &str,
) -> String {
    return format!(
        "the settle of `{slot}` stopped: {reason}. The add left its settle marker and records for the same slot. Ways forward: run the add again at `{slot}`, which continues this settle, or remove the worktree with `git worktree remove --force -- {slot}`"
    );
}

/// What:
///  The refusal when the fallback settle could not finish,
///  naming the same slot and both commands that get the slot out of its state.
/// Why:
///  The marker makes the next add at the same name continue the settle,
///  and the removal's own command gets the slot out of a half-filled worktree;
///  the sentence says both so a person picks the one that fits what they wrote.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const line = fallbackFailedLine(slot, reason);
/// ```
pub(crate) fn fallback_failed_line(
    slot: &str,
    reason: &str,
) -> String {
    return format!(
        "the settle of `{slot}` stopped: {reason}. The add left its settle marker and records for the same slot. Ways forward: run the add again at `{slot}`, which continues this settle, or remove the worktree with `git worktree remove --force -- {slot}`"
    );
}

/// Controls stay out of the release executable.
/// Keep the settle marker a resume must not rewrite,
/// or copy the original mount evidence into a fresh one.
pub(crate) fn settle_marker_tree(
    steps: &Steps<'_>,
    record: &BindingRecord,
    next: SettleNext,
    attempt: u32,
    reason: &str,
) -> Result<Option<String>, StepRefusal> {
    if let Some(marker) =
        read_settle_marker(steps.home_path, steps.route.slot.as_str(), &record.nonce)
            .map_err(StepRefusal::refused)?
    {
        return Ok(marker.tree);
    }
    let tree: Option<String> = recorded_tree_of_the_mounted_clone(steps, record)?;
    write_settle_marker(
        steps.home_path,
        steps.route.slot.as_str(),
        &record.nonce,
        next,
        attempt,
        reason,
        tree.as_deref(),
    )
    .map_err(StepRefusal::refused)?;
    return Ok(tree);
}

#[cfg(test)]
#[path = "add_proof_retry_tests.rs"]
mod tests;
