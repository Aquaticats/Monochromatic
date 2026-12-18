//! What:
//!  The pause before each new try of a push the service stopped or that failed:
//!  the variable that sets the first pause,
//!  and the pause that doubles with every try.
//! Why:
//!  A push stopped by the stall window,
//!  by the network,
//!  by an LFS server error or by a reference lock passes by itself,
//!  so the service tries again with pauses that grow,
//!  and a host that is offline for an hour is not asked every few seconds.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const pause = Math.min(first * 2 ** (attempt - 1), LONGEST);
//! ```

/// Import the positive-seconds reading the variable is read with.
use monochromatic_starting_and_watching_programs::watching_a_started_program_until_it_stops_making_progress::wait_notice_clock::positive_seconds;
/// Import the measured duration the pauses are counted in.
use std::time::Duration;

/// Environment variable that sets,
/// in whole seconds,
/// the pause before the first new try of a stopped push.
pub const RETRY_VARIABLE: &str = "CLI_GIT_PUSH_RETRY_SECONDS";

/// The pause before the first new try when nothing configures it.
pub const FIRST_PAUSE: Duration = Duration::from_secs(10);

/// The longest pause between two tries:
/// a push that keeps failing is tried about this often for as long as it fails.
pub const LONGEST_PAUSE: Duration = Duration::from_secs(10 * 60);

/// What:
///  The first pause for a value of the variable.
/// Why:
///   A missing,
/// zero or malformed value falls back to the default,
/// never to a tight loop.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// positiveSeconds(value) ?? FIRST_PAUSE_MS
/// ```
pub fn first_pause_from(value: Option<&std::ffi::OsStr>) -> Duration {
    let Some(text) = value else {
        return FIRST_PAUSE;
    };
    return positive_seconds(RETRY_VARIABLE, text)
        .unwrap_or(FIRST_PAUSE)
        .min(LONGEST_PAUSE);
}

/// What:
///  The pause before try number `attempt` (the first new try is number one):
/// the first pause,
/// doubled each time,
/// never past the longest.
/// Why:
///   Short pauses mend a stall quickly;
/// longer ones keep a host that is offline for an hour from being asked every few seconds.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// Math.min(first * 2 ** (attempt - 1), LONGEST)
/// ```
pub fn pause_before(
    attempt: u32,
    first: Duration,
) -> Duration {
    let doublings: u32 = attempt.saturating_sub(1).min(30);
    return first.saturating_mul(1_u32 << doublings).min(LONGEST_PAUSE);
}

/// What:
///  The pause before the next try of a push:
///  the usual growing pause,
///  shortened to at most sixteen seconds when Git lost its connection before data moved.
/// Why:
///  A connection refused or reset clears in seconds to minutes (2026-12-18:
///  refused from 14:49 to 15:05),
///  so the service's doubling schedule reached 80 seconds between tries while the wrapper's connection schedule
///  waits at most sixteen.
///  Every other cause keeps the configured schedule unchanged.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function waitAfterALostConnection(attempt: number, first: number, lost: boolean): number {
///   const usual = pauseBefore(attempt, first);
///   if (!lost) return usual;
///   return Math.min(usual, Math.min(first * 2 ** (attempt - 1), 16000));
/// }
/// ```
pub(crate) fn wait_after_a_lost_connection(
    attempt: u32,
    first: Duration,
    lost: bool,
) -> Duration {
    // What: `usual` is the configured doubling schedule.
    // Why:  A failure that is not a lost connection keeps the schedule it has always had.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const usual = pauseBefore(attempt, first);
    // ```
    let usual: Duration = pause_before(attempt, first);
    if !lost {
        return usual;
    }
    // What: `connection_retry_wait` is the wrapper's own connection schedule, capped at sixteen seconds.
    // Why:  The service retries a refused or reset connection after seconds rather than the 80 seconds the usual schedule reaches.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const shorter = connectionRetryWait(attempt);
    // ```
    let shorter: Duration = crate::running_the_real_git_program::running_a_git_command_reading_its_answers_and_naming_git_processes::a_connection_git_lost_before_data_moved::connection_retry_wait(attempt);
    // What: `min` takes the shorter wait while never exceeding a first pause the user configured below it.
    // Why:  A configured short pause still bounds every retry.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return usual.min(shorter);
    // ```
    return usual.min(shorter);
}
