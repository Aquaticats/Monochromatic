//! What:
//! Watches a started program and every process it started and says when they have shown no sign of work for a quiet window.
//! Why:
//! A working Git call on a loaded host is slower than any wall clock sized on a fine host can cover (issue 6555),
//! so a call is ended by its quiet window only after its bytes moved,
//! its processor time and its tasks able to run or waiting for the disk have all stood still for that window.
//! The signs are the ones the repository's program-watching library reads from `/proc`
//! (`package/starting-and-watching-programs/core-rust/src/watching_a_started_program_until_it_stops_making_progress/measuring_progress_of_a_program_and_what_it_started.rs`),
//! and this file keeps the smaller part of them the local Git calls need,
//! without a socket or a connection to a remote.
//! Where `/proc/<pid>/io` cannot be read nothing is measured,
//! and the ceiling is the whole bound as before.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // bounded-run-progress.ts: a watcher whose sample sums bytes moved and processor ticks over a process tree
//! // and calls a task in state R or D work.
//! ```

/// What:
/// `use std::collections::{HashMap, HashSet};` imports the two maps the watcher keeps:
/// `HashMap` remembers each process's last counters by its number and start time,
/// and `HashSet` lists the processes alive in the latest sample.
/// Why:
/// A process number can be reused,
/// so the start time is part of the key,
/// and a process that ended is dropped from the set of the living without losing the bytes it moved.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const seen = new Map<string, [number, number]>();
/// const present = new Set<string>();
/// ```
use std::collections::{
    HashMap,
    HashSet,
};
/// What:
/// `use std::time::{Duration, Instant};` imports a span of time and a reading of the monotonic clock (sibling:
/// `SystemTime`,
/// the wall clock,
/// which can jump).
/// Why:
/// The quiet window and the ceiling are spans,
/// and the watcher compares them against one monotonic clock.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Date.now() gives one number in milliseconds
/// ```
use std::time::{
    Duration,
    Instant,
};

/// What:
/// `use crate::bounded_run::run_bounded;` imports the one run of a command under its containment.
/// Why:
/// The two ways a Git call is bounded by a quiet window are thin entries to that run.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { runBounded } from './bounded-run.ts';
/// ```
use crate::bounded_run::{
    Bound,
    RunError,
    run_bounded,
};
/// What:
/// `use std::process::{Command, Output};` imports the program recipe and what a finished program wrote.
/// Why:
/// The two entries take a command and answer its output.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { spawnSync } from 'node:child_process';
/// ```
use std::process::{
    Command,
    Output,
};

/// What:
/// `pub(crate) const SAMPLE_INTERVAL: Duration` is how often the counters of the process tree are read,
/// 500 milliseconds,
/// the same interval the repository's program-watching meter uses.
/// Why:
/// Reading `/proc` on every round of the wait loop would cost far more than the calls it watches,
/// and 500 ms is short beside the quiet window it measures.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const SAMPLE_INTERVAL_MS = 500;
/// ```
pub(crate) const SAMPLE_INTERVAL: Duration = Duration::from_millis(500);

/// What:
/// `pub(crate) struct ProgressWait` is the watcher of one started program:
/// the root process number,
/// the quiet window it is judged by,
/// the last counters of each process of its tree,
/// and when the next sample is due.
/// Why:
/// The caller's wait loop asks it when to wake next,
/// whether a quiet window has passed,
/// and for the sentence a stop prints.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class ProgressWait {
///   constructor(rootPid: number, quietMs: number)
///   nextWake(ceiling: number): number
///   quietStop(now: number): string | undefined
///   ceilingDetail(now: number, ceilingMs: number): string
/// }
/// ```
pub(crate) struct ProgressWait {
    /// The process the run started,
    /// by number.
    root: i32,
    /// How long the tree may show no sign of work before the call is stopped.
    quiet: Duration,
    /// How often a sample is taken,
    /// never more than half the quiet window and never less than 10 ms.
    sample_every: Duration,
    /// When the watched call started.
    started: Instant,
    /// When the tree last showed work,
    /// which is where the quiet window runs from.
    last_work: Instant,
    /// When the next sample is due.
    next_sample: Instant,
    /// Every process of the tree last seen,
    /// by its number and start time,
    /// with the bytes it moved and its processor ticks.
    seen: HashMap<(i32, u64), (u64, u64)>,
    /// Every byte the tree has moved since the first sample.
    moved: u64,
    /// Every processor tick the tree has used since the first sample.
    cpu_ticks: u64,
    /// The state letter of the root (or of the first process seen) in the latest sample.
    last_state: char,
    /// Whether `/proc/<pid>/io` and `/proc/<pid>/stat` can be read on this host at all.
    measured: bool,
}

/// What the state a process is in when its counters do not move and it is the work of the call:
/// `R` is able to run and `D` is waiting for the disk,
/// the two signs the repository's program-watching meter calls work.
/// Why:
/// A call held in a disk stall shows no bytes and no processor time but its task is in `D`,
/// and a call starved of a processor is in `R`.
fn is_at_work(state: char) -> bool {
    // What: `state == 'R' || state == 'D'` is a plain boolean test of the two letters.
    // Why: the other states (`S`, `T`, `Z`, `I`) are sleep, stop, zombie and idle, none of them work.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return state === 'R' || state === 'D';
    // ```
    return state == 'R' || state == 'D';
}

/// What:
/// `fn ticks_per_second() -> u64` is the number of processor clock ticks the kernel counts in one second.
/// Why:
/// `/proc/<pid>/stat` counts processor time in those ticks,
/// and the sentence a stop prints speaks milliseconds.
fn ticks_per_second() -> u64 {
    // What: `libc::sysconf(libc::_SC_CLK_TCK)` asks the C library for the constant; the call is `unsafe` because
    // the Rust compiler cannot see that it takes no pointers and writes no memory.
    // Why: it answers on every Unix the kernel's own tick rate rather than a guessed 100.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // // no equivalent: Node exposes no clock-tick rate
    // ```
    // SAFETY: `sysconf` reads a system constant, takes no pointers and writes nothing.
    let ticks: i64 = unsafe { libc::sysconf(libc::_SC_CLK_TCK) };
    // What: `u64::try_from(ticks).unwrap_or(100)` converts the answer to an unsigned count and falls back to 100 if it is negative.
    // Why: the divisions below need a nonzero positive count.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const rate = ticks > 0 ? ticks : 100;
    // ```
    return u64::try_from(ticks).unwrap_or(100);
}

/// What:
/// `fn parse_activity(stat: &str) -> Option<(char, u64, u64)>` reads one `/proc/<pid>/stat` line and answers
/// its state letter,
/// its processor ticks (`utime` plus `stime`) and its start time in ticks since boot.
/// Why:
/// The command name sits in parentheses and may hold spaces and parentheses,
/// so the fields after the last `)` are the only ones that can be split safely.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const fields = stat.slice(stat.lastIndexOf(')') + 2).split(' ');
/// return [fields[0][0], Number(fields[11]) + Number(fields[12]), Number(fields[19])];
/// ```
fn parse_activity(stat: &str) -> Option<(char, u64, u64)> {
    // What: `stat.rfind(')')? + 2` finds the last closing parenthesis and skips the space after it;
    // the `?` returns `None` when there is none.
    // Why: every field after the command name starts there.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const after = stat.slice(stat.lastIndexOf(')') + 2);
    // if (!after) return undefined;
    // ```
    let after_name: &str = stat.get(stat.rfind(')')? + 2..)?;
    // What: `after_name.split(' ').collect::<Vec<&str>>()` turns the fields into a list by spaces.
    // Why: the state, the two times and the start time are at fixed positions in that list.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const fields = after.split(' ');
    // ```
    let fields: Vec<&str> = after_name.split(' ').collect();
    // What: `fields.first()?.chars().next()?` takes the first character of the first field, the state letter.
    // Why: a missing state means the line is not a stat line.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const state = fields[0]?.[0];
    // if (!state) return undefined;
    // ```
    let state: char = fields.first()?.chars().next()?;
    // What: `fields.get(11)?.parse().ok()?` reads `utime`; the `?` returns `None` on a missing or malformed field.
    // Why: utime is the eleventh field after the state (index 11), as `proc_pid_stat(5)` lays it out.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const user = Number(fields[11]);
    // ```
    let user: u64 = fields.get(11)?.parse().ok()?;
    // What: `fields.get(12)?.parse().ok()?` reads `stime`, the next field.
    // Why: processor time is the sum of user and system time.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const system = Number(fields[12]);
    // ```
    let system: u64 = fields.get(12)?.parse().ok()?;
    // What: `fields.get(19)?.parse().ok()?` reads the start time in clock ticks since boot.
    // Why: it proves the number still names the same process in the next sample.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const started = Number(fields[19]);
    // ```
    let started: u64 = fields.get(19)?.parse().ok()?;
    // What: `Some((state, user + system, started))` wraps the three readings in the present variant of `Option`.
    // Why: the caller gets a value or nothing, never a partial reading.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return [state, user + system, started];
    // ```
    return Some((state, user.saturating_add(system), started));
}

/// What:
/// `fn bytes_moved_by(pid: i32) -> Option<u64>` reads `/proc/<pid>/io` and answers `rchar` plus `wchar`,
/// or `None` when the file cannot be read or lacks either counter.
/// Why:
/// `rchar` and `wchar` count every `read` and `write` the process made,
/// including pipes and sockets,
/// which `read_bytes` and `write_bytes` do not see.
fn bytes_moved_by(pid: i32) -> Option<u64> {
    // What: `std::fs::read_to_string(format!("/proc/{pid}/io"))` reads the whole file's text; `.ok()?` turns a
    // permission or disappearance failure into `None`.
    // Why: a process that ends between the tree listing and this read proves nothing about work.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const text = fs.existsSync(`/proc/${pid}/io`) ? fs.readFileSync(`/proc/${pid}/io`, 'utf8') : undefined;
    // if (text === undefined) return undefined;
    // ```
    let text: String = std::fs::read_to_string(format!("/proc/{pid}/io")).ok()?;
    // What: `let mut read: Option<u64> = None` and `written` hold the two counters until both are seen.
    // Why: a partial `io` file must not be read as zero bytes moved.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // let read: number | undefined;
    // let written: number | undefined;
    // ```
    let mut read: Option<u64> = None;
    let mut written: Option<u64> = None;
    for line in text.lines() {
        if let Some(value) = line.strip_prefix("rchar: ") {
            // What: `.trim().parse::<u64>().ok()` reads the number after the label.
            // Why: one malformed line leaves that counter absent.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // read = Number(value.trim());
            // ```
            read = value.trim().parse::<u64>().ok();
        } else if let Some(value) = line.strip_prefix("wchar: ") {
            // What: the same conversion for the written counter.
            // Why: both must be present for a total.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // written = Number(value.trim());
            // ```
            written = value.trim().parse::<u64>().ok();
        }
    }
    // What: `Some(read?.saturating_add(written?))` answers the sum when both are present and `None` otherwise.
    // Why: the meter needs one number a sample can compare with the last.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (read === undefined || written === undefined) return undefined;
    // return read + written;
    // ```
    return Some(read?.saturating_add(written?));
}

/// What:
/// `impl ProgressWait` holds the methods of the progress watcher:
/// starting it,
/// waking its caller,
/// judging the quiet window and the ceiling,
/// and reading one sample.
/// Why:
/// The methods share one record of the last counters and one quiet window,
/// so they live beside that record.
impl ProgressWait {
    /// What:
    /// `pub(crate) fn optional(root: u32, quiet: Option<Duration>) -> Option<ProgressWait>` makes a watcher only when a quiet window was asked for.
    /// Why:
    /// A fixed wall-clock call passes no quiet window,
    /// and this constructor keeps that choice out of every caller's closure.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// const wait = quietMs === undefined ? undefined : ProgressWait.start(rootPid, quietMs);
    /// ```
    pub(crate) fn optional(
        root: u32,
        quiet: Option<Duration>,
    ) -> Option<ProgressWait> {
        // What: `?` returns `None` from this function when the option is absent, otherwise unwraps the window.
        // Why: only a call with a quiet window gets a watcher.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (quietMs === undefined) return undefined;
        // ```
        let window: Duration = quiet?;
        return Some(ProgressWait::start(root, window));
    }

    /// What:
    /// `pub(crate) fn start(root: u32, quiet: Duration) -> ProgressWait` makes a watcher for a process that has just started,
    /// takes its first sample as the baseline and sets when the next one is due.
    /// Why:
    /// The first sample records the counters the process already has,
    /// so the next sample measures work done during the wait and not the program's own startup.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// const wait = new ProgressWait(rootPid, quietMs);
    /// wait.sample();
    /// return wait;
    /// ```
    pub(crate) fn start(
        root: u32,
        quiet: Duration,
    ) -> ProgressWait {
        let now: Instant = Instant::now();
        // What: `Duration::min` picks the shorter of two spans, and `Duration::max` the longer.
        // Why: the sample interval follows the quiet window so a short window in a control still gets a sample before it expires.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const every = Math.max(10, Math.min(500, quietMs / 2));
        // ```
        let half_quiet: Duration = quiet / 2;
        let chosen: Duration = SAMPLE_INTERVAL.min(half_quiet);
        let sample_every: Duration = chosen.max(Duration::from_millis(10));
        // What: `std::fs::read_to_string` can open both files on this host, which says the counters are measurable.
        // Why: where they cannot be read the quiet window cannot be judged and only the ceiling ends the call.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const measured = fs.existsSync('/proc/self/io') && fs.existsSync('/proc/self/stat');
        // ```
        let measured: bool = std::fs::read_to_string("/proc/self/io").is_ok()
            && std::fs::read_to_string("/proc/self/stat").is_ok();
        // What: `ProgressWait { ... }` builds the watcher with an empty map of seen processes and no work yet.
        // Why: `HashMap::new()` is the empty map sibling of `BTreeMap::new()`, cheaper here because order is never read.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // let wait = new ProgressWait();
        // ```
        let mut wait: ProgressWait = ProgressWait {
            root: i32::try_from(root).unwrap_or(i32::MAX),
            quiet,
            sample_every,
            started: now,
            last_work: now,
            next_sample: now + sample_every,
            seen: HashMap::new(),
            moved: 0,
            cpu_ticks: 0,
            last_state: '?',
            measured,
        };
        if measured {
            let _ = wait.sample();
        }
        return wait;
    }

    /// What:
    /// `pub(crate) fn next_wake(&self, ceiling: Instant) -> Instant` answers when the wait loop must look again:
    /// at the next sample or at the ceiling,
    /// whichever is first.
    /// Why:
    /// The wait loop sleeps on the child's exit descriptor until then,
    /// so it wakes for a sample without polling every few milliseconds.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// return this.measured ? Math.min(this.nextSample, ceiling) : ceiling;
    /// ```
    pub(crate) fn next_wake(
        &self,
        ceiling: Instant,
    ) -> Instant {
        if !self.measured {
            return ceiling;
        }
        return self
            .next_sample
            .min(self.last_work + self.quiet)
            .min(ceiling);
    }

    /// What:
    /// `pub(crate) fn stop_error(&mut self, now: Instant, ceiling_deadline: Instant, bound: &Bound) -> Option<RunError>`
    /// takes a sample when one is due and answers the stop error once the quiet window or the ceiling has ended the call.
    /// Why:
    /// The wait loop asks one question each turn,
    /// and the error names what the call waited for and for how long.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// const detail = this.quietStop(now);
    /// if (detail) return { what: bound.what, limit: this.quietMs, detail };
    /// if (now >= ceilingDeadline) return this.measured ? ceilingError : undefined;
    /// return undefined;
    /// ```
    pub(crate) fn stop_error(
        &mut self,
        now: Instant,
        ceiling_deadline: Instant,
        bound: &Bound,
    ) -> Option<RunError> {
        if !self.measured {
            if now >= self.last_work + self.quiet {
                return Some(RunError::TimedOut {
                    what: bound.what.clone(),
                    limit: self.quiet,
                    rerun: bound.rerun.clone(),
                    waited_for: None,
                });
            }
            return None;
        }
        if let Some(detail) = self.quiet_stop(now) {
            return Some(RunError::TimedOut {
                what: bound.what.clone(),
                limit: self.quiet,
                rerun: bound.rerun.clone(),
                waited_for: Some(detail),
            });
        }
        if now >= ceiling_deadline {
            let detail: String = self.ceiling_detail(now, bound.limit);
            return Some(RunError::TimedOut {
                what: bound.what.clone(),
                limit: bound.limit,
                rerun: bound.rerun.clone(),
                waited_for: Some(detail),
            });
        }
        return None;
    }

    /// What:
    /// `pub(crate) fn quiet_stop(&mut self, now: Instant) -> Option<String>` takes a sample when one is due
    /// and answers the sentence of a stop once the tree has shown no sign of work for the quiet window.
    /// Why:
    /// A call that keeps moving bytes or using processor time or holding a task in `R` or `D` resets the window,
    /// so it is never stopped for taking long.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// if (now >= this.nextSample) { if (this.sample()) this.lastWork = now; this.nextSample = now + this.every; }
    /// if (now - this.lastWork >= this.quiet) return this.detail(now, false);
    /// return undefined;
    /// ```
    pub(crate) fn quiet_stop(
        &mut self,
        now: Instant,
    ) -> Option<String> {
        if !self.measured {
            return None;
        }
        if now >= self.next_sample {
            let worked: bool = self.sample();
            if worked {
                self.last_work = now;
            }
            self.next_sample = now + self.sample_every;
        }
        if now.saturating_duration_since(self.last_work) >= self.quiet {
            return Some(self.detail(now));
        }
        return None;
    }

    /// What:
    /// `pub(crate) fn ceiling_detail(&self, now: Instant, ceiling: Duration) -> String` words a stop at the ceiling,
    /// naming how long the call ran and what work it had last shown.
    /// Why:
    /// A call stopped at its ceiling is not a hang,
    /// and the sentence must say it was still showing work when its ceiling passed.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// return `after ${elapsed} it passed its ${ceiling} ceiling while still showing work (${this.counters()})`;
    /// ```
    pub(crate) fn ceiling_detail(
        &self,
        now: Instant,
        ceiling: Duration,
    ) -> String {
        // What: `format!` builds the sentence from the elapsed span, the ceiling and the counters.
        // Why: the stop names both the limit it passed and what it was doing when it did.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return `after ${elapsed} it passed its ${ceiling} ceiling while still showing work (${counters})`;
        // ```
        return format!(
            "after {:?} it passed its {:?} ceiling while still showing work ({})",
            now.saturating_duration_since(self.started),
            ceiling,
            self.counters()
        );
    }

    /// What:
    /// `fn detail(&self, now: Instant) -> String` builds the sentence a quiet stop prints.
    /// Why:
    /// The sentence names the quiet window it waited out,
    /// how long the call ran and the counters that showed nothing.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// return `after ${elapsed} it showed no sign of work for ${quiet} (${counters})`;
    /// ```
    fn detail(
        &self,
        now: Instant,
    ) -> String {
        return format!(
            "after {:?} it showed no sign of work for {:?} ({})",
            now.saturating_duration_since(self.started),
            self.quiet,
            self.counters()
        );
    }

    /// What:
    /// `fn counters(&self) -> String` words the bytes,
    /// the processor time and the last state a sample found.
    /// Why:
    /// A person reading a stop learns whether the call had been moving data or using the processor,
    /// and which state its task was last seen in.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// return `moved ${moved} bytes, used ${cpuMs} ms of processor time, last task state ${state}`;
    /// ```
    fn counters(&self) -> String {
        // What: `self.cpu_ticks.saturating_mul(1000) / ticks_per_second()` converts ticks to milliseconds without overflow.
        // Why: the sentence speaks a span a person can compare with the limit.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const cpuMs = Math.floor((this.cpuTicks * 1000) / rate);
        // ```
        let cpu_millis: u64 = self.cpu_ticks.saturating_mul(1000) / ticks_per_second();
        // What: `format!` builds the three readings into one clause.
        // Why: every stop sentence carries all three.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return `moved ${this.moved} bytes, used ${cpuMs} ms of processor time, last task state ${this.lastState}`;
        // ```
        return format!(
            "moved {} bytes, used {} ms of processor time, last task state {}",
            self.moved, cpu_millis, self.last_state
        );
    }

    /// What:
    /// `fn sample(&mut self) -> bool` reads the tree once and answers whether any process of it showed work since the last sample.
    /// Why:
    /// The counters of each process are compared with that process's own last reading,
    /// keyed by its number and start time,
    /// so a reused process number is never taken for the process that had it.
    fn sample(&mut self) -> bool {
        let pids: Vec<i32> = self.tree_members();
        // What: `HashSet::new()` is the empty set sibling of `BTreeSet::new()`, used here only to test membership.
        // Why: the set holds which processes this sample saw, to drop the vanished ones from `seen`.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const present = new Set<string>();
        // ```
        let mut present: HashSet<(i32, u64)> = HashSet::new();
        let mut worked: bool = false;
        let mut root_state: Option<char> = None;
        let mut first_state: Option<char> = None;
        for pid in pids {
            // What: `std::fs::read_to_string(format!("/proc/{pid}/stat")).ok()` reads the stat file, and `?` cannot be used here,
            // so a `let Some(text) = ... else { continue; }` skips a process that ended.
            // Why: a process that left the tree between the listing and this read has no counters to judge.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const text = fs.existsSync(`/proc/${pid}/stat`) ? fs.readFileSync(`/proc/${pid}/stat`, 'utf8') : undefined;
            // if (text === undefined) continue;
            // ```
            let Some(text) = std::fs::read_to_string(format!("/proc/{pid}/stat")).ok() else {
                continue;
            };
            // What: `let Some((state, ticks, started)) = parse_activity(&text) else { continue; }` unpacks the three readings.
            // Why: a malformed line names no process to compare.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const parsed = parseActivity(text);
            // if (parsed === undefined) continue;
            // const [state, ticks, started] = parsed;
            // ```
            let Some((state, ticks, started)) = parse_activity(&text) else {
                continue;
            };
            let bytes: u64 = bytes_moved_by(pid).unwrap_or(0);
            // What: `let mut working = is_at_work(state);` starts the work test with the process's own state.
            // Why: the process's own state letter is enough for most runs, and its threads are checked below only when it says no.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // let working = isAtWork(state);
            // ```
            let mut working: bool = is_at_work(state);
            if !working && let Ok(tasks) = std::fs::read_dir(format!("/proc/{pid}/task")) {
                for task in tasks.flatten() {
                    if let Ok(line) = std::fs::read_to_string(task.path().join("stat"))
                        && let Some((task_state, _, _)) = parse_activity(line.as_str())
                        && is_at_work(task_state)
                    {
                        working = true;
                        break;
                    }
                }
            }
            let key: (i32, u64) = (pid, started);
            present.insert(key);
            let previous: (u64, u64) = self.seen.insert(key, (bytes, ticks)).unwrap_or((0, 0));
            let bytes_now: u64 = bytes.saturating_sub(previous.0);
            let ticks_now: u64 = ticks.saturating_sub(previous.1);
            self.moved = self.moved.saturating_add(bytes_now);
            self.cpu_ticks = self.cpu_ticks.saturating_add(ticks_now);
            if bytes_now > 0 || ticks_now > 0 || working {
                worked = true;
            }
            if pid == self.root {
                root_state = Some(state);
            } else if first_state.is_none() {
                first_state = Some(state);
            }
        }
        if let Some(seen_state) = root_state.or(first_state) {
            self.last_state = seen_state;
        }
        let mut kept: HashMap<(i32, u64), (u64, u64)> = HashMap::new();
        for (key, counters) in self.seen.drain() {
            if present.contains(&key) {
                kept.insert(key, counters);
            }
        }
        self.seen = kept;
        return worked;
    }

    /// What:
    /// `fn tree_members(&self) -> Vec<i32>` lists the root process and every process below it,
    /// walking the `children` file of every task of each process.
    /// Why:
    /// A Git call on this host is the repository's wrapper,
    /// which may itself wait while the real Git it started does the work,
    /// so the root alone is not the call's work.
    fn tree_members(&self) -> Vec<i32> {
        // What: `HashSet::new()` holds the numbers already listed; `Vec::new()` is the stack of numbers to read.
        // Why: the stack shape visits every process once without recursion.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const seen = new Set<number>();
        // const stack = [this.root];
        // const found: number[] = [];
        // ```
        let mut seen: HashSet<i32> = HashSet::new();
        let mut stack: Vec<i32> = vec![self.root];
        let mut found: Vec<i32> = Vec::new();
        while let Some(pid) = stack.pop() {
            if !seen.insert(pid) {
                continue;
            }
            found.push(pid);
            let Ok(tasks) = std::fs::read_dir(format!("/proc/{pid}/task")) else {
                continue;
            };
            for task in tasks.flatten() {
                let path = task.path().join("children");
                let Ok(text) = std::fs::read_to_string(path) else {
                    continue;
                };
                for word in text.split_whitespace() {
                    if let Ok(child) = word.parse::<i32>() {
                        stack.push(child);
                    }
                }
            }
        }
        return found;
    }
}

/// What:
/// `pub(crate) fn output_within_until_no_sign_of_work(command, input, bound, quiet)` runs the command with `bound.limit` as its ceiling
/// and ends it early only when its process tree shows no sign of work for `quiet`.
/// Why:
/// The Git calls before a command are ended for a hang and not for taking long (issue 6555).
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function outputWithinUntilNoSignOfWork(command: Command, input: Buffer | undefined, bound: Bound, quietMs: number): Output
/// ```
pub(crate) fn output_within_until_no_sign_of_work(
    command: &mut Command,
    input: Option<&[u8]>,
    bound: &Bound,
    quiet: Duration,
) -> Result<Output, RunError> {
    return run_bounded(command, input, bound, false, Some(quiet));
}

/// What:
/// `pub(crate) fn output_within_until_no_sign_of_work_clean_environment(command, input, bound, quiet)` is the same for a command
/// whose environment was cleared and rebuilt.
/// Why:
/// `git var` runs with a cleared environment and is one of the Git calls this rule covers.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function outputWithinUntilNoSignOfWorkCleanEnvironment(command: Command, input: Buffer | undefined, bound: Bound, quietMs: number): Output
/// ```
pub(crate) fn output_within_until_no_sign_of_work_clean_environment(
    command: &mut Command,
    input: Option<&[u8]>,
    bound: &Bound,
    quiet: Duration,
) -> Result<Output, RunError> {
    return run_bounded(command, input, bound, true, Some(quiet));
}
