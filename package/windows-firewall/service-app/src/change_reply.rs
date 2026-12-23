//! What:
//!     Building the changed reply with every conflict a plan reported.
//! Why:
//!     A command can tell the person that a block wins over an allow.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! export function changedReply(plan: FirewallPlan): Reply
//! ```

/// What:
///     `crate::data::UNDO_WINDOW_SECONDS` is the one-minute undo window.
/// Why:
///     The changed reply reports the remaining undo time.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { UNDO_WINDOW_SECONDS } from './data';
/// ```
use crate::data::UNDO_WINDOW_SECONDS;
/// What:
///     `crate::reconcile::FirewallPlan` holds the plan conflicts and undo window.
/// Why:
///     The reply carries every conflict the plan reported.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { FirewallPlan } from './reconcile';
/// ```
use crate::reconcile::FirewallPlan;
/// What:
///     `wfwc_service_messages::{ Reply, RuleConflictNotice }` are the reply values.
/// Why:
///     The reply carries the conflict notices.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Reply, RuleConflictNotice } from 'wfwc-service-messages';
/// ```
use wfwc_service_messages::{
    Reply,
    RuleConflictNotice,
};

/// What:
///     `changed_reply` builds the changed reply carrying every conflict the plan reported.
/// Why:
///     A command can show the person that a block wins over an allow and name the change undo saw.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function changedReply(plan: FirewallPlan, made_at_unix_seconds: number): Reply
/// ```
pub(crate) fn changed_reply(
    plan: &FirewallPlan,
    made_at_unix_seconds: i64,
) -> Reply {
    let conflicts: Vec<RuleConflictNotice> = plan
        .conflicts
        .iter()
        .map(|conflict| {
            return RuleConflictNotice {
                program: conflict.file.clone(),
                block: conflict.block.clone(),
                allow: conflict.allow.clone(),
            };
        })
        .collect();
    return Reply::Changed {
        undo_remaining_seconds: UNDO_WINDOW_SECONDS as u64,
        undo_made_at_unix_seconds: made_at_unix_seconds,
        conflicts,
    };
}
