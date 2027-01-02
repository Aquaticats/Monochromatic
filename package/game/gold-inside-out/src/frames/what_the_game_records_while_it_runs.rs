//! What:
//!     What the game writes down about its frames while it runs:
//!     the log of the last frames,
//!     the notes of what happened and in which frame,
//!     the queues of the rest of the computer,
//!     the frame that the game is at and when it began,
//!     and the time of the rules inside the fixed step.
//! Why:
//!     The frames are finished in three places at once,
//!     and the end report and the automatic settings read what these systems recorded.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // The log, the notes, the computer's queues and the game's own frame clock.
//! ```

/// What:
///     `use bevy::prelude::*;` brings in Bevy's prelude:
///     the resource handles `Res` and `ResMut`,
///     the query `Query`,
///     the state `State`,
///     the local `Local` that keeps a system's own value between calls,
///     the clock `Time`,
///     the window `Window`,
///     the message types `MessageReader` and `MessageWriter`,
///     the exit message `AppExit`,
///     the `Resource` derive,
///     and `With`.
/// Why:
///     The systems here are Bevy systems whose arguments are those handles,
///     and `Now` and `RulesAt` are Bevy resources.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { Res, ResMut, Query, State, Local, Time, Window, MessageReader, MessageWriter, AppExit, With } from '@bevy/prelude';
/// ```
use bevy::prelude::*;
/// What:
///     `PrimaryWindow` marks the one main window of the game.
/// Why:
///     `end` looks at the main window to know whether it is in front,
///     and that query is written `Query<&Window, With<PrimaryWindow>>`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { PrimaryWindow } from '@bevy/window';
/// ```
use bevy::window::PrimaryWindow;
/// What:
///     `use crate::game::Mode;` brings `Mode`,
///     the state that says whether the game is on its title,
///     in flight,
///     in the shop,
///     paused,
///     won or lost.
/// Why:
///     `end` and `look_around` read the mode to know whether a frame moved and what the note says.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { Mode } from '../game';
/// ```
use crate::game::Mode;
/// What:
///     Two names about your planes come from `src/game/planes.rs`:
///     `Plane` is the component of one plane,
///     and `Status` tells whether it flies,
///     parks or is lost.
/// Why:
///     `look_around` counts the planes in flight to note a take-off or a loss.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Status } from '../game/planes';
/// import type { Plane } from '../game/planes';
/// ```
use crate::game::planes::{Plane, Status};
/// What:
///     `Sites` is the resource that holds the live state of every building site.
/// Why:
///     `look_around` counts your open pads from it to note a landing.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { Sites } from '../game/sites';
/// ```
use crate::game::sites::Sites;
/// What:
///     Four names come from the timing vocabulary in `what_a_frame_is_timed_in`:
///     `Frame` is one frame's numbers,
///     `Part` picks the part of the rules,
///     `SPENT` holds the time added to each part,
///     and `STAGES` is the card's stage count for the card result callback.
/// Why:
///     The log stores `Frame`s,
///     and the rules timer adds to `SPENT` for `Part::Rules`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Frame, Part, SPENT, STAGES } from './what_a_frame_is_timed_in';
/// ```
use super::what_a_frame_is_timed_in::{Frame, Part, SPENT, STAGES};
/// What:
///     `use std::sync::Mutex;` brings in the standard library's mutual-exclusion lock:
///     a box that only one thread can open at a time.
/// Why:
///     The frame log and the notes are written by the game's thread,
///     the drawing thread and the report thread,
///     so one lock guards each of them.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Single-threaded JS has no Mutex; a plain array would do.
/// ```
use std::sync::Mutex;
/// What:
///     Three names from the standard atomics come in:
///     `AtomicU32` and `AtomicU64` are 32-bit and 64-bit numbers that several threads may read and write without a lock,
///     and `Relaxed` is the memory ordering that only keeps each thread's own operations in order.
/// Why:
///     The current frame number,
///     the last hand-over time,
///     the waking times and the chosen way of drawing are shared between threads this way.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // In JS one thread owns these values; no atomics exist.
/// ```
use std::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
/// What:
///     Two names from the standard time come in:
///     `Instant` is a monotonic point in time,
///     and `Duration` is a length of time.
/// Why:
///     The frame's start and the sleeping thread's naps are measured with them,
///     and `Duration::from_micros` asks for a nap of four milliseconds.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // performance.now() for Instant; a number of milliseconds for Duration.
/// ```
use std::time::{Duration, Instant};

/// The frames of this session,
/// the last ones only if it was very long.
pub(super) struct Log {
    /// The frames in the order they came,
    /// up to `MOST` of them.
    list: Vec<Frame>,
    /// How many frames were added in all,
    /// used to overwrite the oldest slot when the list is full.
    next: usize,
}
/// Twenty minutes at 60 frames a second.
const MOST: usize = 72_000;
/// A frame is finished in three places:
/// the game,
/// the thread that draws,
/// and the card,
/// frames later.
static LOG: Mutex<Log> = Mutex::new(Log { list: Vec::new(), next: 0 });
/// What:
///     `log` locks the one frame log and hands back the guard that gives access to it.
/// Why:
///     The game thread adds frames,
///     the drawing thread fills in the card's times and the report reads the list,
///     so every use goes through this lock.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function log(): Log {
///   return LOG; // JS needs no lock
/// }
/// ```
pub(super) fn log() -> std::sync::MutexGuard<'static, Log> {
    return LOG.lock().unwrap_or_else(|e| return e.into_inner())
}
/// What:
///     `impl Log` adds frames to the list,
///     reads them newest or oldest first,
///     and fills in the graphics card's own times for a frame.
/// Why:
///     One log serves the game thread,
///     the drawing thread and the report,
///     and this is the only code that touches its slots.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// namespace Log {
///   export function add(l: Log, f: Frame): void;
///   export function back(l: Log): IterableIterator<Frame>;
///   export function card(l: Log, n: number, began: number, stages: number[]): void;
///   export function all(l: Log): Frame[];
/// }
/// ```
impl Log {
    /// What:
    ///     `add` reserves room for `MOST` frames once and appends `f`,
    ///     overwriting the oldest frame when the list is full.
    /// Why:
    ///     Reserving all the room at once keeps a growing array from holding up a frame,
    ///     and overwriting keeps a long session's memory bounded.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// if (l.list.length < MOST) l.list.push(f);
    /// else l.list[l.next % MOST] = f;
    /// l.next += 1;
    /// ```
    pub(super) fn add(&mut self, f: Frame) {
        if self.list.capacity() < MOST {
            // All the room at once: growing it later would hold up a frame.
            self.list.reserve_exact(MOST);
        }
        if self.list.len() < MOST {
            self.list.push(f);
        } else {
            self.list[self.next % MOST] = f;
        }
        self.next += 1;
    }
    /// The newest first.
    pub(super) fn back(&self) -> impl Iterator<Item = &Frame> {
        let (new, old) = self.list.split_at(if self.list.len() < MOST { self.list.len() } else { self.next % MOST });
        return new.iter().rev().chain(old.iter().rev())
    }
    /// What:
    ///     `card` finds the frame numbered `n` among the last eight and writes the card's begin time and stage times into it.
    /// Why:
    ///     The card tells its times a few frames after the frame was made,
    ///     and the frame is still in the log to be filled in.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// for (let k = 1; k <= 8; k++) {
    ///   const i = (l.next - k) % MOST;
    ///   if (l.list[i].n === n) { l.list[i].stages = stages; l.list[i].began = began; l.list[i].known = true; return; }
    /// }
    /// ```
    pub(super) fn card(&mut self, n: u32, began: f64, stages: [f32; STAGES.len() + 1]) {
        // It is one of the last few.
        for k in 1..=8 {
            let Some(i) = self.next.checked_sub(k).map(|i| return i % MOST) else { return };
            if self.list[i].n == n {
                (self.list[i].stages, self.list[i].began, self.list[i].known) = (stages, began, true);
                return;
            }
        }
    }
    /// The oldest first.
    pub(super) fn all(&self) -> Vec<Frame> {
        let mut v: Vec<Frame> = self.back().copied().collect();
        v.reverse();
        return v
    }
}

/// For testing:
/// PLANE_FRAMES=90 closes the game after so many seconds,
/// and counts frames without the window in front too.
pub(super) fn test_seconds() -> Option<f32> {
    /// What:
    ///     `S` caches the parsed `PLANE_FRAMES` value so the environment is read once.
    /// Why:
    ///     Every frame asks the test time and an environment lookup each frame would be wasted work.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// let S: number | null | undefined;
    /// ```
    static S: std::sync::OnceLock<Option<f32>> = std::sync::OnceLock::new();
    return *S.get_or_init(|| return std::env::var("PLANE_FRAMES").ok()?.parse().ok())
}
/// What:
///     `close_after` asks the game to exit with success once the fixed test time has passed.
/// Why:
///     With `PLANE_FRAMES` set the game closes itself so a run needs no person to stop it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// if (testSeconds() !== undefined && time.elapsed > testSeconds()!) app.exit(AppExit.Success);
/// ```
pub(super) fn close_after(time: Res<Time<bevy::time::Real>>, mut exit: MessageWriter<AppExit>) {
    if test_seconds().is_some_and(|s| return time.elapsed_secs() > s) {
        exit.write(AppExit::Success);
    }
}
/// Microseconds since the program began,
/// for clocks that several threads read.
pub(super) fn micros() -> u64 {
    /// What:
    ///     `START` is the moment the program first asked for the time.
    /// Why:
    ///     Every later `micros` call subtracts that moment,
    ///     so clocks on all threads share one zero.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// let START: number | undefined;
    /// ```
    static START: std::sync::OnceLock<Instant> = std::sync::OnceLock::new();
    return START.get_or_init(Instant::now).elapsed().as_micros() as u64
}

/// Things that happened,
/// with the frame they happened in.
/// They may have to do with a frame that came late.
pub(super) static NOTES: Mutex<Vec<(u32, &'static str)>> = Mutex::new(Vec::new());
/// What:
///     `AT` is the number of the frame that is running now,
///     so a note taken during it knows which frame it belongs to.
/// Why:
///     `note` is called from wherever a thing happens and has no frame argument.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// let AT = 0;
/// ```
static AT: AtomicU32 = AtomicU32::new(0);
/// See [`Frame::way`].
/// 0 is none.
pub static WAY: AtomicU32 = AtomicU32::new(0);
/// What:
///     `WAYS` gives each way of drawing a name in the end report,
///     in the order of the numbers that `way` holds:
///     no way at all,
///     full or light picture with real time or without.
/// Why:
///     When several ways of drawing are compared,
///     the report says for each how often it was shown again and how late it came.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const WAYS = ["", "full picture, with real time", "light picture, with real time", "full picture, without real time", "light picture, without real time"];
/// ```
pub const WAYS: [&str; 5] = ["", "full picture, with real time", "light picture, with real time", "full picture, without real time", "light picture, without real time"];
/// What:
///     `note` writes down that something happened in the current frame,
///     keeping at most 20000 notes.
/// Why:
///     The report names what happened just before a late frame,
///     so the cause is easy to find.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function note(what: string): void {
///   if (NOTES.length < 20000) NOTES.push([AT, what]);
/// }
/// ```
pub fn note(what: &'static str) {
    let mut n = NOTES.lock().unwrap_or_else(|e| return e.into_inner());
    if n.len() < 20_000 {
        n.push((AT.load(Relaxed), what));
    }
}
/// A thread that does nothing but sleep a little over and over.
/// When it wakes up late,
/// the whole computer was held up.
pub(super) static WOKE: AtomicU64 = AtomicU64::new(0);
/// What:
///     `OVERSLEPT` is the longest time,
///     in microseconds,
///     that the sleeping thread woke later than it asked in the last gap.
/// Why:
///     When a frame comes late and this number is large,
///     the whole computer was held up rather than the game.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// let OVERSLEPT = 0;
/// ```
pub(super) static OVERSLEPT: AtomicU64 = AtomicU64::new(0);
/// What:
///     `NAP` is how long the computer-watching thread sleeps each round,
///     in microseconds.
/// Why:
///     Four milliseconds is short enough to notice a held-up computer inside one frame,
///     and long enough not to load the processor.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const NAP = 4000;
/// ```
pub(super) const NAP: u64 = 4000;
/// How long programs on this computer have waited for the processor and for the disk,
/// in microseconds since it was
/// switched on,
/// second by second.
/// Linux counts that.
pub(super) static QUEUES: Mutex<Vec<[u64; 3]>> = Mutex::new(Vec::new());
/// What:
///     `watch_the_computer` loops forever in its own thread:
///     it sleeps `NAP` microseconds,
///     records how late it woke,
///     and every 250 rounds reads the processor and disk wait totals from `/proc/pressure` and stores them.
/// Why:
///     The report tells how busy the rest of the computer was around a late frame,
///     which tells a slow game from a slow computer.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// while (true) {
///   const from = micros(); sleep(NAP); const to = micros();
///   overslept = Math.max(overslept, to - from - NAP); woke = to;
///   if (++k % 250 === 0) readPressureTotals();
/// }
/// ```
pub(super) fn watch_the_computer() {
    let waited = |what: &str| -> Option<u64> { return std::fs::read_to_string(format!("/proc/pressure/{what}")).ok()?.lines().next()?.rsplit_once("total=")?.1.parse().ok() };
    let (mut looks, mut k) = (true, 0u32);
    loop {
        let from = micros();
        std::thread::sleep(Duration::from_micros(NAP));
        let to = micros();
        OVERSLEPT.fetch_max((to - from).saturating_sub(NAP), Relaxed);
        WOKE.store(to, Relaxed);
        k += 1;
        if looks && k.is_multiple_of(250) {
            match (waited("cpu"), waited("io")) {
                (Some(cpu), Some(io)) => {
                    let mut q = QUEUES.lock().unwrap_or_else(|e| return e.into_inner());
                    if q.len() < 7200 {
                        q.push([to, cpu, io]);
                    }
                }
                _ => looks = false,
            }
        }
    }
}
/// The frame that the game is at,
/// and when it began.
#[derive(Resource, Clone, Copy)]
pub(super) struct Now(/** Which frame the game is at. */pub(super) Frame, /** When the game's half of that frame began. */pub(super) Instant);
/// When the drawing thread took over the last frame.
pub(super) static HANDED: AtomicU64 = AtomicU64::new(0);

/// What:
///     `begin` starts a new frame:
///     it numbers it,
///     records how long the drawing thread's hand-over took,
///     stamps the new number in `AT` and zeroes the part timers.
/// Why:
///     The first system of each frame must reset the numbers of the frame before anything else is timed.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function begin(now: Now): void {
///   now.frame = { n: now.frame.n + 1, window: ..., ... };
///   now.started = performance.now();
///   AT = now.frame.n;
///   SPENT.fill(0);
/// }
/// ```
pub(super) fn begin(mut now: ResMut<Now>) {
    *now = Now(Frame { n: now.0.n.wrapping_add(1), window: micros().saturating_sub(HANDED.load(Relaxed)) as f32 / 1000.0, ..default() }, Instant::now());
    AT.store(now.0.n, Relaxed);
    for p in &SPENT {
        p.store(0, Relaxed);
    }
}
/// What:
///     `end` closes the frame:
///     it writes the game's time,
///     whether the valley moved and flew,
///     the way of drawing,
///     and the time of every part read from the counters.
/// Why:
///     These numbers are what the log,
///     the automatic settings and the report compare from frame to frame.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function end(now: Now, mode: State<Mode>, windows: Query<Window>): void {
///   now.frame.game = elapsed; now.frame.moves = ...; now.frame.flies = ...;
///   now.frame.parts = SPENT.map(p => p / 1e6);
/// }
/// ```
pub(super) fn end(mut now: ResMut<Now>, mode: Option<Res<State<Mode>>>, windows: Query<&Window, With<PrimaryWindow>>) {
    now.0.game = now.1.elapsed().as_secs_f32() * 1000.0;
    let front = windows.iter().any(|w| return w.focused) || test_seconds().is_some();
    now.0.moves = front && mode.as_ref().is_some_and(|m| matches!(m.get(), Mode::Fly | Mode::Title));
    now.0.way = WAY.load(Relaxed) as u8;
    now.0.flies = front && mode.is_some_and(|m| return *m.get() == Mode::Fly);
    for (to, p) in now.0.parts.iter_mut().zip(&SPENT) {
        *to = p.load(Relaxed) as f32 / 1e6;
    }
}

/// Writes down what happens in the game.
pub(super) fn look_around(mode: Option<Res<State<Mode>>>, planes: Query<&Plane>, sites: Option<Res<Sites>>, mut had: Local<(Option<Mode>, usize, usize)>) {
    let Some(game_mode) = mode.map(|m| return *m.get()) else { return };
    let up = planes.iter().filter(|p| return p.status == Status::Flying).count();
    let pads = sites.map_or(0, |s| return s.list.iter().filter(|site| return site.mine).count());
    let flew = had.0 == Some(Mode::Fly) && game_mode == Mode::Fly;
    if had.0 != Some(game_mode) {
        note(match game_mode {
            Mode::Title => "the title came up",
            Mode::Fly => "flying went on",
            Mode::Shop => "a pad's screen opened",
            Mode::Paused => "it was paused",
            Mode::Won | Mode::Lost => "the game was over",
        });
    } else if flew && pads > had.2 {
        note("a plane landed");
    } else if flew && up > had.1 {
        note("a plane took off");
    } else if flew && up < had.1 {
        note("a plane was lost or landed");
    }
    *had = (Some(game_mode), up, pads);
}

/// What:
///     `RulesAt` is the moment the rules step of the current frame began.
/// Why:
///     The rules timer is kept in a resource so `rules_end` can read how long the step took.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type RulesAt = { at: number };
/// ```
#[derive(Resource)]
pub(super) struct RulesAt(/** When the rules step of this frame began. */pub(super) Instant);
/// What:
///     `rules_begin` records the moment the fixed step's rules begin.
/// Why:
///     The time between this moment and `rules_end` is the rules part of the frame.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function rulesBegin(at: RulesAt): void { at.at = performance.now(); }
/// ```
pub(super) fn rules_begin(mut at: ResMut<RulesAt>) {
    at.0 = Instant::now();
}
/// What:
///     `rules_end` adds the time since `rules_begin` to the rules counter.
/// Why:
///     The end report names the rules' share of the run separately from the picture.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function rulesEnd(at: RulesAt): void { SPENT[Part.Rules] += now() - at.at; }
/// ```
pub(super) fn rules_end(at: Res<RulesAt>) {
    SPENT[Part::Rules as usize].fetch_add(at.0.elapsed().as_nanos() as u64, Relaxed);
}
