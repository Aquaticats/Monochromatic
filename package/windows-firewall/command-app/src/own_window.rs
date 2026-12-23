//! What:
//!     Whether `wfwc` waits for Enter before a window of its own closes.
//! Why:
//!     Started by a double click or from the Run box,
//!     Windows opens a window for `wfwc` alone and closes it when `wfwc` ends,
//!     and the person never reads the last sentence.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! export function waitsBeforeItsWindowCloses(args: string[]): boolean
//! ```

/// What:
///     `YES_WORD` is the option that answers every question with yes.
/// Why:
///     Whoever gives it wants no questions,
///     and mostly it is a script with nobody there to press Enter.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const YES_WORD = '--yes';
/// ```
const YES_WORD: &str = "--yes";

/// What:
///     `waits_before_its_window_closes` says whether this start may wait for Enter at its end.
///     `args` begins with the name of the program.
/// Why:
///     A script that gave `--yes` would wait for ever.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function waitsBeforeItsWindowCloses(args: string[]): boolean { return !args.slice(1).includes('--yes'); }
/// ```
pub fn waits_before_its_window_closes(args: &[String]) -> bool {
    // `skip(1)` leaves out the name of the program; `any` is `Array.prototype.some`.
    return !args.iter().skip(1).any(|word| return word == YES_WORD);
}

/// What:
///     `mod tests` declares the tests of this file.
/// Why:
///     Which starts wait is decided by words alone,
///     so it is tested without Windows.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // `own_window_tests.ts` beside `own_window.ts`.
/// ```
#[cfg(test)]
#[path = "own_window_tests.rs"]
mod tests;
