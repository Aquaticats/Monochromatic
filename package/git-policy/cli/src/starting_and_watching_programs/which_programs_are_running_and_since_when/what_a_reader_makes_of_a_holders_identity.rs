//! What:
//!  What a reader makes of the holder an identity names:
//!  gone,
//!  running,
//!  or unknown,
//!  with the one check that decided an unknown,
//!  and whether the holder may be on another machine at all.
//! Why:
//!  A lock's marker and a stage's maker record name their holder the same way,
//!  so one rule judges both,
//!  and a rule written twice would answer two ways the day one copy is widened.
//!  The rule compares like with like or says unknown:
//!  a boot that has ended ends every process in it,
//!  and beyond that a part of the text that is not the kind of text it stands for,
//!  a machine that is not this reader's,
//!  a boot that cannot be told from another machine's,
//!  a `/proc` that does not number the reader as the operating system does,
//!  and a namespace that is not this reader's each keep the holder from being judged.
//!  Only the same boot,
//!  namespace and machine lets its number and its start decide.
//!  The parts and the reader's own facts are read in `holder_identity_parts_and_the_readers_own_facts.rs`.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const state = holderStateIn({ pid, parts }, view, ask); // { kind: 'gone' } | { kind: 'running' } | { kind: 'unknown', why }
//! ```

use crate::starting_and_watching_programs::which_programs_are_running_and_since_when::holder_identity_parts_and_the_readers_own_facts::{
    HolderParts,
    ReaderView,
    has_a_birth_of_this_platform,
    is_boot_id,
    is_machine_id,
    is_pid_scope,
};
use crate::starting_and_watching_programs::which_programs_are_running_and_since_when::telling_one_process_from_a_reused_number::ProcessIdentityError;

/// What a reader makes of the holder an identity names.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) enum HolderState {
    /// No such process,
    /// a process born since,
    /// or a boot that has ended.
    Gone,
    /// The process runs now,
    /// in the same boot,
    /// on the same machine and in the same PID namespace.
    Running,
    /// The reader cannot compare,
    /// and `WhyUnknown` names the first check that kept it from doing so.
    Unknown(WhyUnknown),
}

/// What:
///  The one check that kept a holder from being judged.
/// Why:
///   The person a notice is written for reads which comparison failed,
///   and a check that is not named cannot be looked at:
///   a boot this host cannot read is not another boot,
///   and a machine this host cannot name is not another machine.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type WhyUnknown = 'no process named' | 'birth shape' | 'boot shape' | ... ;
/// ```
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) enum WhyUnknown {
    /// The record names no process at all.
    NoProcessNamed,
    /// The start tick is not the platform's spelling of one.
    BirthShape,
    /// The boot part is not the kind of text a boot ID is.
    BootShape,
    /// The namespace part is not the kind of text a namespace is.
    ScopeShape,
    /// The machine part is not the kind of text a machine ID is.
    MachineShape,
    /// The machine part names a machine that is not this reader's.
    AnotherMachine,
    /// The record names a boot and no machine,
    /// and this reader has a machine,
    /// so it cannot tell a reboot of its own host from another machine's boot.
    BootOfNoMachine,
    /// The record names a boot this reader cannot read.
    BootNotReadHere,
    /// This reader's `/proc` does not number it as the operating system does,
    /// so no process number here can be compared.
    ProcfsDoesNotAgree,
    /// The namespace part names a namespace that is not this reader's.
    AnotherNamespace,
    /// The platform would not report on the process.
    PlatformRefused,
}

/// What:
///  What a reader with the view `view` makes of `holder`,
/// asking `ask` about the process.
/// Why:
///   This is the whole rule:
/// a boot that has ended ends every process in it,
/// and every other comparison either agrees or says unknown,
/// so a deletion never rests on a part this reader could not compare.
/// A holder the record does not name is unknown,
/// as it always was:
/// such a record could be a dead instance's or a live one's on another machine.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// holderStateIn(holder, view, ask) // HolderState
/// ```
pub(crate) fn holder_state_in(
    holder: Option<(i64, HolderParts<'_>)>,
    view: &ReaderView<'_>,
    ask: &dyn Fn(i64) -> Result<Option<String>, ProcessIdentityError>,
) -> HolderState {
    let Some((pid, parts)) = holder else {
        return HolderState::Unknown(WhyUnknown::NoProcessNamed);
    };
    // A part of an identity stands for one value in one spelling, so a part written another way is no part this reader
    // can compare: two spellings of one boot read as two boots, and a text read as another boot or another process is
    // proof that the holder is gone. A part that is not the kind of text it stands for was written by another shape of
    // writer: one that cannot read the boot ID of its host leaves that part out and its PID namespace stands where the
    // boot belongs, a boot keeps the dashes the kernel prints where a writer copied it as it is, and a machine part
    // with nothing in it names no machine.
    if !has_a_birth_of_this_platform(&parts) {
        return HolderState::Unknown(WhyUnknown::BirthShape);
    }
    if let Some(recorded) = parts.boot
        && !is_boot_id(recorded)
    {
        return HolderState::Unknown(WhyUnknown::BootShape);
    }
    if let Some(recorded) = parts.scope
        && !is_pid_scope(recorded)
    {
        return HolderState::Unknown(WhyUnknown::ScopeShape);
    }
    // A holder on another machine, or one whose machine ID is not valid, is never gone: a different boot ID there says
    // nothing about it.
    if let Some(recorded) = parts.machine {
        if !is_machine_id(recorded) {
            return HolderState::Unknown(WhyUnknown::MachineShape);
        }
        if view.machine != Some(recorded) {
            return HolderState::Unknown(WhyUnknown::AnotherMachine);
        }
    }
    // A holder with no machine ID (an earlier release's, or a host with none) cannot tell a reboot of this machine from
    // a holder on another one. A reader that has a machine ID of its own therefore reads another boot there as unknown;
    // a reader with none has nothing better and keeps the earlier reading.
    if parts.machine.is_none()
        && view.machine.is_some()
        && matches!(parts.boot, Some(recorded) if !view.boot.is_empty() && recorded != view.boot)
    {
        return HolderState::Unknown(WhyUnknown::BootOfNoMachine);
    }
    if let Some(recorded) = parts.boot
        && !view.boot.is_empty()
        && recorded != view.boot
    {
        return HolderState::Gone;
    }
    // A boot the reader cannot read is no proof of another boot, and a `/proc` that does not number this process as the
    // operating system does numbers the other process just as badly.
    if !view.procfs_agrees {
        return HolderState::Unknown(WhyUnknown::ProcfsDoesNotAgree);
    }
    if parts.boot.is_some() && view.boot.is_empty() {
        return HolderState::Unknown(WhyUnknown::BootNotReadHere);
    }
    if let Some(recorded) = parts.scope
        && view.scope != Some(recorded)
    {
        return HolderState::Unknown(WhyUnknown::AnotherNamespace);
    }
    // `match` on the platform's answer: no process is a gone holder, the recorded start is a live one, another start means
    // the number was reused, and a refusal to look is unknown.
    match ask(pid) {
        Ok(None) => return HolderState::Gone,
        Ok(Some(now)) if now == parts.birth => return HolderState::Running,
        Ok(Some(_)) => return HolderState::Gone,
        Err(_refused) => return HolderState::Unknown(WhyUnknown::PlatformRefused),
    }
}

/// Whether the holder the identity names cannot be proven to be on this machine,
/// so that no boot ID can say it is gone:
/// it names a machine ID
///  that is not this reader's (or none is valid),
/// or it names none and a boot other than this one,
/// or it names no process at all.
pub(crate) fn holder_is_elsewhere_in(
    holder: Option<(i64, HolderParts<'_>)>,
    view: &ReaderView<'_>,
) -> bool {
    let Some((_, parts)) = holder else {
        return true;
    };
    return match parts.machine {
        Some(recorded) => !is_machine_id(recorded) || view.machine != Some(recorded),
        None => {
            view.machine.is_some()
                && matches!(parts.boot, Some(recorded) if !view.boot.is_empty() && recorded != view.boot)
        }
    };
}

#[cfg(test)]
#[path = "what_a_reader_makes_of_a_holders_identity_tests.rs"]
mod tests;
