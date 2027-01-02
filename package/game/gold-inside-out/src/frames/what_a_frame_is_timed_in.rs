//! What:
//!     The words that a frame's timing is told in:
//!     the parts of the processor's work that are timed on their own,
//!     the stages of the graphics card's work,
//!     the legs of the time between two pictures on the drawing thread,
//!     one frame's numbers,
//!     and the helper `below` that reads a share of a list.
//! Why:
//!     The log,
//!     the drawing thread,
//!     the diagnosis and the end report all speak about frames with these types and constants.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // The shared timing vocabulary: Part, Stage, Leg, Frame and below().
//! ```

/// What:
///     `use std::sync::atomic::{AtomicU64, Ordering::Relaxed};` brings in:
///     `AtomicU64`,
///     a 64-bit counter that several threads may add to without a lock,
///     and `Relaxed`,
///     the weakest memory ordering,
///     which only promises that one thread's own writes stay in order.
/// Why:
///     The time spent in each part is added by whichever thread does that part and read later by the reporting thread,
///     and the counted nanoseconds need no ordering beyond the number itself.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // JS has no threads sharing an atomic counter; in TS this would be a mutable bigint in one thread.
/// ```
use std::sync::atomic::{AtomicU64, Ordering::Relaxed};
/// What:
///     `Instant` is a point in time from a clock that only moves forward and never jumps with daylight saving.
/// Why:
///     Each span and each frame is timed by the difference between two `Instant`s.
///     In TypeScript `performance.now()` returns the same kind of monotonic time as a number.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // performance.now(): milliseconds since start, monotonic.
/// ```
use std::time::Instant;

/// Parts of the processor's work for a frame that are timed on their own.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Part {
    /// The steps of the game itself.
    Rules,
    /// Getting the land ready for the graphics card.
    Land,
    /// Its shadows.
    Shadows,
    /// Working out what is to be seen.
    Picture,
}
/// What:
///     `PARTS` gives each `Part` its name in the end report,
///     in the same order as the variants:
///     the rules,
///     the land's map,
///     its shadows and the picture.
/// Why:
///     The report lists the time of every part and needs a name for each slot.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const PARTS = ["the rules", "the land's map", "its shadows", "the picture"];
/// ```
pub(super) const PARTS: [&str; 4] = ["the rules", "the land's map", "its shadows", "the picture"];
/// What:
///     `SPENT` holds the nanoseconds added to each part since the report last read and cleared it,
///     one atomic counter per part.
/// Why:
///     A part is timed on whichever thread runs it,
///     and the numbers are read at the start of each frame to fill in the frame's part times.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const SPENT = PARTS.map(() => ({ value: 0n }));
/// ```
pub(super) static SPENT: [AtomicU64; PARTS.len()] = [const { AtomicU64::new(0) }; PARTS.len()];

/// Time from here to the end of its life counts for a part.
pub struct Span(/** Which part of the processor's work is being timed. */Part, /** When that part began. */Instant);
/// What:
///     `span` starts timing a part and returns a `Span` that holds the part and the moment it began.
/// Why:
///     The caller keeps the span in a local variable for as long as the part runs,
///     and Rust drops it at the end of its scope,
///     which adds the time to the part's counter.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function span(p: Part): Span {
///   return new Span(p, performance.now());
/// }
/// ```
pub fn span(p: Part) -> Span {
    return Span(p, Instant::now())
}
/// What:
///     `impl Drop for Span` runs when a `Span` goes out of scope and adds the time since it began,
///     in nanoseconds,
///     to that part's counter.
/// Why:
///     Timing by scope means the measurement cannot be forgotten and covers early returns too.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // TypeScript has no automatic drop; you would call span.end() in a finally block.
/// ```
impl Drop for Span {
    /// What:
    ///     `drop` reads the elapsed nanoseconds and adds them to `SPENT` for this span's part with a relaxed atomic add.
    /// Why:
    ///     Every part of the picture is timed by letting its span fall out of scope.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// SPENT[this.part] += BigInt(Math.round(performance.now() - this.start) * 1e6);
    /// ```
    fn drop(&mut self) {
        SPENT[self.0 as usize].fetch_add(self.1.elapsed().as_nanos() as u64, Relaxed);
    }
}

/// Milliseconds that went into a part since this was asked last.
/// For measuring without a window.
pub fn spent(p: Part) -> f32 {
    return SPENT[p as usize].swap(0, Relaxed) as f32 / 1e6
}

/// What the graphics card does for a frame,
/// one after the other.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Stage {
    /// Drawing the land's height map.
    Land,
    /// Blending the land's map with the picture.
    Blend,
    /// Drawing the planes,
    /// shots and smoke.
    Things,
    /// Adding the glow of bright things.
    Glow,
    /// The last touches and showing the picture on the screen.
    Finish,
    /// The card waits until the desktop lets go of the picture that comes next.
    /// No work,
    /// so it is no part of the sum.
    Held,
}
/// What:
///     `STAGES` gives each stage its name in the end report,
///     in the same order as the variants before `Held`:
///     land,
///     blending the land,
///     planes,
///     shots and smoke,
///     glow,
///     last touches and display.
/// Why:
///     The report lists the card's time by stage and needs a name for each slot.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const STAGES = ["land", "blending the land", "planes, shots and smoke", "glow", "last touches and display"];
/// ```
pub(super) const STAGES: [&str; 5] = ["land", "blending the land", "planes, shots and smoke", "glow", "last touches and display"];

/// Where the time between two pictures goes on the thread that draws,
/// one after the other.
/// Nothing is left out.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Leg {
    /// Writing down what the card is to do.
    Orders,
    /// Giving that to the card's driver.
    Driver,
    /// Giving the finished picture to the screen.
    Show,
    /// Waiting for the game to be done with its half.
    Game,
    /// Taking over what the game has worked out.
    Hand,
    /// Waiting for a picture to draw on.
    /// The desktop gives them back when it has shown them,
    /// and the card
    /// has to be done with them too.
    Free,
}
/// What:
///     `LEGS` gives each leg of the drawing thread its name in the end report,
///     in the same order as the variants:
///     orders for the card,
///     the card's driver,
///     giving the picture to the screen,
///     waiting for the game,
///     taking over from the game,
///     waiting for a free picture.
/// Why:
///     The report says where the usual time between two pictures goes,
///     and needs a name for each leg.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const LEGS = ["orders for the card", "the card's driver", "giving the picture to the screen", "waiting for the game", "taking over from the game", "waiting for a free picture"];
/// ```
pub(super) const LEGS: [&str; 6] = ["orders for the card", "the card's driver", "giving the picture to the screen", "waiting for the game", "taking over from the game", "waiting for a free picture"];

/// One frame.
/// All times in milliseconds.
#[derive(Clone, Copy, Default, Debug)]
pub struct Frame {
    /// The number of this frame since the game began,
    /// counting up by one and wrapping around after the largest number.
    pub n: u32,
    /// Since the frame before.
    pub gap: f32,
    /// The processor's two halves,
    /// which work at the same time:
    /// the game,
    /// and the orders for the graphics card.
    pub game: f32,
    /// The time the drawing thread spent writing and handing the card its orders.
    pub orders: f32,
    /// The time each part of `PARTS` took on the game's half of the frame.
    pub(super) parts: [f32; PARTS.len()],
    /// The gap,
    /// by what the drawing thread did in it.
    pub(super) legs: [f32; LEGS.len()],
    /// Between the last frame's half of the game and this one:
    /// the window's own events.
    pub(super) window: f32,
    /// The longest that a thread which only sleeps got no turn in the gap.
    /// Then the whole computer stood still.
    pub(super) still: f32,
    /// When the card was given its orders,
    /// and when it says that it began.
    /// The two clocks have nothing in common.
    pub(super) asked: f64,
    /// When the card says it began the frame,
    /// on the card's own clock.
    pub(super) began: f64,
    /// The graphics card,
    /// by stage,
    /// once it has told.
    pub(super) stages: [f32; STAGES.len() + 1],
    /// The card has told its stage times for this frame.
    pub known: bool,
    /// The valley is on the screen and moves,
    /// with the window in front.
    pub moves: bool,
    /// The same in flight.
    pub flies: bool,
    /// Which way of drawing was being tried,
    /// when several are compared.
    pub(super) way: u8,
}
/// What:
///     `impl Frame` reads one frame's numbers:
///     the slower of the processor's two halves,
///     the card's whole time and the time of one stage.
/// Why:
///     The report and the automatic settings compare frames by these three sums.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// namespace Frame {
///   export function processor(f: Frame): number;
///   export function card(f: Frame): number;
///   export function stage(f: Frame, s: Stage): number;
/// }
/// ```
impl Frame {
    /// What:
    ///     `processor` returns the larger of the game's time and the drawing thread's orders time.
    /// Why:
    ///     The two halves of the processor's work run at the same time,
    ///     so the frame is only as fast as the slower one.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// return Math.max(this.game, this.orders);
    /// ```
    pub fn processor(&self) -> f32 {
        return self.game.max(self.orders)
    }
    /// What:
    ///     `card` returns the sum of the graphics card's stage times for this frame,
    ///     leaving out the wait for the desktop.
    /// Why:
    ///     The frame's cost on the card is the work of its stages together.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// return this.stages.slice(0, STAGES.length).reduce((a, b) => a + b, 0);
    /// ```
    pub fn card(&self) -> f32 {
        return self.stages[..STAGES.len()].iter().sum()
    }
    /// What:
    ///     `stage` returns the time the card spent in stage `s` of this frame.
    /// Why:
    ///     The end report names the time of each stage separately.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// return this.stages[s];
    /// ```
    pub fn stage(&self, s: Stage) -> f32 {
        return self.stages[s as usize]
    }
}
/// The value that this share of a list stays below.
pub fn below(list: &mut [f32], share: f32) -> f32 {
    if list.is_empty() {
        return 0.0;
    }
    let i = ((list.len() - 1) as f32 * share).round() as usize;
    return *list.select_nth_unstable_by(i, f32::total_cmp).1
}
