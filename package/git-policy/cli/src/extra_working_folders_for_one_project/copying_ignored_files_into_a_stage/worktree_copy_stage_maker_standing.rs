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
//! (`what_a_reader_makes_of_a_holders_identity.rs`,
//! read by the commit service's `holder_state_in`):
//! a process of an ended boot of this machine is gone,
//! a process of another PID namespace,
//! of another machine,
//! of a boot nobody can place on this machine,
//! or one this command's `/proc` cannot number is unknown and is never taken for dead,
//! and only the same boot,
//! namespace and machine lets its number and its start tick decide.
//! A deletion reads one part more strictly than a lock does:
//! a record that names no PID namespace,
//! or a command that cannot read its own,
//! names no process table this command can look in,
//! so the stage is kept and the person is told which part was missing.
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

use monochromatic_starting_and_watching_programs::which_programs_are_running_and_since_when::holder_identity_parts_and_the_readers_own_facts::{
    HolderParts,
    ReaderView,
    current_reader_view,
    split_identity,
};
use monochromatic_starting_and_watching_programs::which_programs_are_running_and_since_when::telling_one_process_from_a_reused_number::{
    ProcessIdentityError,
    process_birth_identity,
};
use monochromatic_starting_and_watching_programs::which_programs_are_running_and_since_when::what_a_reader_makes_of_a_holders_identity::{
    HolderState,
    WhyUnknown,
    holder_state_in,
};
use crate::waits_logs_names_and_checksums_used_everywhere::the_failure_and_the_item_names_of_ignored_file_copies::worktree_copy_error::WorktreeCopyError;
use crate::waits_logs_names_and_checksums_used_everywhere::the_failure_and_the_item_names_of_ignored_file_copies::worktree_copy_owner::CopyOwner;
use crate::extra_working_folders_for_one_project::copying_ignored_files_into_a_stage::worktree_copy_stage_claim_record::read_claim;
use crate::extra_working_folders_for_one_project::copying_ignored_files_into_a_stage::worktree_copy_stage_maker_record::{
    MakerRecord,
    StageMaker,
    maker_record_beside,
};
use std::cell::Cell;
use std::rc::Rc;
use std::path::{
    Path,
    PathBuf,
};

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
        /// The folder this proof permits the caller to consider for removal.
        container: PathBuf,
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
///  Why the process the record names is gone,
///  and which of the two shapes of this boot's answer it rests on:
///  a number no process carries at all,
///  or a number another process carries with a start that is not the recorded one.
/// Why:
///   An ended boot and a process of this boot that no longer runs are different facts,
/// and a person who reads the second looks for a process that is there.
/// The two shapes of that second answer are different facts too:
///  `ps` shows no process at the number in one of them and a live one in the other,
///  so a line saying nothing carries the number is untrue where a process stands at it,
///  and the words say the number is carried by a process whose start is not the maker's.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const why = goneWords(parts, view, numberCarriedByAnother); // 'the boot it ran in has ended' | 'no process carries its number and start' | 'another process carries its number with another start'
/// ```
fn gone_words(
    parts: &HolderParts<'_>,
    view: &ReaderView<'_>,
    number_carried_by_another_process: bool,
) -> String {
    if let Some(recorded) = parts.boot
        && recorded != view.boot
    {
        return format!(
            "the boot it ran in ({recorded}) has ended, and no process of an ended boot runs"
        );
    }
    return match number_carried_by_another_process {
        true => String::from(
            "another process of this boot carries its number, and its start is not the one its identity names",
        ),
        false => String::from(
            "no process of this boot carries its number and the start time its identity names",
        ),
    };
}

/// What:
///  The platform's answer about the maker's number,
///  noting whether a process other than the maker carries it.
/// Why:
///   The rule answers `Gone` for a number no process carries and for a number another process carries with another start,
///  and the words a person reads differ between them;
///  the answer is read once here so the sentence cannot be guessed beside it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const answer = theNumberAndWhoCarriesIt(recordedBirth, carried, pid);
/// ```
fn the_number_and_who_carries_it(
    recorded_birth: &str,
    carried_by_another: &Cell<bool>,
    pid: i64,
) -> Result<Option<String>, ProcessIdentityError> {
    let answer: Result<Option<String>, ProcessIdentityError> = process_birth_identity(pid);
    if let Ok(Some(start)) = answer.as_ref()
        && start.as_str() != recorded_birth
    {
        carried_by_another.set(true);
    }
    return answer;
}

/// What:
///  Why the process the record names cannot be judged.
/// Why:
///   The person needs the one part that made the comparison impossible:
/// a part of the record that is not the kind of text it stands for,
/// a namespace or a machine or a boot this command cannot compare,
/// a `/proc` that does not number this command as the operating system does,
/// or a platform that would not report on the process.
/// The parts are asked in the order the rule asks them,
/// so the reason names the first one that decided.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const reason = unjudgedWords(pid, why); // the one part that could not be compared
/// ```
fn unjudged_words(
    why: WhyUnknown,
    parts: &HolderParts<'_>,
) -> String {
    let scope: &str = parts.scope.unwrap_or_default();
    return match why {
        WhyUnknown::NoProcessNamed => String::from("its claim names no process this release reads"),
        WhyUnknown::BirthShape => {
            String::from("the start time it names is not one this host reads")
        }
        WhyUnknown::BootShape => {
            String::from("the boot it names is not the kind of text a boot identifier is")
        }
        WhyUnknown::ScopeShape => {
            String::from("the PID namespace it names is not the kind of text a namespace is")
        }
        WhyUnknown::MachineShape => {
            String::from("the machine it names is not the kind of text a machine identifier is")
        }
        WhyUnknown::AnotherMachine => {
            String::from("it names another machine, so no boot of this one says anything about it")
        }
        WhyUnknown::BootOfNoMachine => String::from(
            "it names another boot and no machine, so nothing says whether that boot is this machine's",
        ),
        WhyUnknown::BootNotReadHere => String::from("it names a boot this command cannot read"),
        WhyUnknown::ProcfsDoesNotAgree => String::from(
            "this command's /proc does not number it as the operating system does, so no process number here can be compared",
        ),
        WhyUnknown::AnotherNamespace => format!(
            "it names the PID namespace {scope}, which is not this command's, so its process number means nothing here"
        ),
        WhyUnknown::PlatformRefused => String::from("the platform would not report on the process"),
    };
}

/// What:
///  What the records of one claim say about the process that made its stage,
///  judged against this command's own facts.
/// Why:
///   This is the whole answer the removal of a copy's stage rests on:
/// the record beside the claim,
/// checked against the process the claim itself names,
/// and judged by the rule that judges every holder of this wrapper,
/// with a namespace read strictly because a stage is deleted and a lock is only kept.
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
///  judged against the reader's own facts the caller hands in.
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
            let mut pid: Option<i64> = None;
            if let Some(claim_owner) = named.as_ref() {
                pid = Some(claim_owner.pid);
            }
            return Ok(MakerStanding::Unjudged {
                pid,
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
    let parts: HolderParts<'_> = split_identity(maker.identity.as_str());
    // A record written before this release names no PID namespace at all, and the claim beside it does: the claim's own
    // token is where the namespace of every such record is, and it is read only when the record itself names none.
    let claim_scope: Option<String> = match parts.scope {
        Some(_) => None,
        None => match named.as_ref() {
            Some(named_owner) => match named_owner.pid_namespace.as_deref() {
                Some(link) => monochromatic_starting_and_watching_programs::which_programs_are_running_and_since_when::holder_identity_parts_and_the_readers_own_facts::scope_of_link(link),
                None => None,
            },
            None => None,
        },
    };
    let recorded: HolderParts<'_> = match (parts.scope, claim_scope.as_deref()) {
        (Some(_), _) => parts,
        (None, Some(scope)) => HolderParts {
            scope: Some(scope),
            ..parts
        },
        // A deletion cannot look in a process table it cannot name, so a namespace absent from both the record and the
        // claim keeps the stage rather than being read as this command's.
        (None, None) => {
            return Ok(MakerStanding::Unjudged {
                pid: Some(maker.pid),
                reason: String::from(
                    "neither its record nor its claim names a PID namespace, so no process table here is shown to be the one its number belongs to",
                ),
            });
        }
    };
    // What: the platform's answer about the maker's number, kept as the rule asks it.
    // Why: the rule answers `Gone` both for a number nothing carries and for one another process carries with another
    // start, and a person who reads `ps` sees the difference (the alpha.56 read's L5).
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const carried = { anotherProcess: false }; const ask = (pid) => theNumberAndWhoCarriesIt(recorded.birth, carried, pid);
    // ```
    let carried_by_another: Rc<Cell<bool>> = Rc::new(Cell::new(false));
    let recorded_birth: String = recorded.birth.to_owned();
    let carried_inside: Rc<Cell<bool>> = Rc::clone(&carried_by_another);
    let ask = boxed_maker_ask(move |pid: i64| {
        return the_number_and_who_carries_it(
            recorded_birth.as_str(),
            carried_inside.as_ref(),
            pid,
        );
    });
    // `match` on the rule's answer: only a proved-gone maker removes the stage, and each other answer keeps it in words
    // the person reads.
    return Ok(
        match holder_state_in(Some((maker.pid, recorded)), view, ask.as_ref()) {
            HolderState::Gone => MakerStanding::Gone {
                container: maker.container,
                pid: maker.pid,
                why: gone_words(&recorded, view, carried_by_another.get()),
            },
            HolderState::Running => MakerStanding::Running {
                pid: maker.pid,
            },
            HolderState::Unknown(why) => MakerStanding::Unjudged {
                pid: Some(maker.pid),
                reason: unjudged_words(why, &recorded),
            },
        },
    );
}

/// What:
///  Give a `'static` maker question the boxed shape the holder check asks for.
/// Why:
///  The closure ends here,
///  where its callee requires `'static`,
///  rather than at a borrowed `&dyn Fn` argument.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function boxedMakerAsk(ask: (pid: number) => unknown): (pid: number) => unknown { return ask; }
/// ```
fn boxed_maker_ask<Ask>(
    ask: Ask,
) -> Box<dyn Fn(i64) -> Result<Option<String>, ProcessIdentityError>>
where
    Ask: Fn(i64) -> Result<Option<String>, ProcessIdentityError> + 'static,
{
    return Box::new(ask);
}

/// Controls stay out of the release executable.
#[cfg(test)]
#[path = "worktree_copy_stage_maker_standing_tests.rs"]
mod tests;
