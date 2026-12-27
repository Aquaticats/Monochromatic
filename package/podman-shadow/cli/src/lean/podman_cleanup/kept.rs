//! What:
//! Why one thing Podman listed stays,
//! as a kind the summary counts and a sentence a person reads.
//! Why:
//! The summary says how many of each kind of thing stayed for each reason,
//! so that a person sees what holds the room without reading a line per image.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! type KeepCause = 'used' | 'parent' | ...; type Kept = [id: string, cause: KeepCause, why: string];
//! export function countedByCause(kept: Kept[]): string
//! ```
/// The sorted table the counts are gathered in.
use std::collections::BTreeMap;

/// Why one thing stays.
/// The order of the variants is the order the summary names them in.
#[derive(Clone, Copy, Debug, Eq, Ord, PartialEq, PartialOrd)]
pub enum KeepCause {
    /// A container in some state uses the image.
    UsedByContainer,
    /// An image that stays is built on this one.
    ParentOfOneThatStays,
    /// A container that is running,
    /// paused,
    /// stopping or being removed.
    InUse,
    /// A container that was made and has not been started.
    NeverStarted,
    /// The infra container of a pod.
    PodInfra,
    /// Podman records no end of a container's last run.
    EndUnread,
    /// A container in a state this release does not know.
    UnknownState,
    /// It is within the day of the build folders:
    /// an image with no name,
    /// or a working container.
    WithinADay,
    /// A named image,
    /// a volume or a stopped container within its grace period.
    WithinGrace,
    /// The current sources name it.
    NamedBySources,
    /// No checkout is remembered,
    /// so nothing with a name goes.
    NoCheckoutRemembered,
    /// A remembered checkout could not be read,
    /// so nothing with a name goes.
    CheckoutUnreadable,
    /// The newest image of its repository.
    NewestOfRepository,
    /// A build of this account runs,
    /// or that cannot be told.
    BuildRunning,
    /// The run's deadline passed first.
    Deadline,
    /// It changed since the listing,
    /// or Podman could not answer about it.
    ChangedOrUnanswered,
    /// Podman did not remove it.
    Refused,
}

/// The words of each reason.
impl KeepCause {
    /// The words the summary puts after the count.
    pub fn words(self) -> &'static str {
        return match self {
            KeepCause::UsedByContainer => "used by a container",
            KeepCause::ParentOfOneThatStays => "under an image that stays, which is built on them",
            KeepCause::InUse => "running, paused, stopping or being removed",
            KeepCause::NeverStarted => "made and not started",
            KeepCause::PodInfra => "the infra container of a pod",
            KeepCause::EndUnread => "with no end Podman recorded",
            KeepCause::UnknownState => "in a state this release does not know",
            KeepCause::WithinADay => "within the day",
            KeepCause::WithinGrace => "within the grace period",
            KeepCause::NamedBySources => "named by the sources",
            KeepCause::NoCheckoutRemembered => "no checkout remembered",
            KeepCause::CheckoutUnreadable => "a remembered checkout could not be read",
            KeepCause::NewestOfRepository => "the newest of a repository",
            KeepCause::BuildRunning => "while a build runs or cannot be ruled out",
            KeepCause::Deadline => "not reached before the deadline",
            KeepCause::ChangedOrUnanswered => "changed or unanswered since the listing",
            KeepCause::Refused => "not removed by Podman",
        };
    }
}

/// One kept thing:
/// its id or name,
/// the kind of reason,
/// and the reason in words.
pub type Kept = (String, KeepCause, String);

/// What:
/// `pub fn counted_by_cause(kept: &[Kept]) -> String` is "3 used by a container;
/// 2 within the day",
/// empty when nothing was kept.
/// Why:
/// It is the summary's answer to what holds the room.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const countedByCause = (kept: Kept[]) => [...countBy(kept)].map(([cause, n]) => `${n} ${words(cause)}`).join('; ');
/// ```
pub fn counted_by_cause(kept: &[Kept]) -> String {
    let mut counts: BTreeMap<KeepCause, usize> = BTreeMap::new();
    for (_, cause, _) in kept {
        *counts.entry(*cause).or_insert(0) += 1;
    }
    let mut parts: Vec<String> = Vec::new();
    for (cause, count) in counts {
        parts.push(format!("{count} {}", cause.words()));
    }
    return parts.join("; ");
}
