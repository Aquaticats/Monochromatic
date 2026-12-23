//! What:
//!     Conflicts between a port allow and blocked programs listening on that port.
//! Why:
//!     Windows lets a program's incoming block win over the port allow,
//!     so the clash must be reported.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! export function listenerConflicts(core: ServiceCore, listeners: WindowsPath[], allow: Rule,
//!   now: number, boot: number): RuleConflict[]
//! ```

/// What:
///     `crate::core::ServiceCore` is the stored answer state the conflict check reads.
/// Why:
///     The block and present-file signer come from the core.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { ServiceCore } from './core';
/// ```
use crate::core::ServiceCore;
/// What:
///     `wfwc_rule_core::{ Rule, RuleConflict, WindowsPath }` are the answer and conflict values.
/// Why:
///     The check returns the same conflict shape the rule core uses.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Rule, RuleConflict, WindowsPath } from 'wfwc-rule-core';
/// ```
use wfwc_rule_core::{
    Action,
    Rule,
    RuleConflict,
    Target,
    WindowsPath,
    answers_for_file,
};

/// What:
///     `listener_conflicts` returns blocks that win over one port allow for listening programs.
/// Why:
///     The command can report that a blocked listener stays blocked on the opened port.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function listenerConflicts(core, listeners, allow, now, boot): RuleConflict[]
/// ```
pub(crate) fn listener_conflicts(
    core: &ServiceCore,
    listeners: &[WindowsPath],
    allow: &Rule,
    now_unix_seconds: i64,
    current_boot_id: u32,
) -> Vec<RuleConflict> {
    let mut conflicts: Vec<RuleConflict> = Vec::new();
    for listener in listeners {
        let signer: Option<String> = core.signer_for_present(listener);
        let answers = answers_for_file(
            core.data.rules.as_slice(),
            listener,
            signer.as_deref(),
            now_unix_seconds,
            current_boot_id,
        );
        for rule in answers {
            if rule.action != Action::Block {
                continue;
            }
            let unlimited_block: bool = match &rule.target {
                Target::Program {
                    limit,
                    ..
                } => limit.is_none(),
                Target::Folder {
                    ..
                } => true,
                Target::Port {
                    ..
                } => false,
            };
            if !unlimited_block {
                continue;
            }
            let conflict: RuleConflict = RuleConflict {
                file: listener.clone(),
                block: rule.clone(),
                allow: allow.clone(),
            };
            if !conflicts.contains(&conflict) {
                conflicts.push(conflict);
            }
        }
    }
    return conflicts;
}
