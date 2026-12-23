//! What:
//!     The install marker file and text and the suffix used for kept older program files.
//! Why:
//!     Setup,
//!     service takeover and the console's running-version lookup share these names instead of keeping copies.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! export const INSTALL_LAYOUT_MARKER_FILE = 'wfwc.layout';
//! export const INSTALL_LAYOUT_MARKER_TEXT = 'design-g';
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
///     `INSTALL_LAYOUT_MARKER_TEXT` identifies this design G build's install.
/// Why:
///     Setup reads it back to know the folder belongs to this build after a take-over.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const INSTALL_LAYOUT_MARKER_TEXT = 'design-g';
/// ```
pub const INSTALL_LAYOUT_MARKER_TEXT: &str = "design-g";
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
