//! What:
//!  The unit files the releases before this one left on a machine:
//!  the folder they wrote them in
//!  and the two names of the single service every worktree shared.
//! Why:
//!  A control that judges the retirement of an earlier release's files
//!  (`service_server_earlier_release_units.rs`)
//!  hands it the files an earlier release left,
//!  and the folder and the names of those files are that release's data,
//!  not this build's computation.
//!  A control that asked this build to spell them instead
//!  would change what "an earlier release left" means
//!  the day this build changed its own vocabulary,
//!  and this build writes no unit file at all.
//!  The retirement still stops the socket units those names belong to,
//!  so a control must spell them as that release spelled them.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const THE_FOLDER_AN_EARLIER_RELEASE_WROTE_IN = 'systemd/user';
//! const THE_SHARED_SOCKET_UNIT_NAME = 'cli-git.socket';
//! const THE_SHARED_SERVICE_UNIT_NAME = 'cli-git.service';
//! ```

/// What:
///     `THE_FOLDER_AN_EARLIER_RELEASE_WROTE_IN` is the folder below a runtime
///     directory where the earlier releases wrote their units, as one relative path.
///     Its siblings a reader might expect are an absolute path and a `PathBuf`;
///     this is a `&str` because a control joins it to a runtime directory that is its own.
/// Why:
///      a control that builds that folder must spell it as that release did,
///      whatever this build does,
///      and the folder is the earlier release's fact and not this build's.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const THE_FOLDER_AN_EARLIER_RELEASE_WROTE_IN: string = 'systemd/user';
/// ```
pub(crate) const THE_FOLDER_AN_EARLIER_RELEASE_WROTE_IN: &str = "systemd/user";

/// What:
///     `THE_SHARED_SOCKET_UNIT_NAME` is the socket unit's file name for the one
///     service every worktree shared until one service per worktree.
///     The sibling a reader might expect is `<instance>.socket`, the per-worktree
///     name this release uses; this one carries no instance at all.
/// Why:
///      the retirement is asked to stop this unit by its name,
///      and a name this build spells differently would stop nothing.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const THE_SHARED_SOCKET_UNIT_NAME: string = 'cli-git.socket';
/// ```
pub(crate) const THE_SHARED_SOCKET_UNIT_NAME: &str = "cli-git.socket";

/// What:
///     `THE_SHARED_SERVICE_UNIT_NAME` is that same shared service's unit file name,
///     the counterpart of `THE_SHARED_SOCKET_UNIT_NAME` for the program the unit starts.
/// Why:
///      the retirement removes the file and names the unit in one call,
///      so both spellings come from one place.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const THE_SHARED_SERVICE_UNIT_NAME: string = 'cli-git.service';
/// ```
pub(crate) const THE_SHARED_SERVICE_UNIT_NAME: &str = "cli-git.service";
