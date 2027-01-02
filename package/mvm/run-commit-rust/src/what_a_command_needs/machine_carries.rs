//! What:
//!     The lines a `run-commit` says before renting a machine
//!     about what the machine will carry for the command and why,
//!     and how to add a missing need.
//! Why:
//!     The person reads what preparation the command asked for
//!     and what to name when the calculation found nothing.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // what-a-run-commit-machine-carries.ts
//! ```

/// What:
///     Bring in what one command needs and its reasons.
///     Its sibling would be a separate lines argument per reason list;
///     the sentence reads the one needs record the calculation answered.
/// Why:
///     Each clause of the sentence comes from one reason list of that record.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { RunCommitNeeds } from './run-commit-work-needs.ts';
/// ```
use super::run_commit_needs::RunCommitNeeds;

/// What:
///     How the sentence says to add a need.
///     The sibling would be spelling the names again in each line;
///     one hint serves both lines.
/// Why:
///     Both the carried-needs line and the nothing-recognized line end with how to add a need.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const ADD_NEED_HINT = 'Add missing needs with --needs rust, npm, android, pinned-tools or a package folder';
/// ```
const ADD_NEED_HINT: &str = "Add missing needs with --needs rust, npm, android, android-ndk, pinned-tools, java, windows-target, qml, desktop or a package folder";

/// What:
///     The lines that say what the machine will carry for the command and why.
///     Its sibling would be a line without the nothing-recognized case,
///     which is the line that tells a person to name a need instead.
/// Why:
///     The plan prints this line before the machine is asked for.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// linesOfMachineCarries(needs); // ['this machine will carry ...']
/// ```
pub fn lines_of_machine_carries(needs: &RunCommitNeeds) -> Vec<String> {
    if needs.lock_root.is_none() {
        return Vec::new();
    }
    let mut carried: Vec<String> = Vec::new();
    if !needs.reasons.rust.is_empty() {
        carried.push(format!(
            "Rust and a C compiler (asked by {})",
            needs.reasons.rust.join(", "),
        ));
    }
    if !needs.reasons.npm.is_empty() {
        carried.push(format!(
            "the repository's npm packages (asked by {})",
            needs.reasons.npm.join(", "),
        ));
    }
    if !needs.reasons.android.is_empty() {
        carried.push(format!(
            "the Android SDK and Java (asked by {})",
            needs.reasons.android.join(", "),
        ));
    }
    if !needs.reasons.android_ndk.is_empty() {
        carried.push(format!(
            "the Android NDK (asked by {})",
            needs.reasons.android_ndk.join(", "),
        ));
    }
    if !needs.reasons.java.is_empty() {
        carried.push(format!("Java (asked by {})", needs.reasons.java.join(", "),));
    }
    if !needs.reasons.pinned_tools.is_empty() {
        carried.push(format!(
            "the repository's pinned build tools (asked by {})",
            needs.reasons.pinned_tools.join(", "),
        ));
    }
    if !needs.reasons.qml.is_empty() {
        carried.push(format!(
            "the Qt QML runtime (asked by {})",
            needs.reasons.qml.join(", "),
        ));
    }
    if !needs.reasons.windows_target.is_empty() {
        carried.push(format!(
            "the Windows Rust target and its linker (asked by {})",
            needs.reasons.windows_target.join(", "),
        ));
    }
    if !needs.reasons.desktop.is_empty() {
        carried.push(format!(
            "the desktop packages (asked by {})",
            needs.reasons.desktop.join(", "),
        ));
    }
    if carried.is_empty() {
        return vec![format!(
            "no tool name in the command was recognized, so this machine will carry only what its image has (a script hidden in base64 is not read). {ADD_NEED_HINT}"
        )];
    }
    return vec![format!(
        "this machine will carry {}. {ADD_NEED_HINT}",
        carried.join("; "),
    )];
}
