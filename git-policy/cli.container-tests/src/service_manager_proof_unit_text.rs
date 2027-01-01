//! What:
//!  The service unit text of an earlier release that the reload proof's fixture writes into its disposable machine,
//!  and the names beside it.
//! Why:
//!  A machine that installed `0.6.1-alpha.14` carries a text no release under test wrote;
//!  the proof writes this copy so its first steps meet that migration.
//!  The text is data,
//!  not logic.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! export const earlierServiceText = "...";
//! ```

/// What:
///  `EARLIER_RELEASE` is the earlier release whose unit text this module carries,
///  and `EARLIER_NOTES_FOLDER` and `EARLIER_RECORD_FILE` are the notes folder and record file it kept.
///  Their sibling typing the names here would drift from the fixture that writes and reads them.
/// Why:
///  the text below names that release and its notes folder,
///  so a reader sees which installed version it describes.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const earlierRelease = '0.6.1-alpha.14'; const earlierRecordFile = 'units-the-manager-was-told';
/// ```
use crate::service_manager_proof_constants::{
    EARLIER_NOTES_FOLDER,
    EARLIER_RECORD_FILE,
    EARLIER_RELEASE,
};

/// The release whose service unit text the fixture writes.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export const earlierRelease = '0.6.1-alpha.14';
/// ```
pub const EARLIER_RELEASE_NAME: &str = EARLIER_RELEASE;

/// The folder where the wrapper keeps its worktree notes.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export const notesFolder = 'monochromatic-git-policy-cli-worktree-notes';
/// ```
pub const EARLIER_NOTES_FOLDER_NAME: &str = EARLIER_NOTES_FOLDER;

/// The record file the earlier release kept in the notes folder.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export const earlierRecordFile = 'units-the-manager-was-told';
/// ```
pub const EARLIER_RECORD_FILE_NAME: &str = EARLIER_RECORD_FILE;

/// What:
///  `earlier_service_text` returns the earlier release's unit text byte for byte.
/// Why:
///  The fixture's own generated unit file and the proof's command script both carry this exact text.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// earlierServiceText;
/// ```
pub fn earlier_service_text() -> &'static str {
    return r#"# Written by the git wrapper for its commit service (monochromatic-git-policy-cli-unit); the wrapper rewrites this file when it changes.
# One instance per worktree: the instance name is a hash of the worktree's own Git directory (service_instance.rs).
[Unit]
Description=Commit service of one worktree for the git wrapper
Requires=monochromatic-git-policy-cli@%i.socket
After=monochromatic-git-policy-cli@%i.socket

[Service]
# The wrapper replaces the program and Git words below, each written between two at-signs, with absolute paths. The program
# is the wrapper's own executable, started in its service mode by the first three words after it (service_main.rs); the
# manager starts it, never the wrapper. The socket comes from the socket unit, so the service is started again by the first
# connection after an exit or a crash. The instance refuses every message about another worktree.
ExecStart=/run/user/0/systemd/user/monochromatic-git-policy-cli-worktree-notes/service-program monochromatic-git-policy-cli service run --journal %S/monochromatic-git-policy-cli/service/%i --git /usr/bin/git --instance %i
# The journal keeps the identifier it has always shown for this service, also for the lines the manager captures from
# standard error, which would otherwise carry the name of the executable.
SyslogIdentifier=monochromatic-git-policy-cli-service
StateDirectory=monochromatic-git-policy-cli/service/%i
Restart=on-failure
# A stop signals the service alone: the service ends the Git processes it waits on and lets a running branch write finish, up to its
# own stop bound (stop_of_the_service_noticed_by_its_children.rs), so the manager must not signal those Gits itself. The manager
# kills what is left of the unit when the service has exited or when the stop timeout below has passed. The timeout is written from
# the service's stop bounds (service_provision_host_and_manager.rs), above its last-resort alarm; the host's default stop timeout
# never applies, whatever a user's configuration sets it to.
KillMode=mixed
TimeoutStopSec=30
# No resource limits of the wrapper's own: the service and the Git processes it starts get systemd's defaults, the same
# resources plain Git gets. The memory, CPU, task and disk-weight limits this unit once set had no measurement behind
# them, and a memory cap is charged with the page cache those Git processes read the repository's packs and index
# through, so it made them read the same pages from disk again.
"#;
}
