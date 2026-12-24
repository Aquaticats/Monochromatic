//! What:
//! The numbers of the lean-folder tools:
//! grace periods,
//! idle periods,
//! retention and size caps,
//! each with the measurement or decision it rests on.
//! Why:
//! The owner decided on 2026-11-07 that these are measured and recorded as coordinator picks with the owner's veto open
//! (`doc/planning/lean-build-dirs.md`,
//! "Owner decision and what was built");
//! a shipped limit cites its measurement beside the value.
//! The measurements and their dates are in `doc/planning/lean-build-dirs.md`,
//! section "Measured picks,
//! 2026-11-07".
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! export const GRACE_SECONDS = 7 * 86_400;
//! ```

/// What:
/// `pub use monochromatic_old_leftover_removal::clock::CLOCK_STEP_TOLERANCE_SECONDS;` names the move the two clocks may differ by without a step,
/// which lives with the clock rule.
/// Why:
/// The controls of the rule read it from the policy,
/// as before.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export { CLOCK_STEP_TOLERANCE_SECONDS } from 'old-leftover-removal';
/// ```
pub use monochromatic_old_leftover_removal::clock::CLOCK_STEP_TOLERANCE_SECONDS;

/// What:
/// `pub use monochromatic_old_leftover_removal::free_room::{FREE_SPACE_BOUND_BYTES, GIB, SMALL_DRIVE_BOUND_MULTIPLE};` names the free-room bound and its unit,
/// which live beside the accounting that weighs them.
/// Why:
/// The build-folder step and its sentences read them from the policy,
/// as before.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export { FREE_SPACE_BOUND_BYTES, GIB, SMALL_DRIVE_BOUND_MULTIPLE } from 'old-leftover-removal';
/// ```
pub use monochromatic_old_leftover_removal::free_room::{FREE_SPACE_BOUND_BYTES, GIB, SMALL_DRIVE_BOUND_MULTIPLE};

/// Seconds in a day.
pub const DAY_SECONDS: i64 = 86_400;

/// The window in which the file system may hide a read of a file:
/// one day,
/// which is what `relatime` may leave unrecorded.
/// The installed manual's own words (`man zfsprops`,
/// the entry `relatime`):
/// "Access time is only updated if the previous access time was earlier than the current modify or change time or if the
/// existing access time hasn't been updated within the past 24 hours."
/// So a read is recorded at most once a day,
/// and an access time less than that window inside the bar proves nothing about the last day.
pub const RELATIME_WINDOW_SECONDS: i64 = DAY_SECONDS;

/// The bar of removal by age:
/// two days,
/// the day the owner named plus the window in which `relatime` may hide a read
/// (`doc/decision/owner-answers-of-2026-11-28-guests-swap-drives-removal-and-releases.md`,
/// "Suspend,
/// propose it in lean (Recommended)":
/// "once it was not built for a day";
/// and `doc/decision/owner-answers-of-2026-11-29-the-zram-rule-mvm-backends-the-old-nvme-and-memory-tests.md`,
/// "Whether a copied tree's units count as fresh",
/// where the session took "an access time more than two days old" as the bar,
/// open to the owner's veto).
/// A unit whose access and status-change times are both older than this never counts as used within the day the owner named.
pub const UNIT_AGE_BAR_SECONDS: i64 = DAY_SECONDS + RELATIME_WINDOW_SECONDS;

/// The grace period of units,
/// toolchains,
/// named images,
/// volumes and stopped containers (counted from their end):
/// seven days.
/// Measured 2026-11-07:
/// the 342 existing worktrees were idle (newest write among their top-level entries) a median of 5.4 days and 6.9 days at the
/// 75th percentile,
/// and dated nightlies were installed at most seven days apart,
/// so a worktree or a second toolchain left alone for a week is still kept.
pub const GRACE_SECONDS: i64 = 7 * DAY_SECONDS;

/// The age after which a whole host build folder goes,
/// whatever is known about its workspace:
/// one day.
/// The owner's words of 2026-11-28 were "once it was not built for a day",
/// repeated in the owner's answers of 2026-12-23
/// (`doc/decision/owner-answers-of-2026-12-23-on-the-full-home-drive.md`,
/// "The cleanup of build folders has to be stronger").
/// A container image with no name and a Buildah working container go after the same bar
/// (`lean_podman_cleanup`),
/// so a change of it moves both.
pub const FOLDER_AGE_BAR_SECONDS: i64 = DAY_SECONDS;

/// The youngest a Podman pause process may be ended at:
/// one hour.
/// A program between two Podman commands has a pause process that nothing stands beside,
/// and where its `pause.pid` lies in a folder no running process refers to,
/// nothing shows that the next command will come.
/// Age is the sign left for that moment.
/// It counts from the start of the process and not from its last use,
/// so it covers that moment only in the first hour,
/// which is far above the gap between two commands of one task.
/// What an early end would cost is a new pause process and a new namespace at that next command
/// (`doc/troubleshooting/rootless-podman-leaves-a-pause-process-for-each-runtime-folder.md`,
/// "What goes wrong when a live one is ended").
pub const PAUSE_PROCESS_MINIMUM_AGE_SECONDS: u64 = 3_600;

/// The retention age of verification run records:
/// fourteen days,
/// the age of the accepted logger decision (`doc/decision/module-logger-log-accumulation.md`).
/// Measured 2026-11-07:
/// 372 records in six packages,
/// the newest 6.9 days old and the oldest 34.5 days.
pub const RECORD_RETENTION_SECONDS: i64 = 14 * DAY_SECONDS;

/// The size cap of the run records of one verification directory:
/// two gibibytes.
/// Measured 2026-11-07:
/// the fuzz campaign records average about 95 MiB (2.46 GiB in 26),
/// so the cap holds about twenty of the largest kind.
pub const RECORD_CAP_BYTES: u64 = 2 * GIB;

/// The protection window of a run record:
/// one day,
/// so a run in progress is never removed even over the cap.
pub const RECORD_PROTECT_SECONDS: i64 = DAY_SECONDS;

/// The size cap of one profile directory of an in-tree build (a container build in the checkout's `target/`):
/// twelve gibibytes,
/// one and a half times the largest newest-compiler group measured.
/// Measured 2026-11-07 (units of the newest compiler plus the incremental state written since it first ran):
/// `package/nested-wayland-session/cli/target/debug` 7.35 GiB,
/// `package/ide/app/target/debug` 4.23 GiB,
/// `package/ide/app/target/release` 3.98 GiB;
/// 1.5 times 7.35 GiB is 11.0 GiB,
/// rounded up.
pub const IN_TREE_PROFILE_CAP_BYTES: u64 = 12 * GIB;

/// The size cap of one profile directory of a host build tree:
/// twenty-four gibibytes,
/// one and a half times the largest newest-compiler group measured.
/// Measured 2026-11-07:
/// `0b/ab24900891e355/debug` 15.83 GiB (13.17 GiB of units and 2.66 GiB of incremental state),
/// `75/3315c269a08379/debug` 8.44 GiB,
/// `74/8a90f0615defdd/debug` 4.82 GiB;
/// 1.5 times 15.83 GiB is 23.7 GiB,
/// rounded up.
pub const HOST_PROFILE_CAP_BYTES: u64 = 24 * GIB;

/// The pause between two passes of the systemd user service:
/// sixty seconds.
/// Measured 2026-11-11 on this machine with the release binary,
/// best and median of five runs each:
/// a pass over a world with nothing at all to clean cost 0.052 s best and 0.054 s median,
/// and the same pass over 500 in-tree profile directories it kept cost 0.177 s,
/// 0.25 ms per profile directory,
/// so a minute keeps that loop at work under a thousandth of the time,
/// where systemd's default restart delay of 100 ms would put it at work about a third of the time
/// (`0.054 / (0.054 + 0.1)`).
/// On this machine a pass that finds nothing is not short:
/// it pays the machine-wide listings the README records,
/// 398 s for the run records (2026-11-08),
/// 334 s for Podman and 880 s to list 68,755 profile directories (2026-11-10),
/// so an idle pass costs at least 27 minutes here and the pause is a twenty-seventh of the shortest one.
/// The owner,
/// 2026-11-11:
/// "Make the cleanups a systemd service that runs continuously",
/// and the volume had 6.5 MB free that day hours before the daily pass,
/// so the pause is a minute rather than the hours between the timer's passes it replaced.
pub const PAUSE_BETWEEN_PASSES_SECONDS: u64 = 60;

/// The longest a whole `cargo-shadow lean run` may take:
/// five hours.
/// Measured 2026-11-10:
/// the units pass judged 1,782 of 68,755 profile directories in the 921 s a planning pass had left after listing them,
/// 0.52 s each,
/// so a pass over every profile directory costs about 9.9 h
/// (`lean run --dry-run --only units --deadline-minutes 30`,
/// same day);
/// and run records,
/// toolchains and Podman took 24 s,
/// under a second and 334 s in that journaled run,
/// 193 s,
/// 6 s and 1,944 s in the one before it.
/// A pass over every profile directory costs about 9.9 h today,
/// which no single pass may take on a volume a person also commits to,
/// so the bound is set below it and the units pass records where it stopped
/// (`lean_progress.rs`):
/// a pass ends by its own bound,
/// the service kills one that outlasts the bound by more than thirty minutes,
/// and the next pass starts `PAUSE_BETWEEN_PASSES_SECONDS` after it,
/// continuing where the last left off while a whole pass costs more than the bound.
/// The run's own share of the disk is small beside that:
/// systemd recorded `2min 22s CPU time over 3h 30min wall clock` for the run that ended 2026-11-09T08:00:00-05:00,
/// and the unit holds `IOWeight=5` against the default 100 and `IOSchedulingClass=idle`.
pub const RUN_DEADLINE_SECONDS: u64 = 5 * 3_600;
