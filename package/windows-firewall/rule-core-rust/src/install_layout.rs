//! What:
//!     The install marker file and texts and the suffix used for kept older program files.
//! Why:
//!     Setup,
//!     service takeover and the console's running-version lookup share these names instead of keeping copies.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! export const INSTALL_LAYOUT_MARKER_FILE = 'wfwc.layout';
//! export const INSTALL_LAYOUT_MARKER_TEXT = 'design-g';
//! export const INSTALL_LAYOUT_TAKEOVER_TEXT = 'design-g-taking-over';
//! export const KEPT_OLDER_SUFFIX = '.older-wfwc';
//! ```

/// What:
///     `INSTALL_LAYOUT_MARKER_FILE` names the file this build writes into its install folder.
///     Its sibling is the marker text,
///     which is the file's content rather than its name.
/// Why:
///     A folder with programs but no marker is another version's install and setup leaves it alone.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const INSTALL_LAYOUT_MARKER_FILE = 'wfwc.layout';
/// ```
pub const INSTALL_LAYOUT_MARKER_FILE: &str = "wfwc.layout";
/// What:
///     `INSTALL_LAYOUT_MARKER_TEXT` identifies this design G build's installed state.
/// Why:
///     Setup reads it back to know the folder belongs to this build after a take-over.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const INSTALL_LAYOUT_MARKER_TEXT = 'design-g';
/// ```
pub const INSTALL_LAYOUT_MARKER_TEXT: &str = "design-g";
/// What:
///     `INSTALL_LAYOUT_TAKEOVER_TEXT` marks a folder whose older version is being taken over.
/// Why:
///     Only this text makes a command look at the take-over plan again;
///     a healthy install never starts a second program for that look.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const INSTALL_LAYOUT_TAKEOVER_TEXT = 'design-g-taking-over';
/// ```
pub const INSTALL_LAYOUT_TAKEOVER_TEXT: &str = "design-g-taking-over";
/// What:
///     `KEPT_OLDER_SUFFIX` is appended to every older program,
///     rule or data file kept for going back.
/// Why:
///     Takeover renames old programs with it and the console reads it to know a rollback is incomplete.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const KEPT_OLDER_SUFFIX = '.older-wfwc';
/// ```
pub const KEPT_OLDER_SUFFIX: &str = ".older-wfwc";

/// What:
///     `InstallMarker` is what the install marker file says right now.
///     Its sibling is the raw text,
///     which would leave each caller to decide what a missing or unknown value means.
/// Why:
///     Setup must act differently for a finished install,
///     a take-over in progress,
///     no marker at all and an unexpected marker.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type InstallMarker = 'missing' | 'final' | 'taking_over' | 'other';
/// ```
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum InstallMarker {
    /// No marker file was present.
    Missing,
    /// The marker holds the finished install text.
    Final,
    /// The marker holds the text written while an older version is being taken over.
    TakingOver,
    /// The marker exists but holds another text.
    Other,
}

/// What:
///     `classify_install_marker` turns the marker file text into one plain state.
/// Why:
///     Only `TakingOver` may lead to reading the take-over plan again.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function classifyInstallMarker(text: string | undefined): InstallMarker {
///   if (text === undefined) return 'missing';
///   if (text === INSTALL_LAYOUT_MARKER_TEXT) return 'final';
///   if (text === INSTALL_LAYOUT_TAKEOVER_TEXT) return 'taking_over';
///   return 'other';
/// }
/// ```
pub fn classify_install_marker(text: Option<&str>) -> InstallMarker {
    // `Some(value)` compares the marker text with the two known texts.
    let Some(value) = text else {
        // `Missing` says there is no marker file at all.
        return InstallMarker::Missing;
    };
    if value == INSTALL_LAYOUT_MARKER_TEXT {
        // `Final` says the installation is complete.
        return InstallMarker::Final;
    }
    if value == INSTALL_LAYOUT_TAKEOVER_TEXT {
        // `TakingOver` says the older version's place is being taken.
        return InstallMarker::TakingOver;
    }
    // `Other` says a marker exists with a text this build does not know.
    return InstallMarker::Other;
}

/// What:
///     `install_marker_leads_to_plan` says whether this marker text makes a command read the plan again.
/// Why:
///     A healthy install marker must never start the service program for a closer look.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function installMarkerLeadsToPlan(marker: InstallMarker): boolean {
///   return marker === 'taking_over';
/// }
/// ```
pub fn install_marker_leads_to_plan(marker: InstallMarker) -> bool {
    return marker == InstallMarker::TakingOver;
}

/// What:
///     `mod tests` declares the sidecar marker classification controls.
/// Why:
///     The marker texts and classification are pure and tested on Linux.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // `install_layout_tests.rs` beside `install_layout.rs`.
/// ```
#[cfg(test)]
#[path = "install_layout_tests.rs"]
mod tests;
