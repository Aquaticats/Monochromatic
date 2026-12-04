//! What:
//!  The retirement of an earlier release's units,
//!  as the controls beside this file ask for it and before its behaviour is written.
//! Why:
//!  The control of a behaviour is committed before the behaviour,
//!  so this file holds each function the controls call with an empty answer,
//!  and the commit after this one writes what each of them does.
//!  A red run of the controls on this tree is the proof that they read the behaviour and not themselves.

use crate::service_server_start_what_a_start_needs::ServerToStart;
use std::path::{
    Path,
    PathBuf,
};
use std::process::Child;

/// What:
///  The retirement an earlier release's start needs,
///  which removes nothing and asks nothing until its commit.
/// Why:
///  The start calls it before it looks at the address,
///  and this empty answer is what the controls must refuse.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// retireTheEarlierRelease(server) // []
/// ```
pub(crate) fn retire_the_earlier_release(_server: &ServerToStart) -> Vec<PathBuf> {
    return Vec::new();
}

/// What:
///  The removal of an earlier release's files and the stop of its socket units,
///  which does neither until its commit.
/// Why:
///  The controls call this function directly for each file it may remove and each ask it may make.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// retireEarlierUnits(runtimeDir, instance, client) // []
/// ```
pub(crate) fn retire_earlier_units(
    _runtime_dir: &Path,
    _instance: &str,
    _stop_client: Option<&Path>,
) -> Vec<PathBuf> {
    return Vec::new();
}

/// What:
///  The stop of this worktree's socket units through the manager's own client,
///  which answers that nothing was asked until its commit.
/// Why:
///  The controls read the words the client is given and the bound the ask keeps.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// stopUnitsWith(client, instance, endAndReap) // false
/// ```
pub(crate) fn stop_units_with(
    _client: &Path,
    _instance: &str,
    _end_and_reap: Box<dyn FnOnce(Child) + Send>,
) -> bool {
    return false;
}

/// What:
///  The words the manager's own client is given for one worktree,
///  which are none until its commit.
/// Why:
///  A control holds the words the client was given to the manager's own name for a socket unit.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// stopArguments('3f9a') // []
/// ```
pub(crate) fn stop_arguments(_instance: &str) -> Vec<String> {
    return Vec::new();
}

/// What:
///  The manager's own client to stop a unit with,
///  which is none until its commit.
/// Why:
///  A control holds this answer to the two facts that say the manager is this session's own.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// stopClientOfThisSession(manager) // undefined
/// ```
pub(crate) fn stop_client_of_this_session(_manager: Option<&Path>) -> Option<PathBuf> {
    return None;
}

/// What:
///  What is done with a client the bound ended,
///  which is nothing until its commit.
/// Why:
///  The seam a control hands in stands in for this function,
///  and the real one ends and reaps a child.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function endAndReapOffThePath(child) {}
/// ```
#[cfg(test)]
pub(crate) fn end_and_reap_off_the_path(_child: Child) {}

/// Controls of the earlier release's units stay out of the release executable.
#[cfg(test)]
#[path = "service_server_earlier_release_units_tests.rs"]
mod tests;
