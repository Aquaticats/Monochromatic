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
//! and only the same boot,
//! namespace and machine lets its number and its start tick decide.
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

use crate::holder_identity_parts_and_the_readers_own_facts::{
    ReaderView,
    current_reader_view,
    non_empty,
};
use crate::pid_namespace::{
    current_pid_namespace,
    is_other_namespace,
};
use crate::process_identity::{
    is_birth_identity,
    process_birth_identity,
};
use crate::worktree_copy_error::WorktreeCopyError;
use crate::worktree_copy_owner::CopyOwner;
use crate::worktree_copy_stage_claim_record::read_claim;
use crate::worktree_copy_stage_maker_record::BOOT_SEPARATOR;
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
///  The parts of an identity this release writes:
/// its birth identity,
/// the boot it was read in,
/// and the PID namespace.
/// Why:
///   The parts are read from their order alone,
/// as the writer spells them,
/// so the words this module says about one part cannot disagree with the rule that judged it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const [birth, boot, scope] = identity.split('#'); // always three
/// ```
fn parts_of(identity: &str) -> (&str, Option<&str>, Option<&str>) {
    let mut parts = identity.splitn(3, BOOT_SEPARATOR);
    return (parts.next().unwrap_or(identity), parts.next(), parts.next());
}

/// What:
///  Why the process the record names is gone.
/// Why:
///   An ended boot and a process of this boot that no longer runs are different facts,
/// and a person who reads the second looks for a process that is there.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const why = goneWords(identity, thisBoot); // 'the boot it ran in has ended' | 'no process carries its number and start'
/// ```
fn gone_words(
    identity: &str,
    boot_now: Option<&str>,
) -> String {
    let (_, boot, _) = parts_of(identity);
    if let (Some(recorded), Some(here)) = (boot, boot_now)
        && recorded != here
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
/// a boot this host cannot read or compare with,
/// a record whose parts are not the kinds of text an identity holds,
/// or a platform that would not report on the process.
/// The parts are asked in the order the rule in `service_index_identity::holder_state_in` asks them,
/// so the reason names the first one that decided.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const reason = unjudgedWords(pid, identity, bootNow); // the one part that could not be compared
/// ```
fn unjudged_words(
    pid: i64,
    identity: &str,
) -> String {
    let (birth, _, _) = parts_of(identity);
    if !is_birth_identity(birth) {
        return String::from("the start time it names is not one this host reads");
    }
    return format!("the platform would not report on process {pid}");
}

/// What:
///  What the records of one claim say about the process that made its stage.
/// Why:
///   This is the whole answer the removal of a copy's stage rests on:
/// the record beside the claim,
/// checked against the process the claim itself names,
/// and judged by the rule that judges every holder of this wrapper:
/// a boot that has ended ends every process in it,
/// another PID namespace means its number says nothing here,
/// and only this boot and this namespace let its number and its start decide.
/// Anything less keeps the folder,
/// and the reason is the words the person reads.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const standing = await makerStanding(claim);
/// ```
pub(crate) fn maker_standing(claim: &Path) -> Result<MakerStanding, WorktreeCopyError> {
    return maker_standing_in(claim, &current_reader_view());
}

/// What:
///  What the records of one stage say about the process that made it,
/// judged against the reader's own facts the caller hands in.
/// Why:
///   A control that asks what another machine's,
/// another boot's or a `/proc` that does not agree with this process would make of a record hands those facts in,
/// and the command asks this process's own.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const standing = await makerStandingIn(claim, view);
/// ```
pub(crate) fn maker_standing_in(
    claim: &Path,
    view: &ReaderView,
) -> Result<MakerStanding, WorktreeCopyError> {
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
        MakerRecord::Absent => match named.as_ref() {
            Some(claim_owner) => StageMaker {
                container,
                pid: claim_owner.pid,
                identity: claim_owner.birth_identity.clone(),
            },
            None => {
                return Ok(MakerStanding::Unjudged {
                    pid: None,
                    reason: String::from("its claim names no process this release reads"),
                });
            }
        },
    };
    let boot_now: Option<&str> = non_empty(view.boot);
    let (_, boot, scope) = parts_of(maker.identity.as_str());
    // A stage is a folder of this machine's filesystem, so a record naming another machine can only be a record
    // of another stage; the namespace is the part that decides whether this process table means anything, and the
    // claim's own token names it for every release before this one.
    let recorded_scope: Option<&str> = match scope {
        Some(recorded) => Some(recorded),
        None => named
            .as_ref()
            .and_then(|claim_owner| return claim_owner.pid_namespace.as_deref()),
    };
    if is_other_namespace(recorded_scope, current_pid_namespace().as_deref()) {
        return Ok(MakerStanding::Unjudged {
            pid: Some(maker.pid),
            reason: format!(
                "it names the PID namespace {}, which is not this command's, so its process number means nothing here",
                recorded_scope.unwrap_or_default()
            ),
        });
    }
    if let (Some(recorded), Some(here)) = (boot, boot_now)
        && recorded != here
    {
        return Ok(MakerStanding::Gone {
            pid: maker.pid,
            why: gone_words(maker.identity.as_str(), boot_now),
        });
    }
    // A record that names no boot cannot be told from a record of another boot whose number and start a process of
    // this one carries, so its number and start decide only when nothing of that number runs.
    return Ok(match process_birth_identity(maker.pid) {
        Ok(None) => MakerStanding::Gone {
            pid: maker.pid,
            why: gone_words(maker.identity.as_str(), boot_now),
        },
        Ok(Some(now)) if now == first_part(maker.identity.as_str()) => MakerStanding::Running {
            pid: maker.pid,
        },
        Ok(Some(_)) => MakerStanding::Gone {
            pid: maker.pid,
            why: gone_words(maker.identity.as_str(), boot_now),
        },
        Err(_unreported) => MakerStanding::Unjudged {
            pid: Some(maker.pid),
            reason: unjudged_words(maker.pid, maker.identity.as_str()),
        },
    });
}

/// The birth identity an identity begins with.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const birth = identity.split('#')[0];
/// ```
fn first_part(identity: &str) -> &str {
    return parts_of(identity).0;
}

/// Controls stay out of the release executable.
#[cfg(test)]
#[path = "worktree_copy_stage_maker_standing_tests.rs"]
mod tests;
