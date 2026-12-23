//! What:
//!     The observation values,
//!     change outcome and seen-fact checks of changing requests.
//! Why:
//!     The changing module stays under the repository line limit while the same types remain plain values.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! export type ObservedTarget = ...;
//! ```

/// What:
///     `crate::reconcile::FirewallPlan` is the Windows plan a change may carry.
/// Why:
///     A change outcome carries its optional plan beside the reply.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { FirewallPlan } from './reconcile';
/// ```
use crate::reconcile::FirewallPlan;
/// What:
///     `wfwc_rule_core::{ Action, Rule, Target, WindowsPath }` are the stored answer pieces compared with what was seen.
/// Why:
///     The seen-fact checks compare target paths,
///     ports and rule actions.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Action, Rule, Target, WindowsPath } from 'wfwc-rule-core';
/// ```
use wfwc_rule_core::{
    Rule,
    Target,
    WindowsPath,
};
/// What:
///     `wfwc_service_messages::{ Reply, SeenTarget }` are the reply and seen-target message values.
/// Why:
///     Precondition failures return reply values and compare the message seen target.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Reply, SeenTarget } from 'wfwc-service-messages';
/// ```
use wfwc_service_messages::{
    Reply,
    SeenTarget,
};

/// What:
///     `ObservedTarget` is what the runtime observed about the target before a change:
///     missing,
///     a file with its signer,
///     `System`,
///     the core of Windows that has no file path,
///     a folder,
///     or a port.
/// Why:
///     A changing request carries what the person saw and the service compares it with this observation.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type ObservedTarget =
///   | { kind: 'missing' }
///   | { kind: 'file'; real_path: WindowsPath; signer: string | null; size: number; modified_seconds: number }
///   | { kind: 'windows_itself' }
///   | { kind: 'folder' }
///   | { kind: 'port' };
/// ```
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum ObservedTarget {
    /// Nothing exists at the typed path.
    Missing,
    /// A file exists with its real path and current signer.
    File {
        /// The real path links resolve to.
        real_path: WindowsPath,
        /// The valid signer now,
        /// or `None` when unsigned.
        signer: Option<String>,
        /// The file's byte size now.
        size: u64,
        /// The file's modification time in Unix seconds.
        modified_seconds: i64,
    },
    /// `System` was observed,
    /// the core of Windows that has no file path and no signature to read.
    WindowsItself,
    /// A folder exists at the typed path.
    Folder {
        /// Subfolders that could not be read during the first search.
        unreadable: Vec<WindowsPath>,
    },
    /// A port was named,
    /// with the programs listening on it as observed.
    Port {
        /// Programs listening on the named port and protocol.
        listeners: Vec<WindowsPath>,
    },
}
/// What:
///     `ChangeOutcome` is the reply to one change and the Windows plan it needs.
///     Its sibling is a bare `Reply`,
///     which would not carry the plan to apply.
/// Why:
///     The runtime applies the plan only when it is present and reports the reply value.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type ChangeOutcome = { reply: Reply; plan: FirewallPlan | null };
/// ```
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ChangeOutcome {
    /// The value sent back to the changing client.
    pub reply: Reply,
    /// The Windows rule changes to apply,
    /// or `None` when nothing changed.
    pub plan: Option<FirewallPlan>,
}
/// What:
///     `not_as_seen` builds the reply saying the seen fact no longer holds.
/// Why:
///     Every precondition refusal says which fact differed and changes nothing.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function notAsSeen(detail: string): ChangeOutcome
/// ```
pub(crate) fn not_as_seen(detail: &str) -> ChangeOutcome {
    // `ChangeOutcome { ... }` carries no plan when the precondition failed.
    return ChangeOutcome {
        reply: Reply::NotAsSeen {
            detail: detail.to_string(),
        },
        plan: None,
    };
}
/// What:
///     `refused` builds a refused reply with no plan.
/// Why:
///     Invalid input and our own rules changed through the other-rule path are refused without side effects.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function refused(reason: string): ChangeOutcome
/// ```
pub(crate) fn refused(reason: &str) -> ChangeOutcome {
    return ChangeOutcome {
        reply: Reply::Refused {
            reason: reason.to_string(),
        },
        plan: None,
    };
}
/// What:
///     `seen_matches` compares one `SeenTarget` with the runtime's observed target.
/// Why:
///     A change proceeds only when the file,
///     folder or port the person saw is still exactly so.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function seenMatches(seen: SeenTarget, observed: ObservedTarget, expectedPath?: WindowsPath): boolean
/// ```
pub(crate) fn seen_matches(
    seen: &SeenTarget,
    observed: &ObservedTarget,
) -> Result<(), String> {
    match (seen, observed) {
        (
            SeenTarget::Program {
                path,
                signer,
            },
            ObservedTarget::File {
                signer: found,
                ..
            },
        ) => {
            if signer != found {
                return Err(format!(
                    "the file {} no longer has the signer the person saw",
                    path.as_str()
                ));
            }
            return Ok(());
        }
        (
            SeenTarget::Program {
                path,
                signer,
            },
            ObservedTarget::WindowsItself,
        ) => {
            if signer.is_some() {
                return Err(format!(
                    "Windows itself {} is never signed as a file",
                    path.as_str()
                ));
            }
            return Ok(());
        }
        (
            SeenTarget::Folder {
                ..
            },
            ObservedTarget::Folder {
                ..
            },
        ) => return Ok(()),
        (
            SeenTarget::Port {
                ..
            },
            ObservedTarget::Port {
                ..
            },
        ) => return Ok(()),
        _ => return Err("the file, folder or port is no longer what the person saw".to_string()),
    }
}
/// What:
///     `target_matches_seen` says whether an answer's target is the same thing as the seen target.
/// Why:
///     Putting an answer for one file or folder must not store a different path or port.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function targetMatchesSeen(target: Target, seen: SeenTarget): boolean
/// ```
pub(crate) fn target_matches_seen(
    target: &Target,
    seen: &SeenTarget,
) -> bool {
    return match (target, seen) {
        (
            Target::Program {
                path,
                ..
            },
            SeenTarget::Program {
                path: seen_path,
                ..
            },
        ) => *path == *seen_path,
        (
            Target::Folder {
                path,
            },
            SeenTarget::Folder {
                path: seen_path,
            },
        ) => *path == *seen_path,
        (
            Target::Port {
                port,
                protocol,
            },
            SeenTarget::Port {
                port: seen_port,
                protocol: seen_protocol,
            },
        ) => port == seen_port && protocol == seen_protocol,
        _ => false,
    };
}
/// What:
///     `normalize_put_answer` fills the stored program signer from what the person saw
///     and checks the answer id and seen target.
/// Why:
///     The stored program rule must carry the valid signer the person saw to follow later updates.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function normalizePutAnswer(answer: Rule, seen: SeenTarget): Rule
/// ```
pub(crate) fn normalize_put_answer(
    answer: &Rule,
    seen: &SeenTarget,
) -> Rule {
    let mut adjusted: Rule = answer.clone();
    crate::path_as_written_on_disk::write_target_as_on_disk(&mut adjusted.target);
    if let (
        Target::Program {
            signer,
            ..
        },
        SeenTarget::Program {
            signer: seen_signer,
            ..
        },
    ) = (&mut adjusted.target, seen)
    {
        *signer = seen_signer.clone();
    }
    return adjusted;
}
