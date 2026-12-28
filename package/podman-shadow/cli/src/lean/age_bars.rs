//! The ages a leftover has to reach before it is removed,
//! as the owner decided them
//! (`doc/decision/owner-answers-of-2026-12-24-on-the-file-index-containers-test-builds-and-the-report-to-git.md`).

/// Seconds in a day.
pub const DAY_SECONDS: i64 = 86_400;

/// The age at which an image with no name and the working container of an ended build go:
/// one day.
pub const BUILD_LEFTOVER_AGE_SECONDS: i64 = DAY_SECONDS;

/// The age at which images with a name,
/// volumes and stopped containers (counted from their end) go:
/// seven days.
pub const GRACE_SECONDS: i64 = 7 * DAY_SECONDS;

/// The youngest a Podman pause process may be ended at:
/// one hour,
/// counted from its start and not from its last use.
/// A program between two Podman commands has a pause process that nothing stands beside,
/// and age is the sign left for
/// that moment.
/// What an early end would cost is a new pause process and a new namespace at that next command
/// (`doc/troubleshooting/rootless-podman-leaves-a-pause-process-for-each-runtime-folder.md`,
/// "What goes wrong when a live one is ended").
pub const PAUSE_PROCESS_MINIMUM_AGE_SECONDS: u64 = 3_600;

/// The default bound of one pass:
/// five hours,
/// as `cargo-shadow lean run` has it.
pub const PASS_DEADLINE_SECONDS: u64 = 5 * 3_600;

/// The interval between two passes of the automatic service:
/// one hour,
/// as the old installed timer ran.
pub const PASS_INTERVAL_SECONDS: i64 = 3_600;

/// How long after the last call of podman the automatic service ends:
/// three hours.
/// The owner chose this with "ends when podman was not used for three hours".
pub const IDLE_END_SECONDS: u64 = 3 * 3_600;
