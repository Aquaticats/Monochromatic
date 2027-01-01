//! What:
//!  Whether one typed `git push` asks Git to force a ref,
//!  read from Git's own push table and the configuration a bare push reads.
//! Why:
//!  The forced-push policy needs only the pushes that carry a force spelling;
//!  every other push returns before any Git start,
//!  so an unforced push pays nothing.
//!  The command words are read by `command_push`,
//!  never by a second tokenizer,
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
    /// The command is malformed,
    /// a dry run,
    /// or names no force.
    NotForce,
    /// A bare push with no force spelling of its own:
    ///  only the configuration can make it force a ref.
    BareNeedsConfigurationCheck,
    /// The command asks Git to force a ref.
    Force,
}

/// The text of one configuration value.
fn text_of(value: &[u8]) -> Option<String> {
    return String::from_utf8(value.to_vec()).ok();
}

/// Whether one destination ref is the protected branch.
fn is_protected(target: &String) -> bool {
    return target == PROTECTED_REF;
}

/// Whether one refspec byte string asks Git to force a ref.
///  A leading `+` forces unless its source is empty,
///  which deletes the destination.
fn refspec_forces(spec: &[u8]) -> bool {
    let Some(unforced) = spec.strip_prefix(b"+") else {
        return false;
    };
    return !unforced.is_empty() && unforced.first() != Some(&b':');
}

/// The remote name of `remote.<name>.<variable>`.
fn remote_name<'a>(
    key: &'a str,
    variable: &str,
) -> Option<&'a str> {
    let rest = key.strip_prefix("remote.")?;
    let (name, found) = rest.rsplit_once('.')?;
    if name.is_empty() || found != variable {
        return None;
    }
    return Some(name);
}

/// The remote a bare push names as its repository,
/// when it names one.
pub(crate) fn push_repository(region: &[OsString]) -> Option<String> {
    let shape = push_shape(region)?;
    return shape.repository?.into_string().ok();
}

/// The last value written for `key`.
fn configured_value(
    snapshot: &ConfigSnapshot,
    key: &str,
) -> Option<String> {
    let mut found: Option<String> = None;
    for entry in snapshot.entries() {
        if entry.key != key {
            continue;
        }
        found = entry.value.as_deref().and_then(text_of);
    }
    return found;
}

/// The remote a bare push sends to when it names none.
fn default_remote(
    snapshot: &ConfigSnapshot,
    branch: Option<&str>,
) -> String {
    if let Some(name) = branch
        && let Some(remote) =
            configured_value(snapshot, format!("branch.{name}.pushremote").as_str())
    {
        return remote;
    }
    if let Some(remote) = configured_value(snapshot, "remote.pushdefault") {
        return remote;
    }
    if let Some(name) = branch
        && let Some(remote) = configured_value(snapshot, format!("branch.{name}.remote").as_str())
    {
        return remote;
    }
    return String::from("origin");
}

/// What a bare push's configuration may make it do:
///  a configured forced `remote.<name>.push`,
///  or a true `remote.<name>.mirror`,
///  for the remote the push sends to.
pub(crate) fn configured_push_intent(
    snapshot: &ConfigSnapshot,
    repository: Option<&str>,
    branch: Option<&str>,
) -> PushIntent {
    let remote: String = match repository {
        Some(name) => String::from(name),
        None => default_remote(snapshot, branch),
    };
    let mut intent: PushIntent = PushIntent::NotForce;
    for entry in snapshot.entries() {
        if let Some(name) = remote_name(entry.key.as_str(), "push") {
            if name != remote {
                continue;
            }
            if let Some(value) = entry.value.as_deref()
                && refspec_forces(value)
            {
                intent = PushIntent::Force;
            }
        }
        if let Some(name) = remote_name(entry.key.as_str(), "mirror") {
            if name != remote {
                continue;
            }
            if snapshot.bool_value(entry.key.as_str()) == Lookup::Found(true) {
                intent = PushIntent::Force;
            }
        }
    }
    return intent;
}

/// Whether a push region asks Git to force a ref,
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
    if parsed.force || parsed.force_with_lease || parsed.mirror || shape.mirror {
        return PushIntent::Force;
    }
    for spec in &shape.refspecs {
        if refspec_forces(spec.as_encoded_bytes()) {
            return PushIntent::Force;
        }
    }
    let bare: bool = shape.refspecs.is_empty() && !shape.branches && !shape.tags && !shape.mirror;
    if bare {
        return PushIntent::BareNeedsConfigurationCheck;
    }
    return PushIntent::NotForce;
}

/// Whether any destination ref the dry run reported is the protected branch.
pub(crate) fn targets_the_protected_branch(targets: &[String]) -> bool {
    return targets.iter().any(is_protected);
}

/// Refspec reading stays out of the release executable.
#[cfg(test)]
#[path = "forced_push_region_tests.rs"]
mod tests;
