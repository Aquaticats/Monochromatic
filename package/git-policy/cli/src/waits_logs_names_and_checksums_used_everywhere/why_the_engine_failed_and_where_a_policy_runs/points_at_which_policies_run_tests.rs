//! What:
//!  Trigger spellings,
//!  each shipped policy's trigger set,
//!  and the ported lifecycles.
//! Why:
//!  A trigger missing from a policy's set silently skips that policy at one lifecycle point,
//!  and an unported lifecycle read as ported would run nothing and look clean.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // expect(policyTriggers('require-root')).toEqual(['pre-forward', 'direct-check']);
//! ```

/// The table under test and the registry it is keyed by.
use super::{
    Trigger,
    trigger_is_ported,
    trigger_name,
};
/// The five triggers in the order the incumbent declares them.
const ALL: &[Trigger] = &[
    Trigger::PreForward,
    Trigger::PostCommit,
    Trigger::ManualPush,
    Trigger::DirectCheck,
    Trigger::DirectFix,
];

/// Each trigger prints the incumbent's spelling.
#[test]
fn triggers_print_their_wire_spelling() {
    let mut names: Vec<&str> = Vec::<&str>::new();
    for &trigger in ALL {
        names.push(trigger_name(trigger));
    }
    assert_eq!(
        names,
        [
            "pre-forward",
            "post-commit",
            "manual-push",
            "direct-check",
            "direct-fix"
        ]
    );
}

/// Every lifecycle is ported.
#[test]
fn every_lifecycle_is_ported() {
    let mut ported: Vec<Trigger> = Vec::<Trigger>::new();
    for &trigger in ALL {
        if trigger_is_ported(trigger) {
            ported.push(trigger);
        }
    }
    assert_eq!(
        ported,
        [
            Trigger::PreForward,
            Trigger::PostCommit,
            Trigger::ManualPush,
            Trigger::DirectCheck,
            Trigger::DirectFix
        ]
    );
}
