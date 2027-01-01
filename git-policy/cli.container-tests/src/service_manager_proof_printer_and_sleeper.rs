//! What:
//!  The two outlets a proof run has besides its commands:
//!  where it prints and how it waits,
//!  each with the one that uses the real terminal and clock.
//! Why:
//!  A test records what was printed and waited for,
//!  and reads that apart from the context that owns the run.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! export { ProofPrinter, StandardPrinter, ProofSleeper, SystemSleeper };
//! ```

/// Import the span of time a sleeper waits.
///
/// What:
///     `Duration` is a span of time;
///     its sibling `Instant` is a point on the monotonic clock.
/// Why:
///     a retry pause is stated as a duration.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// await new Promise((resolve) => setTimeout(resolve, milliseconds));
/// ```
use std::time::Duration;

/// What:
///  `ProofPrinter` receives the proof's printed report and diagnostic lines.
/// Why:
///  Binary runs print to the terminal and tests capture the exact lines.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type ProofPrinter = { line(text: string): void; error(text: string): void };
/// ```
pub trait ProofPrinter {
    /// Print one ordinary report line.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// console.log(text);
    /// ```
    fn line(
        &mut self,
        text: &str,
    );
    /// Print one diagnostic error line.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// console.error(text);
    /// ```
    fn error(
        &mut self,
        text: &str,
    );
}

/// What:
///  `StandardPrinter` writes report lines to standard output and errors to standard error.
/// Why:
///  The runnable proof commands keep the TypeScript console contract.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// console.log(text); console.error(text);
/// ```
#[derive(Clone, Copy, Debug, Default)]
pub struct StandardPrinter;

/// What:
///  `impl ProofPrinter for StandardPrinter` makes the terminal printer usable behind the trait object.
/// Why:
///  the context takes a `Box<dyn ProofPrinter>`,
///  terminal writer in production and recorder in tests.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class StandardPrinter implements ProofPrinter { ... }
/// ```
impl ProofPrinter for StandardPrinter {
    /// Print to standard output.
    fn line(
        &mut self,
        text: &str,
    ) {
        println!("{text}");
    }

    /// Print to standard error.
    fn error(
        &mut self,
        text: &str,
    ) {
        eprintln!("{text}");
    }
}

/// What:
///  `ProofSleeper` waits between bounded attempts and desktop reads.
/// Why:
///  Tests inject a recorder so a retry or planted-reload wait runs without spending wall time or adding host load.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type ProofSleeper = { sleep(milliseconds: number): Promise<void> };
/// ```
pub trait ProofSleeper {
    /// Wait for one duration.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// await new Promise((resolve) => setTimeout(resolve, milliseconds));
    /// ```
    fn sleep(
        &mut self,
        duration: Duration,
    );
}

/// What:
///  `SystemSleeper` waits with the host thread sleep.
/// Why:
///  Production keeps the TypeScript pause durations between retries.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// await new Promise((resolve) => setTimeout(resolve, milliseconds));
/// ```
#[derive(Clone, Copy, Debug, Default)]
pub struct SystemSleeper;

/// What:
///  `impl ProofSleeper for SystemSleeper` makes the host thread sleep usable behind the trait object.
/// Why:
///  the context takes a `Box<dyn ProofSleeper>`,
///  host sleep in production and a recorder in tests.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class SystemSleeper implements ProofSleeper { ... }
/// ```
impl ProofSleeper for SystemSleeper {
    /// Sleep the requested duration.
    fn sleep(
        &mut self,
        duration: Duration,
    ) {
        std::thread::sleep(duration);
    }
}
