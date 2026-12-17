//! What:
//!  Whether one typed `git push` asks Git to force or delete a ref,
//!  read from Git's own push table and the configuration a bare push reads.
//! Why:
//!  The forced-push policy needs only the pushes that carry a force spelling or a deletion;
//!  every other push returns before any Git start, so an unforced push pays nothing.
//!  The command words are read by `command_push`, never by a second tokenizer,
//!  and the configuration is inspected only for a bare push whose refspecs Git builds from settings.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const intent = pushIntent(region); // 'not-force' | 'bare-check-configuration' | 'force'
//! const configured = configuredPushMayForce(snapshot);
//! ```

use crate::running_the_real_git_program::reading_every_git_setting_once_and_looking_them_up::config_snapshot::{
    ConfigSnapshot,
    Lookup,
};
use crate::understanding_the_git_command_you_typed::what_each_git_command_accepts::command_push::{
    parse_push_region,
    push_shape,
};
use std::ffi::OsString;

/// The branch this policy protects.
pub(crate) const PROTECTED_BRANCH: &str = "main";

/// The remote ref that names the protected branch.
pub(crate) const PROTECTED_REF: &str = "refs/heads/main";

/// What one push's arguments say about forcing.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) enum PushIntent {
    /// The command is malformed, a dry run, or names no force or deletion.
    NotForce,
    /// A bare push with no force spelling of its own:
    ///  only the configuration can make it force a ref.
    BareNeedsConfigurationCheck,
    /// The command asks Git to force a ref.
    Force,
    /// The command asks Git only to delete a ref.
    Delete,
}

/// What one refspec byte string asks for:
///  a leading `+` forces and an empty source deletes.
fn refspec_intent(spec: &[u8]) -> PushIntent {
    let unforced: &[u8] = spec.strip_prefix(b"+").unwrap_or(spec);
    if unforced.len() != spec.len() {
        return PushIntent::Force;
    }
    if unforced == b":" {
        return PushIntent::NotForce;
    }
    let source: &[u8] = match unforced.iter().rposition(|byte| *byte == b':') {
        Some(position) => &unforced[..position],
        None => unforced,
    };
    if source.is_empty() {
        return PushIntent::Delete;
    }
    return PushIntent::NotForce;
}

/// The stronger of two intents, with forcing stronger than deleting.
fn stronger(
    first: PushIntent,
    second: PushIntent,
) -> PushIntent {
    if first == PushIntent::Force || second == PushIntent::Force {
        return PushIntent::Force;
    }
    if first == PushIntent::Delete || second == PushIntent::Delete {
        return PushIntent::Delete;
    }
    return PushIntent::NotForce;
}

/// Whether `key` is `remote.<name>.<variable>`.
fn remote_variable(
    key: &str,
    variable: &str,
) -> bool {
    let Some(rest) = key.strip_prefix("remote.") else {
        return false;
    };
    let Some((name, found)) = rest.rsplit_once('.') else {
        return false;
    };
    return !name.is_empty() && found == variable;
}

/// What a bare push's configuration may make it do:
///  a configured forced or deleting `remote.<name>.push`, or a true `remote.<name>.mirror`.
pub(crate) fn configured_push_intent(snapshot: &ConfigSnapshot) -> PushIntent {
    let mut intent: PushIntent = PushIntent::NotForce;
    for entry in snapshot.entries() {
        if remote_variable(entry.key.as_str(), "push")
            && let Some(value) = entry.value.as_deref()
        {
            intent = stronger(intent, refspec_intent(value));
        }
        if remote_variable(entry.key.as_str(), "mirror")
            && snapshot.bool_value(entry.key.as_str()) == Lookup::Found(true)
        {
            intent = PushIntent::Force;
        }
    }
    return intent;
}

/// Whether a push region asks Git to force or delete a ref,
///  or is a bare push whose refspecs come from configuration.
pub(crate) fn push_intent(region: &[OsString]) -> PushIntent {
    let Ok(parsed) = parse_push_region(region, &[]) else {
        return PushIntent::NotForce;
    };
    if parsed.dry_run {
        return PushIntent::NotForce;
    }
    let Some(shape) = push_shape(region) else {
        return PushIntent::NotForce;
    };
    let mut intent: PushIntent =
        if parsed.force || parsed.force_with_lease || parsed.mirror || shape.mirror {
            PushIntent::Force
        } else if parsed.prune || parsed.delete || shape.deletes {
            PushIntent::Delete
        } else {
            PushIntent::NotForce
        };
    for spec in &shape.refspecs {
        intent = stronger(intent, refspec_intent(spec.as_encoded_bytes()));
    }
    if intent != PushIntent::NotForce {
        return intent;
    }
    let bare: bool = shape.refspecs.is_empty() && !shape.branches && !shape.tags && !shape.mirror;
    if bare {
        return PushIntent::BareNeedsConfigurationCheck;
    }
    return PushIntent::NotForce;
}

/// Whether any destination ref the dry run reported is the protected branch.
pub(crate) fn targets_the_protected_branch(targets: &[String]) -> bool {
    return targets.iter().any(|target| return target == PROTECTED_REF);
}

/// Whether the dry run would delete the protected branch.
pub(crate) fn deletes_the_protected_branch(deletions: &[String]) -> bool {
    return deletions
        .iter()
        .any(|target| return target == PROTECTED_REF);
}

/// Refspec reading stays out of the release executable.
#[cfg(test)]
#[path = "forced_push_region_tests.rs"]
mod tests;
