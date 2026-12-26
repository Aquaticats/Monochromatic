//! What:
//!  The live step commands one guest driver has started and still waits for,
//!  the watch kept while a command starts,
//!  and what a signal that ends the driver does to those steps.
//! Why:
//!  A step runs in a process group of its own,
//!  so a signal to the driver's group reaches the driver alone.
//!  Recording each started step lets the driver stop every group and name it once,
//!  then end by the same signal.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const liveSteps = new Map<ChildProcess, string>();
//! process.on('SIGINT', stopEveryLiveStepAndEndAsTheSignalEnds);
//! ```

/// Import the signal type from the `rustix` crate:
/// the registry reports and stops one of the three terminating signals.
use rustix::process::Signal;
/// Import the C integer type the raw signal numbers use in the backend's calls.
use std::ffi::c_int;

/// What:
///  One of the three signals whose arrival ends a guest driver before its steps have ended.
///  The enum keeps the three spellings and their raw numbers together.
/// Why:
///  A terminal's interrupt,
///  a stop request and a closing terminal each have a line to print.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type InterruptSignal = 'SIGHUP' | 'SIGINT' | 'SIGTERM';
/// ```
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum InterruptSignal {
    /// The hang-up a closing terminal sends.
    Hangup,
    /// The interrupt a terminal's Ctrl-C sends.
    Interrupt,
    /// The stop request a caller or service manager sends.
    Terminate,
}

/// Reads a signal's spelling and raw number and matches the signal against the terminating three.
impl InterruptSignal {
    /// The signal's own name for the one line printed when it arrives.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// signal; // 'SIGINT'
    /// ```
    pub fn name(self) -> &'static str {
        // Match each variant to the spelling the captured line uses.
        // Why: The TypeScript line names the signal by its Node spelling.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return signal;
        // ```
        return match self {
            InterruptSignal::Hangup => "SIGHUP",
            InterruptSignal::Interrupt => "SIGINT",
            InterruptSignal::Terminate => "SIGTERM",
        };
    }

    /// The raw signal number the C handler receives.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// os.constants.signals[signal];
    /// ```
    pub fn raw(self) -> c_int {
        // Convert the named variant into its rustix raw number.
        // Why: The C handler receives a number, and the watcher maps it back.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return constants.signals[this];
        // ```
        return match self {
            InterruptSignal::Hangup => Signal::HUP.as_raw(),
            InterruptSignal::Interrupt => Signal::INT.as_raw(),
            InterruptSignal::Terminate => Signal::TERM.as_raw(),
        };
    }

    /// The three watched signals in the order the TypeScript installs them.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// ['SIGHUP', 'SIGINT', 'SIGTERM'];
    /// ```
    pub fn watched() -> [InterruptSignal; 3] {
        // Return the fixed array of watched signals.
        // Why: Both installation and the stop line iterate one list.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return ['SIGHUP', 'SIGINT', 'SIGTERM'];
        // ```
        return [
            InterruptSignal::Hangup,
            InterruptSignal::Interrupt,
            InterruptSignal::Terminate,
        ];
    }

    /// Read a raw signal number as one of the watched signals.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// const watched = ['SIGHUP', 'SIGINT', 'SIGTERM'];
    /// if (!watched.includes(signal)) return undefined;
    /// ```
    pub fn from_raw(raw: c_int) -> Option<InterruptSignal> {
        // Test each watched signal's raw number.
        // Why: The watcher reads the atomic number written by the handler.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return watched.find((item) => constants.signals[item] === raw);
        // ```
        for candidate in InterruptSignal::watched() {
            if candidate.raw() == raw {
                return Some(candidate);
            }
        }
        return None;
    }

    /// The rustix signal value for ending the process or killing a group.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// signal; // passed to process.kill
    /// ```
    pub fn signal(self) -> Signal {
        // Map each variant to its rustix constant.
        // Why: rustix sends named signals without raw-number tables.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return Signal[this];
        // ```
        return match self {
            InterruptSignal::Hangup => Signal::HUP,
            InterruptSignal::Interrupt => Signal::INT,
            InterruptSignal::Terminate => Signal::TERM,
        };
    }
}

/// What:
///  The operations a live-step registry needs from the environment.
///  A real backend installs signal handlers and kills groups;
///  a test backend records the same calls without signals.
/// Why:
///  The state machine and its messages are tested directly,
///  while production uses the real process calls.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// interface LiveSignalBackend { watch(); unwatch(); stopGroup(pid); endAs(signal); writeLine(line); }
/// ```
pub trait LiveSignalBackend {
    /// Install the watch for the watched signals.
    fn watch(&mut self);
    /// Remove the watch so the next signal has its default action.
    fn unwatch(&mut self);
    /// Kill one started step's process group.
    fn stop_group(
        &mut self,
        pid: u32,
    );
    /// End this process by the signal and restore its default action.
    fn end_as(
        &mut self,
        signal: InterruptSignal,
    );
    /// Print one line to standard error.
    fn write_line(
        &mut self,
        line: &str,
    );
}

/// One started step,
/// kept by its own entry number and watch token.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// { pid, step, watchToken }
/// ```
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct LiveStepEntry {
    /// The entry's number,
    /// which its release names.
    pub id: u64,
    /// The process number of the group the step leads.
    pub pid: u32,
    /// The command as a refusal names it.
    pub step: String,
    /// The watch token this entry owns.
    pub token: u64,
}

/// What:
///  The live-step table and watch tokens over one signal backend.
/// Why:
///  A step is recorded while its wait runs and forgotten when the wait answers,
///  and the watch is installed only while at least one token is kept.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class LiveSteps { liveSteps = new Map(); stepsKept = new Set(); }
/// ```
pub struct LiveSteps<Backend: LiveSignalBackend> {
    /// The signals and printing this registry uses.
    backend: Backend,
    /// The watch tokens currently kept,
    /// by number.
    tokens: Vec<u64>,
    /// The started steps currently held,
    /// in insertion order.
    entries: Vec<LiveStepEntry>,
    /// The next number either a token or an entry uses.
    next_id: u64,
}

/// Builds the registry over one backend and records,
/// releases and stops the watched tokens and started steps.
impl<Backend: LiveSignalBackend> LiveSteps<Backend> {
    /// Build an empty registry over one backend.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// new LiveSteps(backend);
    /// ```
    pub fn new(backend: Backend) -> Self {
        // Start with no tokens, no entries and the first id at one.
        // Why: Zero is not used as a token or entry number.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return { backend, tokens: [], entries: [], nextId: 1 };
        // ```
        return Self {
            backend,
            tokens: Vec::new(),
            entries: Vec::new(),
            next_id: 1,
        };
    }

    /// Allocate a fresh number.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// this.nextId++;
    /// ```
    fn fresh_id(&mut self) -> u64 {
        // Read and advance the counter.
        // Why: Each token and entry needs a number its release can name.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const id = this.nextId; this.nextId += 1; return id;
        // ```
        let id: u64 = self.next_id;
        self.next_id = self.next_id.saturating_add(1);
        return id;
    }

    /// Keep the watch for one more step command,
    /// installing it for the first.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// keepTheWatchWhileAStepStarts()
    /// ```
    pub fn keep_watch_while_a_step_starts(&mut self) -> u64 {
        // The first token installs the watch.
        // Why: A driver with no step keeps the default action of every signal.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const first = this.tokens.length === 0;
        // ```
        let first: bool = self.tokens.is_empty();
        let token: u64 = self.fresh_id();
        self.tokens.push(token);
        if first {
            self.backend.watch();
        }
        return token;
    }

    /// Release one watch token and remove the watch once none is left.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// releaseTheWatch({ kept })
    /// ```
    pub fn release_watch(
        &mut self,
        token: u64,
    ) -> bool {
        // Find and remove the token.
        // Why: A token released twice is ignored, as the TypeScript Set delete is.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (!this.tokens.delete(token)) return false;
        // ```
        let position: Option<usize> = self.tokens.iter().position(|item| return *item == token);
        let Some(index) = position else {
            return false;
        };
        self.tokens.remove(index);
        if self.tokens.is_empty() {
            self.backend.unwatch();
        }
        return true;
    }

    /// Record one started step and keep the watch for its wait.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// holdTheLiveStep({ child, step })
    /// ```
    pub fn hold_live_step(
        &mut self,
        pid: u32,
        step: String,
    ) -> u64 {
        // Keep a watch token for the wait, then insert the entry.
        // Why: The watch covers both the start and the wait.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const token = this.keepTheWatchWhileAStepStarts();
        // ```
        let token: u64 = self.keep_watch_while_a_step_starts();
        let id: u64 = self.fresh_id();
        self.entries.push(LiveStepEntry {
            id,
            pid,
            step,
            token,
        });
        return id;
    }

    /// Forget one started step and release its own watch token.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// if (!liveSteps.delete(child)) return;
    /// releaseTheWatch({ kept });
    /// ```
    pub fn release_step(
        &mut self,
        entry: u64,
    ) -> bool {
        // Find the entry, remove it, then release its token.
        // Why: Entries are kept while a stop runs and forgotten when the wait answers.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (!this.entries.delete(entry)) return false;
        // ```
        let position: Option<usize> = self.entries.iter().position(|item| return item.id == entry);
        let Some(index) = position else {
            return false;
        };
        let removed: LiveStepEntry = self.entries.remove(index);
        let released: bool = self.release_watch(removed.token);
        return released;
    }

    /// The entries currently held,
    /// in the order their steps started.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// [...liveSteps.entries()];
    /// ```
    pub fn entries(&self) -> &[LiveStepEntry] {
        // Borrow the current entry list.
        // Why: The stop loop and its tests read the entries without copying.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return this.entries;
        // ```
        return self.entries.as_slice();
    }

    /// Whether a step is between its start and its record.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// this.tokens.size > this.entries.size;
    /// ```
    pub fn a_step_is_starting(&self) -> bool {
        // A start keeps a token without an entry, and every entry keeps one token of its own.
        // Why: A signal that arrives during a start must wait for the entry that names the new process.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return this.tokens.size > this.entries.size;
        // ```
        return self.tokens.len() > self.entries.len();
    }

    /// Whether the signal watch is installed right now.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// this.tokens.size > 0;
    /// ```
    pub fn watch_is_installed(&self) -> bool {
        // A watch exists exactly while one token is kept.
        // Why: The tests and a caller can read that state without counting calls.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return this.tokens.size > 0;
        // ```
        return !self.tokens.is_empty();
    }

    /// Stop every live step group,
    /// print the one line,
    /// and end as the signal.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// function stopEveryLiveStepAndEndAsTheSignalEnds(signal) { ... }
    /// ```
    pub fn stop_every_live_step_and_end_as_the_signal_ends(
        &mut self,
        signal: InterruptSignal,
    ) {
        // Snapshot the entries, kill every group, and build the right-hand parts.
        // Why: The message keeps the entry order and a stop call cannot change it.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const stopped = [];
        // for (const [child, step] of liveSteps) { stopProcessGroup({ child }); stopped.push(...); }
        // ```
        let entries: Vec<(u32, String)> = self
            .entries
            .iter()
            .map(|item| return (item.pid, item.step.clone()))
            .collect();
        let mut stopped: Vec<String> = Vec::new();
        for (pid, step) in entries {
            if pid != 0 {
                self.backend.stop_group(pid);
                stopped.push(format!("{step} (process group {pid})"));
            } else {
                stopped.push(step);
            }
        }
        let line: String = stopped_line(signal, stopped.as_slice());
        self.backend.write_line(line.as_str());
        self.backend.end_as(signal);
    }
}

/// The one line printed when a signal reaches a driver and it stops its steps.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// if (stopped.length === 0)
///   return `git-policy guest step: ${signal}, and this run had no step command still running`;
/// return `git-policy guest step: ${signal}, so this run stopped every step command it had started and still had running: ${stopped.join('; ')}`;
/// ```
pub fn stopped_line(
    signal: InterruptSignal,
    stopped: &[String],
) -> String {
    // Choose the no-step line or the joined stopped list.
    // Why: The line a person reads during an interrupt names every stopped group.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return stopped.length === 0 ? ... : ...;
    // ```
    if stopped.is_empty() {
        return format!(
            "git-policy guest step: {}, and this run had no step command still running",
            signal.name()
        );
    }
    return format!(
        "git-policy guest step: {}, so this run stopped every step command it had started and still had running: {}",
        signal.name(),
        stopped.join("; ")
    );
}

/// Sidecar tests for the live-step registry state.
#[cfg(test)]
#[path = "guest_execution_live_steps_tests.rs"]
mod tests;
