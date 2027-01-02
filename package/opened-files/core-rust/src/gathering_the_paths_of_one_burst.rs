//! What:
//!     The paths one burst of later starts sent and when they are due for delivery.
//! Why:
//!     Explorer starts one process for each selected song;
//!     a short quiet window combines their paths into one list.
//!     The quiet window is plain Rust so its controls run on Linux,
//!     while only the Windows server calls it outside tests.

/// Imports the owned path type.
/// What:
///     `PathBuf` is an owned file path,
///     the sibling of the borrowed `Path`.
/// Why:
///     The gather keeps the paths of a burst until their quiet time ends.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type PathBuf = string;
/// ```
use std::path::PathBuf;
/// Imports the shared owner of the wake a worker signals.
/// What:
///     `Arc` counts owners of one wake across the listener and every worker;
///     its siblings `Box` and `Rc` own alone or share on one thread only.
/// Why:
///     Every worker signals the one wake the listener waits on,
///     and a worker may outlive the listener briefly.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: every object is shared by reference.
/// ```
use std::sync::Arc;
/// Imports the time types and the quiet windows.
/// What:
///     `Duration` is a length of time;
///     `Instant` is a monotonic time point.
/// Why:
///     The quiet and longest windows are measured from arrival instants.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Duration = number; type Instant = number;
/// ```
use std::time::{
    Duration,
    Instant,
};

/// What:
///     `GATHER_QUIET` is how long the owner waits after the last new request before delivering the gathered paths.
/// Why:
///     One song waits only this short quiet time,
///     far below a wait a person feels.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const GATHER_QUIET_MS = 100;
/// ```
const GATHER_QUIET: Duration = Duration::from_millis(100);

/// What:
///     `GATHER_LONGEST` caps how long a continuing trickle of requests can hold the first batch.
/// Why:
///     Nothing larger than twenty processes started together has to combine;
///     the cap keeps a steady stream from postponing delivery forever.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const GATHER_LONGEST_MS = 2000;
/// ```
const GATHER_LONGEST: Duration = Duration::from_millis(2000);

/// What:
///     `ListenerWake` is the signal a worker gives after it adds paths to the gather,
///     so a listener that waits for the next later start looks at the gather again.
/// Why:
///     The Windows listener waits on an event beside the pipe connect and the stop event,
///     while a Linux control waits on a condition variable,
///     so the gather asks for the wake without naming the platform's primitive.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// interface ListenerWake { wake(): void }
/// ```
pub(crate) trait ListenerWake: Send + Sync {
    /// What:
    ///     `wake` tells the listener that paths were added.
    /// Why:
    ///     The listener's wait ends at once instead of at the next connection.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// wake(): void;
    /// ```
    fn wake(&self);
}

/// What:
///     `Gather` holds paths received in one burst and decides when to deliver them.
/// Why:
///     Explorer starts one process per selected song;
///     a short quiet window combines their paths into one list.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class Gather { paths: string[]; hasPending: boolean; first: Instant; last: Instant; wake: ListenerWake; }
/// ```
pub(crate) struct Gather {
    /// The paths received since the last delivery.
    paths: Vec<PathBuf>,
    /// Whether a request arrived,
    /// also when it had no paths.
    has_pending: bool,
    /// Whether any request in this burst asked to start playing at once.
    start_playing: bool,
    /// When the first request of this burst arrived.
    first: Instant,
    /// When the most recent request of this burst arrived.
    last: Instant,
    /// The listener's wake,
    /// signalled after every added request.
    wake: Arc<dyn ListenerWake>,
}

/// Methods of `Gather`.
impl Gather {
    /// What:
    ///     `new` starts a gather with the owner's own initial paths and start-playing flag.
    /// Why:
    ///     The first start's own named paths join the later starts of the same burst.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// static new(initial: string[], startPlaying: boolean, wake: ListenerWake): Gather
    /// ```
    pub(crate) fn new(
        initial: Vec<PathBuf>,
        start_playing: bool,
        wake: Arc<dyn ListenerWake>,
    ) -> Gather {
        // What:     `now` is the single arrival time for an initial nonempty path list.
        // Why:      Initial paths start the same quiet window as a client request.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const now = performance.now();
        // ```
        let now: Instant = Instant::now();
        // What:     `has_initial` records whether the owner brought its own paths.
        // Why:      An owner started without songs waits for the first later request instead of delivering an empty open.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const hasInitial = initial.length > 0;
        // ```
        let has_initial: bool = !initial.is_empty();
        // What:     `gather` holds the initial paths and their times.
        // Why:      The server thread takes it from here.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return new Gather(initial, hasInitial, startPlaying && hasInitial, now, now);
        // ```
        return Gather {
            paths: initial,
            has_pending: has_initial,
            start_playing: start_playing && has_initial,
            first: now,
            last: now,
            wake,
        };
    }

    /// What:
    ///     `push` adds one later start's paths and start-playing flag to the pending burst,
    ///     keeping an empty request as a pending open that brings the window forward.
    /// Why:
    ///     A start without songs is handed over too,
    ///     and a burst's paths wait for its quiet time.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// push(paths: string[], startPlaying: boolean): void { if (!this.hasPending) this.first = now(); this.hasPending = true; this.paths.push(...paths); if (startPlaying && paths.length > 0) this.startPlaying = true; this.last = now(); }
    /// ```
    pub(crate) fn push(
        &mut self,
        paths: Vec<PathBuf>,
        start_playing: bool,
    ) {
        // What:     `asks_to_play` records a start-playing request.
        // Why:      Any one request in the burst, with or without paths, turns playing on.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const asksToPlay = startPlaying;
        // ```
        let asks_to_play: bool = start_playing;
        if asks_to_play {
            self.start_playing = true;
        }
        // What:     `now` is this request's arrival time.
        // Why:      Both the longest and quiet deadlines use arrival times.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const now = performance.now();
        // ```
        let now: Instant = Instant::now();
        // What:     `if !self.has_pending` starts a new burst.
        // Why:      The first arrival fixes the longest deadline.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (!this.hasPending) { this.hasPending = true; this.first = now; }
        // ```
        if !self.has_pending {
            // What:     Marks the burst as pending and fixes its start.
            // Why:      The first request of a burst starts the longest window.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // this.hasPending = true;
            // this.first = now;
            // ```
            self.has_pending = true;
            self.first = now;
        }
        // What:     Appends this request's paths, possibly none.
        // Why:      All paths of the burst become one opened list.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // this.paths.push(...paths);
        // ```
        self.paths.extend(paths);
        // What:     Sets the last arrival to now.
        // Why:      The quiet deadline counts from the last request.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // this.last = now;
        // ```
        self.last = now;
        // What:     `self.wake` is left unsignalled here: today the listener learns of new paths
        //           only when its own pipe event or timeout ends its wait.
        // Why:      The red control must compile and fail on the missing wake before the fix.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // // missing: this.wake.wake();
        // ```
        let _ = &self.wake;
    }

    /// What:
    ///     `deadline` answers when the pending burst is due,
    ///     or nothing when no request waits.
    /// Why:
    ///     The server loop waits until that moment,
    ///     whichever comes first:
    ///     quiet or longest.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// deadline(): Instant | undefined { return this.hasPending ? min(this.last + QUIET, this.first + LONGEST) : undefined; }
    /// ```
    pub(crate) fn deadline(&self) -> Option<Instant> {
        // What:     `if !self.has_pending` answers no deadline.
        // Why:      An idle server waits only for a client or its stop event.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (!this.hasPending) return undefined;
        // ```
        if !self.has_pending {
            // What:     Returns no deadline.
            // Why:      Nothing is waiting to be delivered.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // return undefined;
            // ```
            return None;
        }
        // What:     `quiet_at` is when the quiet window ends.
        // Why:      A gap of `GATHER_QUIET` since the last request ends the burst.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const quietAt = this.last + QUIET;
        // ```
        let quiet_at: Instant = self.last + GATHER_QUIET;
        // What:     `longest_at` is when the longest window ends.
        // Why:      Even a steady trickle cannot postpone the first batch past it.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const longestAt = this.first + LONGEST;
        // ```
        let longest_at: Instant = self.first + GATHER_LONGEST;
        // What:     Returns whichever deadline comes first.
        // Why:      The burst ends at the earlier of quiet and longest.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return quietAt < longestAt ? quietAt : longestAt;
        // ```
        return Some(if quiet_at < longest_at {
            quiet_at
        } else {
            longest_at
        });
    }

    /// What:
    ///     `take_if_due` takes the pending paths and start-playing flag when their deadline has passed.
    /// Why:
    ///     The server loop turns a due burst into one opened value and sorts its paths.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// takeIfDue(): [paths: string[], startPlaying: boolean] | undefined
    /// ```
    pub(crate) fn take_if_due(&mut self) -> Option<(Vec<PathBuf>, bool)> {
        // What:     `deadline` is the burst's due time, or nothing.
        // Why:      The check below compares now with it.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const deadline = this.deadline();
        // ```
        let deadline: Option<Instant> = self.deadline();
        // What:     `deadline?` extracts the due time or returns nothing.
        // Why:      An empty gather has nothing to take.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (!deadline || performance.now() < deadline) return undefined;
        // ```
        let at = deadline?;
        // What:     `if Instant::now() < at` checks the quiet window is still running.
        // Why:      The burst is not delivered early.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (performance.now() < at) return undefined;
        // ```
        if Instant::now() < at {
            // What:     Returns no paths yet.
            // Why:      The quiet time has not passed.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // return undefined;
            // ```
            return None;
        }
        // What:     `paths` takes the pending list and leaves an empty one behind.
        // Why:      The next burst starts fresh.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const paths = this.paths; this.paths = [];
        // ```
        let paths: Vec<PathBuf> = std::mem::take(&mut self.paths);
        // What:     `start_playing` is true when any request in the burst asked to play.
        // Why:      The flag travels without songs too, and one visit carries the wish of any request in the burst.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const startPlaying = this.startPlaying;
        // ```
        let start_playing: bool = self.start_playing;
        // What:     Marks the gather empty again.
        // Why:      The next request starts a new burst.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // this.hasPending = false; this.startPlaying = false;
        // ```
        self.has_pending = false;
        self.start_playing = false;
        // What:     Returns the paths and start-playing flag.
        // Why:      The server sorts the paths and delivers them as one open.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return [paths, startPlaying];
        // ```
        return Some((paths, start_playing));
    }
}

/// What:
///     `mod tests` declares the controls for the quiet window.
/// Why:
///     The quiet-time decision is plain Rust tested on Linux.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // `gathering_the_paths_of_one_burst_tests.rs` beside this file.
/// ```
#[cfg(test)]
#[path = "gathering_the_paths_of_one_burst_tests.rs"]
mod tests;
