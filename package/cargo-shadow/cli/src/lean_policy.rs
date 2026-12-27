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
pub use monochromatic_old_leftover_removal::free_room::{
    FREE_SPACE_BOUND_BYTES,
    GIB,
    SMALL_DRIVE_BOUND_MULTIPLE,
};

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
pub const FOLDER_AGE_BAR_SECONDS: i64 = DAY_SECONDS;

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

/// The shortest pause between two passes of the systemd user service:
/// sixty seconds,
/// and the pause between two restarts when a pass found nothing.
/// Measured 2026-11-11 on this machine with the release binary,
/// best and median of five runs each:
/// a pass over a world with nothing at all to clean cost 0.052 s best and 0.054 s median,
/// and the same pass over 500 in-tree profile directories it kept cost 0.177 s,
/// 0.25 ms per profile directory.
/// Measured on the owner's computer on 2026-12-26 and 27
/// (journal of `cargo-shadow-lean.service`):
/// a pass took 10 to 44 minutes with the units pass reading 4,806 unchanged profile directories,
/// so a fixed minute between passes kept the service reading almost without a pause.
/// The service therefore waits `pause_after_pass_seconds` after each pass,
/// which is this minimum plus nine times the pass's own duration while room is ample,
/// and the README says how it is applied.
/// The owner,
/// 2026-11-11:
/// "Make the cleanups a systemd service that runs continuously",
/// and the volume had 6.5 MB free that day hours before the daily pass,
/// so the pause is a minute rather than the hours between the timer's passes it replaced.
pub const PAUSE_BETWEEN_PASSES_SECONDS: u64 = 60;

/// The longest pause between two passes while room is ample:
/// fifteen minutes.
/// A pass over unchanged profile directories took 21 s for its useful part on 2026-12-27,
/// so one pass each quarter of an hour costs under three percent,
/// and an ended build waits no longer than that before the whole-folder step sees it.
/// Without the bound a half-hour pass would leave the service blind to every build folder that ends in the next
/// four and a half hours,
/// which is slower than the cleanup this repository asks for.
pub const MAX_PAUSE_BETWEEN_PASSES_SECONDS: u64 = 15 * 60;

/// What:
/// `pub fn pause_after_pass_seconds(pass_seconds: u64, room_short: bool) -> u64` is the pause the service keeps after a pass.
/// Why:
/// While room is ample the cleanup works at most a tenth of the time,
/// bounded at `MAX_PAUSE_BETWEEN_PASSES_SECONDS` so an ended build waits at most a quarter of an hour;
/// when room is short a step is never put off and the pause stays the minimum.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export const pauseAfterPassSeconds = (passSeconds: number, roomShort: boolean): number => roomShort ? PAUSE_BETWEEN_PASSES_SECONDS : Math.min(MAX_PAUSE_BETWEEN_PASSES_SECONDS, Math.max(PAUSE_BETWEEN_PASSES_SECONDS, passSeconds * 9));
/// ```
pub fn pause_after_pass_seconds(
    pass_seconds: u64,
    room_short: bool,
) -> u64 {
    if room_short {
        return PAUSE_BETWEEN_PASSES_SECONDS;
    }
    return PAUSE_BETWEEN_PASSES_SECONDS
        .max(pass_seconds.saturating_mul(9))
        .min(MAX_PAUSE_BETWEEN_PASSES_SECONDS);
}

/// What:
/// `pub fn service_sleep_after_pass_seconds(pass_seconds: u64, room_short: bool) -> u64` is the sleep `lean run` adds after a service pass.
/// Why:
/// The unit's `RestartSec` already waits `PAUSE_BETWEEN_PASSES_SECONDS` before restarting,
/// so only the part of the pause above that minimum is slept here,
/// and a crash still keeps the unit's own minute before it is restarted.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export const serviceSleepAfterPassSeconds = (passSeconds: number, roomShort: boolean): number => pauseAfterPassSeconds(passSeconds, roomShort) - PAUSE_BETWEEN_PASSES_SECONDS;
/// ```
pub fn service_sleep_after_pass_seconds(
    pass_seconds: u64,
    room_short: bool,
) -> u64 {
    return pause_after_pass_seconds(pass_seconds, room_short)
        .saturating_sub(PAUSE_BETWEEN_PASSES_SECONDS);
}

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
