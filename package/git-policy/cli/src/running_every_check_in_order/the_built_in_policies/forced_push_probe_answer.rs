//! What:
//!  What the forced-push check learns from a dry run of the typed push:
//!  the destination refs Git named,
//!  and whether Git refused the push instead.
//! Why:
//!  The check sits in the policy folder and the probe in the push folder;
//!  this answer lets the lifecycle pass the probe in without the policy folder naming a file of the push folder.
//!  `GitRefused` carries nothing because Git's own words are the real push's answer;
//!  an unreadable probe carries the reason its notice names.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! type ProbedRefs = { targets: string[]; deletions: string[] };
//! type PushProbeFailure = { kind: 'git-refused' } | { kind: 'unreadable'; message: string };
//! ```

/// What:
///  The destination refs one dry run reported.
///  `Vec<String>` is an owned list of decoded ref names.
/// Why:
///  The policy compares them with `refs/heads/main`:
///  `targets` holds every reported destination,
///  `deletions` those Git would delete.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type ProbedRefs = { targets: string[]; deletions: string[] };
/// ```
#[derive(Clone, Debug, Eq, PartialEq)]
pub(crate) struct ProbedRefs {
    /// Every destination ref Git named,
    ///  including up-to-date and rejected ones.
    pub targets: Vec<String>,
    /// Every destination ref Git would delete.
    pub deletions: Vec<String>,
}

/// What:
///  Why the forced-push check got no refs from the probe.
/// Why:
///  Git's refusal means the real push will refuse itself and needs no wrapper sentence;
///  an unreadable probe lets the push run with one notice naming the reason.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type PushProbeFailure = { kind: 'git-refused' } | { kind: 'unreadable'; message: string };
/// ```
#[derive(Clone, Debug, Eq, PartialEq)]
pub(crate) enum PushProbeFailure {
    /// Git's dry run itself ended with a refusal before any destination.
    GitRefused,
    /// The wrapper could not read the probe's answer.
    Unreadable(String),
}
