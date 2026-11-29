//! What:
//!  What the records of one stage say about the process that made it:
//!  gone,
//!  running,
//!  or nothing this command can compare.
//! Why:
//!  A stage a plain copy fills has no record of the object its creation made,
//! so that copy's stage was reported and never removed for ever,
//! while the record of the process that claimed it named exactly the one fact a person needs.
//! The judgement is the one every holder of this wrapper already gets
//! (`service_index_identity.rs`,
//! `holder_state_in`):
//! a process of an ended boot is gone,
//! a process of another PID namespace,
//! of another machine,
//! or one this command's `/proc` cannot number is unknown and is never taken for dead,
//! and only the same boot, namespace and machine lets its number and its start tick decide.
//! A record another release wrote names the process,
//! its start and its PID namespace and no boot,
//! and its number and start decide as they always did.
//! A record that names no process at all decides nothing.
//! So only a stage whose maker is provably gone is removed,
//! and every other answer keeps it and is said to the person.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const standing = await makerStanding(claim); // gone | running(pid) | unjudged(reason)
//! ```

use crate::claim_time::{
    is_boot_id,
    is_machine_id,
};
use crate::pid_namespace::{
    current_pid_namespace,
    is_other_namespace,
};
use crate::process_identity::{
    is_birth_identity,
    process_birth_identity,
};
use crate::service_index_identity::{
    BOOT_SEPARATOR,
    HolderState,
    ReaderView,
    holder_state_in,
    is_pid_scope,
};
use crate::worktree_copy_error::WorktreeCopyError;
use crate::worktree_copy_owner::CopyOwner;
use crate::worktree_copy_stage_claim_record::read_claim;
use crate::worktree_copy_stage_maker_record::{
    MakerRecord,
    StageMaker,
    maker_record_beside,
};
use std::path::Path;

/// What:
///  What the records of a stage say about the process that made it.
/// Why:
///   The reaping removes a stage only on the first answer,
/// keeps it on the other two,
/// and the person reads which one it got and what to do about it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type MakerStanding = { kind: 'gone'; pid: number; why: string } | { kind: 'running'; pid: number } | { kind: 'unjudged'; pid?: number; reason: string };
/// ```
#[derive(Clone, Debug, Eq, PartialEq)]
pub(crate) enum MakerStanding {
    /// The process that made the stage is proved not to run:
    /// no process of an ended boot runs,
    /// and no process of this one carries its number and its start.
    Gone {
        /// The process the record names.
        pid: i64,
        /// Why it is gone,
        /// in the words the person reads.
        why: String,
    },
    /// The process that made the stage is proved to run now.
    Running {
        /// The process the record names.
        pid: i64,
    },
    /// Nothing the records hold proves the process gone or running.
    Unjudged {
        /// The process the record names,
        /// when it names one.
        pid: Option<i64>,
        /// Why it cannot be judged,
        /// in the words the person reads.
        reason: String,
    },
}

/// What:
///  The parts of an identity:
/// its birth identity,
/// the boot,
/// the PID namespace and the machine,
/// each where the record names it.
/// Why:
///   The identity's parts are read from their order alone,
/// as `service_index_identity.rs` writes and reads them,
/// so the words this module says about one part cannot disagree with the rule that judged it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const parts = identity.split('#'); // [birth, boot?, scope?, machine?]
/// ```
fn parts_of(identity: &str) -> (&str, Option<&str>, Option<&str>, Option<&str>) {
    let mut parts = identity.splitn(4, BOOT_SEPARATOR);
    let birth: &str = parts.next().unwrap_or(identity);
    return (birth, parts.next(), parts.next(), parts.next());
}

/// What:
///  Why the process the record names is gone.
/// Why:
///   An ended boot and a process of this boot that no longer runs are different facts,
/// and a person who reads the second looks for a process that is there.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const why = goneWords(identity, view); // 'the boot it ran in has ended' | 'no process carries its number and start'
/// ```
fn gone_words(
    identity: &str,
    view: &ReaderView<'_>,
) -> String {
    let (_, boot, _, _) = parts_of(identity);
    if let Some(recorded) = boot
        && !view.boot.is_empty()
        && recorded != view.boot
    {
        return format!(
            "the boot it ran in ({recorded}) has ended, and no process of an ended boot runs"
        );
    }
    return String::from(
        "no process of this boot carries its number and the start time its identity names",
    );
}

/// What:
///  Why the process the record names cannot be judged.
/// Why:
///   The person needs the one part that made the comparison impossible:
/// a boot this host cannot compare with,
/// another PID namespace,
/// another machine,
/// a `/proc` that numbers this command differently,
/// or a record whose parts are not the kinds of text an identity holds.
/// The parts are asked in the order the rule in `holder_state_in` asks them,
/// so the reason names the first one that decided,
/// and a text this release does not read is named as that.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const reason = unjudgedWords(pid, identity, view); // the one part that could not be compared
/// ```
fn unjudged_words(
    pid: i64,
    identity: &str,
    view: &ReaderView<'_>,
) -> String {
    let (birth, boot, scope, machine) = parts_of(identity);
    if !is_birth_identity(birth) {
        return String::from("the start time it names is not one this host reads");
    }
    if let Some(recorded) = boot
        && !is_boot_id(recorded)
    {
        return format!("the boot it names ({recorded}) is not one this host reads");
    }
    if let Some(recorded) = scope
        && !is_pid_scope(recorded)
    {
        return format!("the PID namespace it names ({recorded}) is not one this host reads");
    }
    if let Some(recorded) = machine
        && (!is_machine_id(recorded) || view.machine != Some(recorded))
    {
        return format!("it names the machine {recorded}, which is not this one");
    }
    if machine.is_none()
        && view.machine.is_some()
        && matches!(boot, Some(recorded) if !view.boot.is_empty() && recorded != view.boot)
    {
        return String::from(
            "it names another boot and no machine, so it may be a command on another machine",
        );
    }
    if !view.procfs_agrees {
        return String::from(
            "this command's /proc numbers this process differently from the way the system does",
        );
    }
    if boot.is_some() && view.boot.is_empty() {
        return String::from(
            "this host's boot identity cannot be read, so the boot it names cannot be compared",
        );
    }
    if let Some(recorded) = scope
        && view.scope != Some(recorded)
    {
        return format!(
            "it names the PID namespace {recorded}, which is not this command's, so its process number means nothing here"
        );
    }
    return format!("the platform would not report on process {pid}");
}

/// What:
///  What the records of one claim say about the process that made its stage.
/// Why:
///   This is the whole answer the removal of a copy's stage rests on:
/// the record beside the claim,
/// checked against the process the claim itself names,
/// judged by the rule that judges every holder of this wrapper.
/// Anything less keeps the folder,
/// and the reason is the words the person reads.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const standing = await makerStanding(claim);
/// ```
pub(crate) fn maker_standing(claim: &Path) -> Result<MakerStanding, WorktreeCopyError> {
    let Some((container, owner)) = read_claim(claim)? else {
        return Ok(MakerStanding::Unjudged {
            pid: None,
            reason: String::from(
                "its claim does not read as this release writes it, so the process that made the stage is not named",
            ),
        });
    };
    let named: Option<CopyOwner> = owner.as_deref().and_then(CopyOwner::from_token);
    let maker: StageMaker = match maker_record_beside(claim) {
        MakerRecord::Recorded(made) => {
            if made.container.as_path() != container {
                return Ok(MakerStanding::Unjudged {
                    pid: Some(made.pid),
                    reason: format!(
                        "the record of the process that made it names another folder ({})",
                        made.container.display()
                    ),
                });
            }
            if let Some(claim_owner) = named.as_ref()
                && claim_owner.pid != made.pid
            {
                return Ok(MakerStanding::Unjudged {
                    pid: Some(made.pid),
                    reason: format!(
                        "its claim names process {} and the record of the process that made it names {}",
                        claim_owner.pid, made.pid
                    ),
                });
            }
            made
        }
        MakerRecord::Unreadable(reason) => {
            return Ok(MakerStanding::Unjudged {
                pid: named.as_ref().map(|claim_owner| return claim_owner.pid),
                reason,
            });
        }
        // A record another release wrote names the process, its start and its PID namespace, and no boot.
        MakerRecord::Absent => match named {
            Some(claim_owner) => {
                if is_other_namespace(
                    claim_owner.pid_namespace.as_deref(),
                    current_pid_namespace().as_deref(),
                ) {
                    return Ok(MakerStanding::Unjudged {
                        pid: Some(claim_owner.pid),
                        reason: format!(
                            "it names the PID namespace {}, which is not this command's, so its process number means nothing here",
                            claim_owner.pid_namespace.unwrap_or_default()
                        ),
                    });
                }
                StageMaker {
                    container,
                    pid: claim_owner.pid,
                    identity: claim_owner.birth_identity,
                }
            }
            None => {
                return Ok(MakerStanding::Unjudged {
                    pid: None,
                    reason: String::from("its claim names no process this release reads"),
                });
            }
        },
    };
    let view: ReaderView<'static> = ReaderView::current();
    let holder: (i64, String) = (maker.pid, maker.identity.clone());
    return Ok(
        match holder_state_in(Some(&holder), &view, &process_birth_identity) {
            HolderState::Gone => MakerStanding::Gone {
                pid: maker.pid,
                why: gone_words(maker.identity.as_str(), &view),
            },
            HolderState::Running => MakerStanding::Running {
                pid: maker.pid,
            },
            HolderState::Unknown => MakerStanding::Unjudged {
                pid: Some(maker.pid),
                reason: unjudged_words(maker.pid, maker.identity.as_str(), &view),
            },
        },
    );
}

/// Controls stay out of the release executable.
#[cfg(test)]
#[path = "worktree_copy_stage_maker_standing_tests.rs"]
mod tests;
