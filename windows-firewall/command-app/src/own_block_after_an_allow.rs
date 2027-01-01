//! What:
//!     Finding out from the service's answer whether an earlier decision of the person
//!     still blocks what was just allowed.
//! Why:
//!     The service decides about the real programs behind all links and knows it.
//!     The person has to hear it instead of "Done."
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! export function ownBlockAfterAnAllow(changed: Rule | undefined, conflicts: RuleConflictNotice[]): Screen | undefined
//! ```

/// What:
///     `wfwc_rule_core::screen::{ Screen, own_block_wins_screen }` are a screen
///     and the one that names the decision in the way.
/// Why:
///     The words stand in one place with all others.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Screen, ownBlockWinsScreen } from 'wfwc_rule_core';
/// ```
use wfwc_rule_core::screen::{
    Screen,
    own_block_wins_screen,
};
/// What:
///     `wfwc_rule_core::{ Rule, Target, WindowsPath }` are a decision,
///     what it is about and a path.
/// Why:
///     The decision that was just made is told from others by its id,
///     and the one in the way is named by its path.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Rule, Target, WindowsPath } from 'wfwc_rule_core';
/// ```
use wfwc_rule_core::{
    Rule,
    Target,
    WindowsPath,
};
/// What:
///     `wfwc_service_messages::RuleConflictNotice` is one program with the block and the allow about it.
/// Why:
///     The service sends one for every program that stays blocked.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { RuleConflictNotice } from 'wfwc_service_messages';
/// ```
use wfwc_service_messages::RuleConflictNotice;

/// What:
///     `own_block_after_an_allow` makes the screen,
///     or returns `None` when nothing is in the way of `changed`.
///     With several blocks in the way the first one is named with its programs.
/// Why:
///     Older conflicts between other decisions are in the list too,
///     and this change has nothing to do with them.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function ownBlockAfterAnAllow(changed: Rule | undefined, conflicts: RuleConflictNotice[]): Screen | undefined
/// ```
pub(crate) fn own_block_after_an_allow(
    changed: Option<&Rule>,
    conflicts: &[RuleConflictNotice],
) -> Option<Screen> {
    // `?` leaves with `None` when no decision was made.
    let allowed: &Rule = changed?;
    let first: &RuleConflictNotice = conflicts
        .iter()
        .find(|notice| return notice.allow.id == allowed.id)?;
    let blocked_place: &WindowsPath = match &first.block.target {
        Target::Program {
            path,
            ..
        }
        | Target::Folder {
            path,
        } => path,
        Target::Port {
            ..
        } => return None,
    };
    let mut still_blocked: Vec<WindowsPath> = Vec::new();
    for notice in conflicts {
        if notice.allow.id == allowed.id && notice.block.id == first.block.id {
            still_blocked.push(notice.program.clone());
        }
    }
    return Some(own_block_wins_screen(
        still_blocked.as_slice(),
        blocked_place,
    ));
}
