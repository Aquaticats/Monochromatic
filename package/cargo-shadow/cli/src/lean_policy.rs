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

/// Seconds in a day.
pub const DAY_SECONDS: i64 = 86_400;

/// One gibibyte.
pub const GIB: u64 = 1 << 30;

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

/// The seconds the wall clock and this machine's own boot clock may move apart without the wall clock having been set.
/// A pass weighs ages against the wall clock less the step the two clocks show,
/// so this is the drift below which there is no step to subtract.
/// Measured on this machine on 2026-11-30 between 20:41:21-05:00 and 21:14:11-05:00,
/// seven readings twenty seconds apart,
/// `date +%s` beside the first field of `/proc/uptime`:
/// over the first 100 s the wall clock moved 100 s while the boot clock moved 100.02 s,
/// and over the whole 1570 s the wall clock moved 1570 s while the boot clock moved 1569.99 s,
/// so the two drift 0.01 s to 0.02 s per measurement here.
/// The tolerance is 60 s:
/// three thousand times that drift,
/// and 2880 times smaller than the two days the bar of the state it catches is written in.
pub const CLOCK_STEP_TOLERANCE_SECONDS: i64 = 60;

/// The grace period of units,
/// toolchains,
/// images and volumes:
/// seven days.
/// Measured 2026-11-07:
/// the 342 existing worktrees were idle (newest write among their top-level entries) a median of 5.4 days and 6.9 days at the
/// 75th percentile,
/// and dated nightlies were installed at most seven days apart,
/// so a worktree or a second toolchain left alone for a week is still kept.
pub const GRACE_SECONDS: i64 = 7 * DAY_SECONDS;

/// The time a mount point whose own folder is not there may go unseen,
/// with no pass having seen a file system mounted there,
/// before a pass drops its line of the mount record:
/// seven days,
/// the grace period above.
/// Why the grace period is the number:
/// the record keeps a tree from being removed while its workspace is on a file system that is away,
/// and a tree nothing read for seven days is removed at that same bar,
/// so a line older than the bar cannot be keeping a tree the age rule would keep.
/// What that costs:
/// a file system taken away for longer than a week,
/// whose mount point folder went with it,
/// loses its line,
/// and a path a ledger names below it then reads as gone;
/// a file system that is meant to come back is left with its mount point folder in place,
/// and a mount point folder that is there keeps its line however long it goes unmounted.
pub const MOUNT_RECORD_STALE_SECONDS: i64 = GRACE_SECONDS;

/// The age at which a pass writes down again that it saw a file system mounted at a mount point of its record:
/// one day.
/// Why a day and not every pass:
/// a pass that saw nothing new writes nothing,
/// so a person can tell a change of state from an ordinary pass by the file's time,
/// and one day is small beside the seven days a line may go unseen before it is dropped.
/// What that costs:
/// a line is dropped between seven and eight days after the last pass that saw it,
/// rather than exactly seven.
pub const MOUNT_RECORD_STAMP_REFRESH_SECONDS: i64 = DAY_SECONDS;

/// The idle period of a tree whose workspace is gone (or whose toolchain is retired):
/// seven days,
/// the same measurement as the grace period.
pub const TREE_IDLE_SECONDS: i64 = 7 * DAY_SECONDS;

/// The idle period of a tree nothing identifies:
/// twenty-one days.
/// Measured 2026-11-07:
/// worktree idleness was 20.3 days at the 90th percentile,
/// so a workspace dormant for three weeks is beyond nearly every worktree that is still being used.
pub const UNIDENTIFIED_TREE_IDLE_SECONDS: i64 = 21 * DAY_SECONDS;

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
/// the idle-trees pass judged 14,850 of 33,804 trees in 10,475 s,
/// 0.71 s per tree including the removal of 511.49 GiB,
/// so a pass over every tree costs about 6.6 h at today's size
/// (`journalctl --user --unit=cargo-shadow-lean.service`,
/// the run that ended 2026-11-10T07:37:24-05:00);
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
/// A whole pass over both lists is therefore about seventeen hours today,
/// which no single pass may take on a volume a person also commits to,
/// so the bound is set below it and the two passes record where they stopped
/// (`lean_progress.rs`):
/// a pass ends by its own bound,
/// the service kills one that outlasts the bound by more than thirty minutes,
/// and the next pass starts `PAUSE_BETWEEN_PASSES_SECONDS` after it,
/// so the trees pass at 6.6 h needs a second pass,
/// which leaves that second pass about 3.4 h for the units pass,
/// and so on while a pass over both lists costs more than the bound.
/// The run's own share of the disk is small beside that:
/// systemd recorded `2min 22s CPU time over 3h 30min wall clock` for the run that ended 2026-11-09T08:00:00-05:00,
/// and the unit holds `IOWeight=5` against the default 100 and `IOSchedulingClass=idle`.
pub const RUN_DEADLINE_SECONDS: u64 = 5 * 3_600;
