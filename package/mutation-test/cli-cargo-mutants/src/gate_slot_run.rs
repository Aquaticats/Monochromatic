//! What:
//!  The gate loop:
//!  acquire a slot,
//!  wait only while every slot is held,
//!  notice the holders and give the slot back after the command.
//! Why:
//!  The command runs under the host-wide slot cap without a tight poll,
//!  and a failed release is reported without hiding the command's status.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // import { runInSlot, takeAnySlot, type SlotHolder } from './gate-slot-run.ts';
//! ```

/// Import the validated options type.
use crate::gate_slot_arguments::GateSlotOptions;
/// Import notice grace and slot holder types.
use crate::gate_slot_constants::NOTICE_GRACE_MS;
/// Import the directory watch trait and production watcher.
use crate::gate_slot_directory_watch::{
    DirectoryWatch,
    watch_directory_changes,
};
/// Import the typed failure.
use crate::gate_slot_errors::GateSlotError;
/// Import slot attempts and holders.
use crate::gate_slot_taking::{
    SlotAttempt,
    SlotHolder,
    SlotTaken,
    take_any_slot,
};
/// Import async closure support and future trait.
use std::future::Future;
/// Import monotonic wall-clock milliseconds.
use std::time::{
    SystemTime,
    UNIX_EPOCH,
};
/// Import milliseconds per second for notice text.
const MILLISECONDS_PER_SECOND: u64 = 1_000;

/// What:
///  Everything the wait loop needs besides the options.
///  Each field is a borrowed function object so tests can replace the watch,
///  notice sink and clock.
/// Why:
///  Tests observe notice text and waking without touching the real clock or filesystem watch.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type GateEnvironment = { watchDirectory?: Function; write?: Function; now?: Function };
/// ```
pub struct GateSlotEnvironment<'a> {
    /// Starts watching the slot directory.
    pub watch_directory: &'a dyn Fn(&str) -> Box<dyn DirectoryWatch>,
    /// Writes one waiting notice.
    pub write: &'a dyn Fn(&str),
    /// Reads the current time in milliseconds.
    pub now: &'a dyn Fn() -> u64,
}

/// What:
///  Where a wait stands:
///  its start,
///  next notice due time and whether a notice was written.
/// Why:
///  The notice interval is measured from the gate's start and from the last notice.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type WaitClock = { startedAt: number; nextNoticeAt: number; noticed: boolean };
/// ```
#[derive(Debug, Clone, Copy)]
struct WaitClock {
    /// Time the wait began in milliseconds.
    started_at: u64,
    /// Time the next notice is due in milliseconds.
    next_notice_at: u64,
    /// Whether a notice was already written.
    noticed: bool,
}

/// What:
///  Names one holder for a waiting notice.
/// Why:
///  A person can see which process or earlier-release gate blocks the slots.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// describeHolder(holder);
/// ```
fn describe_holder(entry: &SlotHolder) -> String {
    return match entry {
        SlotHolder::EarlierRelease {
            holder: earlier,
        } => format!(
            "slot {}: a gate of the earlier release, which holds the kernel lock on its slot file",
            earlier.slot
        ),
        SlotHolder::Process {
            holder: process,
        } => format!("slot {}: process {}", process.slot, process.pid),
    };
}

/// What:
///  Writes the notice of a gate that waits.
/// Why:
///  The first notice names the lock directory and every holder;
///  later notices add how long the wait lasted.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// noticeText({ options, holders, elapsedMs: 0, first: true });
/// ```
fn notice_text(
    options: &GateSlotOptions,
    holders: &[SlotHolder],
    elapsed_ms: u64,
    first: bool,
) -> String {
    // What: Join each holder description in slot order.
    // Why: A notice lists every slot that blocks this gate.
    let described: Vec<String> = holders
        .iter()
        .map(describe_holder)
        .collect();
    let held: String = described.join("; ");
    let seconds: u64 = elapsed_ms / MILLISECONDS_PER_SECOND;
    if first {
        return format!(
            "gate-slot: waiting for a free slot in {}: all {} slots are held ({held}); a slot frees when its holder ends.\n",
            options.lock_directory, options.slot_count
        );
    }
    return format!(
        "gate-slot: still waiting for a free slot in {} after {seconds} seconds ({held}).\n",
        options.lock_directory
    );
}

/// What:
///  Writes one notice to standard error.
/// Why:
///  Production notices never mix with the command's standard output.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// process.stderr.write(text);
/// ```
pub fn write_stderr(text: &str) {
    eprint!("{text}");
}

/// What:
///  Reads wall-clock milliseconds since the Unix epoch.
/// Why:
///  The default clock measures wait durations and notice intervals.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// Date.now();
/// ```
pub fn system_time_milliseconds() -> u64 {
    let now: Result<std::time::Duration, std::time::SystemTimeError> =
        SystemTime::now().duration_since(UNIX_EPOCH);
    return match now {
        Ok(duration) => u64::try_from(duration.as_millis()).unwrap_or(u64::MAX),
        Err(_) => 0,
    };
}

/// What:
///  Starts the production directory watcher.
/// Why:
///  The default run loop wakes on the first directory change.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// watchDirectoryChanges(directory);
/// ```
pub fn watch_changes(directory: &str) -> Box<dyn DirectoryWatch> {
    return watch_directory_changes(directory);
}

/// What:
///  Looks at the slots once and,
///  when all are held,
///  writes a due notice and waits for a change or the fallback interval.
/// Why:
///  The watch lives only inside one look so a long wait keeps at most one watch open.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// await lookOnce({ options, environment, clock });
/// ```
async fn look_once(
    options: &GateSlotOptions,
    environment: &GateSlotEnvironment<'_>,
    clock: WaitClock,
) -> Result<LookOutcome, GateSlotError> {
    // What: Start watching before looking at the slots.
    // Why: A release between the look and the wait is then an event rather than a lost wake.
    let mut watch: Box<dyn DirectoryWatch> =
        (environment.watch_directory)(options.lock_directory.as_str());
    let attempt = take_any_slot(options);
    let attempt_result: SlotAttempt = match attempt {
        Ok(found) => found,
        Err(error) => {
            watch.close();
            return Err(error);
        }
    };
    match attempt_result {
        SlotAttempt::Taken {
            taken,
        } => {
            watch.close();
            return Ok(LookOutcome::Taken {
                taken,
            });
        }
        SlotAttempt::Full {
            holders,
        } => {
            let current: u64 = (environment.now)();
            let due: bool = current >= clock.next_notice_at;
            if due {
                let text: String = notice_text(
                    options,
                    holders.as_slice(),
                    current.saturating_sub(clock.started_at),
                    !clock.noticed,
                );
                (environment.write)(text.as_str());
            }
            let next_notice_at: u64 = if due {
                current.saturating_add(options.notice_interval_ms)
            } else {
                clock.next_notice_at
            };
            let remaining: u64 = next_notice_at.saturating_sub(current).max(1);
            let timeout_ms: u64 = options.poll_interval_ms.min(remaining);
            // What: Race the first directory change against the bounded re-check.
            // Why: A release wakes at once while a dead holder still ends the wait at the poll interval.
            let changed = watch.changed();
            let pause = tokio::time::sleep(std::time::Duration::from_millis(timeout_ms));
            tokio::select! {
                _ = changed => {}
                _ = pause => {}
            }
            watch.close();
            return Ok(LookOutcome::Again {
                clock: WaitClock {
                    started_at: clock.started_at,
                    next_notice_at,
                    noticed: clock.noticed || due,
                },
            });
        }
    }
}

/// What:
///  What one look at the slots came to.
/// Why:
///  The wait loop either returns the taken slot or repeats with the updated clock.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type LookResult = { kind: 'taken'; taken: SlotTaken } | { kind: 'again'; clock: WaitClock };
/// ```
enum LookOutcome {
    /// One slot was taken.
    Taken {
        /// The taken slot.
        taken: SlotTaken,
    },
    /// Every slot was held and the wait continues.
    Again {
        /// Updated clock for the next look.
        clock: WaitClock,
    },
}

/// What:
///  Looks at the slots until one is taken.
/// Why:
///  A long wait iterates rather than recursing so each look keeps one stack frame.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// await acquireSlot({ options, environment, clock });
/// ```
async fn acquire_slot(
    options: &GateSlotOptions,
    environment: &GateSlotEnvironment<'_>,
    starting_clock: WaitClock,
) -> Result<SlotTaken, GateSlotError> {
    let mut clock: WaitClock = starting_clock;
    loop {
        let outcome: LookOutcome = look_once(options, environment, clock).await?;
        match outcome {
            LookOutcome::Taken {
                taken,
            } => return Ok(taken),
            LookOutcome::Again {
                clock: next,
            } => {
                clock = next;
            }
        }
    }
}

/// What:
///  Holds the taken slot and gives it back once,
///  even when the command fails or unwinds.
/// Why:
///  The kernel lock goes first and the claim after it,
///  and a failed release is reported without hiding the command status.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// await using held = { async [Symbol.asyncDispose]() { await legacyLock.dispose(); await claim.release(); } };
/// ```
struct HeldSlot {
    /// The taken slot while held.
    taken: SlotTaken,
    /// Whether the release already ran.
    finished: bool,
}

/// What:
///  Releases the legacy lock first and then the claim.
/// Why:
///  A gate that sees the claim given back also finds the kernel lock free.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// await taken.legacyLock[Symbol.asyncDispose]();
/// await taken.claim.release();
/// ```
impl HeldSlot {
    /// Releases the lock and claim once.
    fn finish(&mut self) {
        if self.finished {
            return;
        }
        self.finished = true;
        self.taken.legacy_lock.release();
        let released: Result<(), GateSlotError> = self.taken.claim.release();
        if let Err(error) = released {
            tracing::error!(
                tag = "gateSlotRun",
                message = format!(
                    "The claim {} could not be released: {error}",
                    self.taken.claim.path
                )
                .as_str(),
            );
        }
    }

    /// Returns the taken slot's number.
    fn slot(&self) -> u64 {
        return self.taken.slot;
    }
}

/// What:
///  Releases a held slot when the guard drops during unwinding.
/// Why:
///  A command that throws must not leave its claim held.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// [Symbol.asyncDispose]() { ... }
/// ```
impl Drop for HeldSlot {
    /// Runs the one-time release.
    fn drop(&mut self) {
        self.finish();
    }
}

/// What:
///  Waits for a free slot,
///  runs the command in it and gives the slot back.
/// Why:
///  The command's status becomes the gate's result while the slot is held for its whole run.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const status = await runInSlot({ options, runCommand, watchDirectory, write, now });
/// ```
pub async fn run_in_slot<F, Fut>(
    options: &GateSlotOptions,
    environment: &GateSlotEnvironment<'_>,
    run_command: F,
) -> Result<i32, GateSlotError>
where
    F: FnOnce(u64, &[String]) -> Fut,
    Fut: Future<Output = Result<i32, GateSlotError>>,
{
    // What: Read the clock once when the wait begins.
    // Why: The first notice grace is measured from this moment.
    let started_at: u64 = (environment.now)();
    let clock: WaitClock = WaitClock {
        started_at,
        next_notice_at: started_at
            .saturating_add(NOTICE_GRACE_MS.min(options.notice_interval_ms)),
        noticed: false,
    };
    let taken: SlotTaken = acquire_slot(options, environment, clock).await?;
    let mut held: HeldSlot = HeldSlot {
        taken,
        finished: false,
    };
    // What: Run the command while the slot's claim is held.
    // Why: The claim names this gate for exactly as long as the command runs.
    let result: Result<i32, GateSlotError> =
        run_command(held.slot(), options.command.as_slice()).await;
    held.finish();
    return result;
}

/// What:
///  Runs a command inside a slot with the production watch,
///  stderr notice sink and clock.
/// Why:
///  The CLI entry point needs no test overrides.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// runInSlot({ options, runCommand });
/// ```
pub async fn run_in_slot_production<F, Fut>(
    options: &GateSlotOptions,
    run_command: F,
) -> Result<i32, GateSlotError>
where
    F: FnOnce(u64, &[String]) -> Fut,
    Fut: Future<Output = Result<i32, GateSlotError>>,
{
    let environment: GateSlotEnvironment<'_> = GateSlotEnvironment {
        watch_directory: &watch_changes,
        write: &write_stderr,
        now: &system_time_milliseconds,
    };
    return run_in_slot(options, &environment, run_command).await;
}
