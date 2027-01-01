//! What:
//! Knows whether fish still has a result to draw and how long to wait before asking it again.
//! Why:
//! fish drops a repaint that is asked for while it is repainting,
//! so the last result of a prompt could stay off the screen until the next prompt
//! ([what fish does](../../../../../doc/troubleshooting/fish-drops-a-repaint-asked-for-during-a-repaint.md)).
//! The hook reports how many results each drawing found,
//! and the worker sends its signal again until that covers every result fish was told about.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // asking_fish_to_draw_until_every_result_is_shown.ts
//! class ResultsFishHasToDraw {
//!   aResultWasWritten(fishWasAsked: boolean): void;
//!   aResultWasDrawn(): void;
//!   pauseBeforeAskingAgain(): number | undefined;
//!   fishWasAskedAgain(): void;
//! }
//! ```

/// Import the span of time type.
/// What:
/// `Duration` is a span of time (siblings:
/// `u64` milliseconds,
/// `Instant`,
/// a moment).
/// Why:
/// The main loop waits this long for its next event before it asks again.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // A span is a plain number of milliseconds.
/// ```
use std::time::Duration;

/// Import the flag two threads can use at once.
/// What:
/// `AtomicBool` is a true or false value one thread may change while another reads it,
/// and `Ordering::Relaxed` asks only that it is read whole.
/// Why:
/// The reader of the shell's pipe sets it when the prompt ended,
/// and no signal may be sent after that.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Flag = { value: boolean };
/// ```
#[cfg(unix)]
use std::sync::atomic::{
    AtomicBool,
    Ordering,
};

/// Import what sends a signal.
/// What:
/// `Pid` is a process number,
/// `Signal` names the signal and `kill_process` delivers it.
/// Why:
/// fish's hook draws the prompt again on `SIGUSR1`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: process.kill(pid, 'SIGUSR1')
/// ```
#[cfg(unix)]
use rustix::process::{
    Pid,
    Signal,
    kill_process,
};

/// What:
/// The first pause before fish is asked again.
/// Why:
/// A drawing took fish about 20 ms on the owner's machine on 2026-12-23,
/// so an answer that is only on its way arrives before this pause is over.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const FIRST_PAUSE = 60;
/// ```
pub const FIRST_PAUSE: Duration = Duration::from_millis(60);

/// What:
/// The results of one prompt that fish was told about and those it has drawn.
/// Why:
/// The worker's main loop is the only one that writes results and hears of drawings,
/// so one plain value there is enough.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type ResultsFishHasToDraw = { written: number; writtenWhenLastAsked: number; drawn: number; pause: number };
/// ```
#[derive(Debug)]
pub struct ResultsFishHasToDraw {
    /// How many result files the prompt's folder holds.
    written: usize,
    /// How many it held when a result last changed what is shown.
    written_when_last_asked: usize,
    /// How many of them fish has found when it drew.
    drawn: usize,
    /// The next pause before fish is asked again.
    pause: Duration,
}

/// What:
/// The state of a prompt that has no result yet.
/// Why:
/// `Default` is the usual name for a type's starting value.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function startingValue(): ResultsFishHasToDraw { return { written: 0, writtenWhenLastAsked: 0, drawn: 0, pause: FIRST_PAUSE }; }
/// ```
impl Default for ResultsFishHasToDraw {
    /// Starts with nothing written,
    /// nothing drawn and the first pause.
    fn default() -> ResultsFishHasToDraw {
        return ResultsFishHasToDraw {
            written: 0,
            written_when_last_asked: 0,
            drawn: 0,
            pause: FIRST_PAUSE,
        };
    }
}

/// What:
/// What happens to one prompt's results,
/// and the pause that follows from it.
/// Why:
/// The main loop reports each event here and asks one question.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class ResultsFishHasToDraw { /* ... */ }
/// ```
impl ResultsFishHasToDraw {
    /// What:
    /// Notes that one result file was written.
    /// `fish_was_asked` is true when fish was sent the signal for it.
    /// Why:
    /// An empty result that changes nothing on the screen is a file too,
    /// and the hook counts files,
    /// but nobody has to draw because of it.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// aResultWasWritten(fishWasAsked: boolean): void {
    ///   this.written += 1;
    ///   if (fishWasAsked) { this.writtenWhenLastAsked = this.written; this.pause = FIRST_PAUSE; }
    /// }
    /// ```
    pub fn a_result_was_written(
        &mut self,
        fish_was_asked: bool,
    ) {
        self.written += 1;
        if fish_was_asked {
            self.written_when_last_asked = self.written;
            self.pause = FIRST_PAUSE;
        }
    }

    /// What:
    /// Notes that fish found one more result file when it drew.
    /// Why:
    /// The hook writes one byte for each file a drawing found that no earlier one had.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// aResultWasDrawn(): void { this.drawn += 1; }
    /// ```
    pub fn a_result_was_drawn(&mut self) {
        self.drawn += 1;
    }

    /// What:
    /// Gives the pause after which fish is to be asked again,
    /// or `None` when it has drawn every result it was asked for.
    /// `Option` is a value or none (sibling:
    /// `Result`,
    /// which would name an error).
    /// Why:
    /// `None` lets the main loop sleep until something happens.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// pauseBeforeAskingAgain(): number | undefined { return this.drawn >= this.writtenWhenLastAsked ? undefined : this.pause; }
    /// ```
    pub fn pause_before_asking_again(&self) -> Option<Duration> {
        if self.drawn >= self.written_when_last_asked {
            return None;
        }
        return Some(self.pause);
    }

    /// What:
    /// Notes that fish was asked again and doubles the next pause.
    /// Why:
    /// fish does not draw while a question of `before-enter` is up,
    /// which may take a person minutes.
    /// With doubled pauses an hour of that costs fewer than twenty signals,
    /// and no number of tries has to be chosen after which a result is given up.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// fishWasAskedAgain(): void { this.pause *= 2; }
    /// ```
    pub fn fish_was_asked_again(&mut self) {
        // `saturating_mul(2)` doubles the span and stops at the longest one instead of failing.
        self.pause = self.pause.saturating_mul(2);
    }
}

/// What:
/// Sends fish the signal its hook draws the prompt for,
/// unless the prompt has ended.
/// `fish` is fish's process number,
/// copied;
/// `prompt_has_ended` is the flag the liveness reader sets,
/// borrowed.
/// Why:
/// A result is announced once when it is written and again while fish has not drawn it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function askFishToDraw(fish: number, promptHasEnded: { value: boolean }): void {
///   if (!promptHasEnded.value) { try { process.kill(fish, 'SIGUSR1'); } catch {} }
/// }
/// ```
#[cfg(unix)]
pub(super) fn ask_fish_to_draw(
    fish: Pid,
    prompt_has_ended: &AtomicBool,
) {
    // `load(Ordering::Relaxed)` reads whether the liveness reader has seen the end.
    if !prompt_has_ended.load(Ordering::Relaxed) {
        // `kill_process(fish, Signal::USR1)` delivers the signal;
        // `_signal_result` keeps the outcome unread because a shell that just ended needs no drawing.
        let _signal_result: Result<(), rustix::io::Errno> = kill_process(fish, Signal::USR1);
    }
}
