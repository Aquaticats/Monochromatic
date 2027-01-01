//! What:
//!  The lifecycle points at which policies run,
//!  their wire spellings,
//!  and which points this executable can serve.
//! Why:
//!  A policy runs only for the triggers it declares.
//!  A trigger whose lifecycle is not ported must be answered as "unavailable",
//!  never as an empty result that would read
//!      as "checked and clean".
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // type PolicyTrigger = 'pre-forward' | 'post-commit' | 'manual-push' | 'direct-check' | 'direct-fix';
//! ```

/// What:
///  One lifecycle point.
///  An `enum` is a closed set of named alternatives.
///       `#[derive(...)]` asks the compiler to generate copying (`Clone`,
///  `Copy`),
///  debug printing (`Debug`) and `==` (`Eq`,
///  `PartialEq`).
/// Why:
///   The set is fixed by the event format,
///  where each event names its trigger.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type PolicyTrigger = 'pre-forward' | 'post-commit' | 'manual-push' | 'direct-check' | 'direct-fix';
/// ```
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Trigger {
    /// Before a wrapped Git command is forwarded.
    PreForward,
    /// After a commit landed,
    ///  against the landed commit.
    PostCommit,
    /// Before a manual `git push`,
    ///  against newly published content.
    ManualPush,
    /// `git monochromatic-git-policy-cli check`.
    DirectCheck,
    /// `git monochromatic-git-policy-cli fix`.
    DirectFix,
}

/// What:
///  The wire spelling of a trigger.
///  `&'static str` is text baked into the program
///       for its whole run (sibling `String` would be an owned copy).
/// Why:
///   Events print exactly the spellings the incumbent emitted.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function triggerName(trigger: PolicyTrigger): string { return trigger; }
/// ```
pub fn trigger_name(trigger: Trigger) -> &'static str {
    // `match` picks one arm per variant; the compiler refuses the code if one is forgotten.
    match trigger {
        Trigger::PreForward => return "pre-forward",
        Trigger::PostCommit => return "post-commit",
        Trigger::ManualPush => return "manual-push",
        Trigger::DirectCheck => return "direct-check",
        Trigger::DirectFix => return "direct-fix",
    }
}

/// What:
///  Whether this executable implements the lifecycle a trigger belongs to.
/// Why:
///  Every lifecycle is ported:
/// the exhaustive match below answers true for each variant,
/// and a new variant fails to compile until it is answered here.
///  The engine still checks this before running a lifecycle,
/// so a future unported variant gets a typed "unavailable" instead of running zero policies and looking clean.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const ported = (trigger: Trigger): boolean => true;
/// ```
pub fn trigger_is_ported(trigger: Trigger) -> bool {
    match trigger {
        Trigger::PreForward
        | Trigger::PostCommit
        | Trigger::ManualPush
        | Trigger::DirectCheck
        | Trigger::DirectFix => {
            return true;
        }
    }
}

/// Trigger sets,
///  spellings and the ported set stay out of the release executable.
#[cfg(test)]
#[path = "points_at_which_policies_run_tests.rs"]
mod tests;
