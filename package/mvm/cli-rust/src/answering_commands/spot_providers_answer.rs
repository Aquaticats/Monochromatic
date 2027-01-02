//! What:
//!     Prints `mvm spot-providers` from the spot-machine log without starting Node.
//! Why:
//!     The command is the first record file the Rust program reads,
//!     and it must print today's lines and exit with today's status.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // package/mvm/cli/src/spot-providers-command.ts and backend/run-report/spot-provider-summaries.ts
//! ```

/// Import the sorted map that groups lines by provider.
/// What:
///     `BTreeMap` keeps its keys sorted and removes duplicates;
/// its sibling `HashMap` has no order.
///     `String` owns one provider word and its sibling `&str` would borrow until the summary ends.
/// Why:
///     Today's summary sorts provider names before printing their lines.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: Map and Array.prototype.toSorted
/// ```
use std::collections::BTreeMap;

/// Import the borrowed and owned path types.
/// What:
///     `Path` borrows the log folder and `PathBuf` owns the one the environment names.
///     Their sibling `String` cannot join path segments.
/// Why:
///     The log folder is resolved once and passed to the reader.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { join } from 'node:path';
/// ```
use std::path::{
    Path,
    PathBuf,
};

/// Import the wall clock.
/// What:
///     `SystemTime` is the system clock's moment and `UNIX_EPOCH` is its zero point.
///     Their sibling `Instant` measures spans and cannot say the date.
/// Why:
///     A summary judged with no test clock uses the current moment.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: Date.now()
/// ```
use std::time::{
    SystemTime,
    UNIX_EPOCH,
};

/// Import who asked for a command.
/// What:
///     `WhoAsked` holds the caller's environment.
///     Its sibling is this process's own value for providers not moved yet.
/// Why:
///     The log folder and test clock come from the caller's environment rather than this process's.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // package/who-asked-for-a-command/core-rust/src/lib.rs
/// ```
use monochromatic_who_asked_for_a_command::WhoAsked;

/// Import the log reader and its constants.
/// What:
///     `ends_in_folder`,
/// `newest_end_of` and `format_iso_millis` read the lines and write the window's end,
///     `spot_machine_log_dir_for` names the folder,
///     and `SpotMachineEnd` is one valid line.
///     Their siblings are today's summary formatter and the TypeScript writer that stays.
/// Why:
///     This command reads the same records as later commands through the shared module.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { readEndsFrom, newestEndOf, spotMachineLogDir } from './spot-machine-log.ts';
/// import { spotProviderSummaries } from './spot-provider-summaries.ts';
/// ```
use crate::files_and_records_of_this_computer::spot_machine_log::{
    SPOT_PROVIDER_NAUGHTY_WINDOW_MS,
    SpotMachineEnd,
    ends_in_folder,
    format_iso_millis,
    newest_end_of,
    spot_machine_log_dir_for,
};

/// Environment variable fixing the moment a test judges the log at,
/// in milliseconds since 1970.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const TEST_CLOCK_MS_ENV = 'MVM_TEST_CLOCK_MS';
/// ```
const TEST_CLOCK_MS_ENV: &str = "MVM_TEST_CLOCK_MS";

/// Milliseconds in one day,
/// the span the "last day" counts cover.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const MS_PER_DAY = 86_400_000;
/// ```
const DAY_MS: i64 = 86_400_000;

/// One provider's verdict and end counts.
/// What:
///     `SpotProviderSummary` holds the provider word,
///     whether it is naughty,
///     its kept and taken-away counts over the last day and all lines,
///     and its newest taken-away moment with the window's end when it is naughty.
///     Its sibling is no summary at all when the log holds no valid line.
/// Why:
///     `answer` prints one line from these fields,
/// as today's summary object does.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type SpotProviderSummary = { provider: string; naughty: boolean; keptLastDay: number; ... };
/// ```
struct SpotProviderSummary {
    /// The provider word the log lines name.
    provider: String,
    /// Whether the newest end was a taken-away one inside the window.
    naughty: bool,
    /// Kept ends not older than a day.
    kept_last_day: usize,
    /// Taken-away ends not older than a day.
    taken_away_last_day: usize,
    /// Every kept end.
    kept_total: usize,
    /// Every taken-away end.
    taken_away_total: usize,
    /// The newest taken-away line's original moment text,
    /// absent when no line took a machine away.
    last_taken_away_at: Option<String>,
    /// The window's end in ISO text when the provider is naughty.
    naughty_until: Option<String>,
}

/// Answer every line `mvm spot-providers` prints,
/// newline terminated.
/// What:
///     `pub(crate) fn answer(who: &WhoAsked) -> String` judges the log of who asked at the clock and prints one line per provider,
///     or the empty-log sentence.
///     Its sibling is `spot_provider_summaries`,
/// which builds the fields.
/// Why:
///     `main` writes this text on standard output and exits zero.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function printSpotProviders(): Promise<void> { ... console.log(...) }
/// ```
pub(crate) fn answer(who: &WhoAsked) -> String {
    // What: the instant every age is judged at, fixed by the caller's test clock when one is set.
    // Why:  both programs can then be compared at one moment.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const now = clockMs();
    // ```
    let now: i64 = clock_ms(who);
    // What: `spot_machine_log_dir_for(who)` names the folder both files live in for this caller.
    // Why:  the caller's environment override applies to every read.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const dir = spotMachineLogDir();
    // ```
    let dir: PathBuf = spot_machine_log_dir_for(who);
    let summaries: Vec<SpotProviderSummary> = spot_provider_summaries(now, dir.as_path());
    // What: `String::new()` starts the owned standard output text.
    // Why:  every printed line is appended before `main` writes it once.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // let stdout = '';
    // ```
    let mut stdout: String = String::new();
    if summaries.is_empty() {
        stdout.push_str("no spot provider is in the spot-machine log yet\n");
        return stdout;
    }
    for summary in summaries {
        // What: the part after the counts, naming the last taken-away moment and any naughty window.
        // Why:  today's line prints one of three sentences there.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const lastTakenAway = summary.lastTakenAwayAt === undefined
        //   ? 'no machine taken away'
        //   : `last taken away ${summary.lastTakenAwayAt}${summary.naughty ? `, naughty until ${...}` : ''}`;
        // ```
        let last_taken_away: String = match summary.last_taken_away_at.as_deref() {
            // No taken-away line means no such moment.
            None => String::from("no machine taken away"),
            // A taken-away line prints its moment, and the window's end when it is naughty.
            Some(at) => match summary.naughty_until.as_deref() {
                // Naughty prints the window's end.
                Some(until) => format!("last taken away {at}, naughty until {until}"),
                // Good prints only the moment.
                None => format!("last taken away {at}"),
            },
        };
        // What: the verdict word is `naughty` or `good`.
        // Why:  it decides the printed line as it does today.
        //
        // In TS you'd write (pseudocode):
        // const verdict = summary.naughty ? 'naughty' : 'good';
        let verdict: &str = if summary.naughty { "naughty" } else { "good" };
        stdout.push_str(
            format!(
                "{}: {verdict}; last day {} kept, {} taken away; all lines {} kept, {} taken away; {last_taken_away}\n",
                summary.provider,
                summary.kept_last_day,
                summary.taken_away_last_day,
                summary.kept_total,
                summary.taken_away_total,
            )
            .as_str(),
        );
    }
    return stdout;
}

/// Build one summary for every provider the log names,
/// sorted by provider.
/// What:
///     `fn spot_provider_summaries(now: i64, dir: &Path) -> Vec<SpotProviderSummary>` groups the valid lines,
///     counts kept and taken-away ends over the last day and all lines,
///     and judges each provider naughty from its newest line.
///     Its sibling `answer` prints the summaries.
/// Why:
///     These are the same verdicts and counts today's `spotProviderSummaries` builds.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function spotProviderSummaries({ at, dir }): SpotProviderSummary[] { ... }
/// ```
fn spot_provider_summaries(
    now: i64,
    dir: &Path,
) -> Vec<SpotProviderSummary> {
    let ends: Vec<SpotMachineEnd> = ends_in_folder(dir);
    // What: `BTreeMap::new()` starts the empty map of provider words to their lines.
    // Why:  the map keeps provider names sorted for printing.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const byProvider = new Map<string, SpotMachineEnd[]>();
    // ```
    let mut by_provider: BTreeMap<String, Vec<SpotMachineEnd>> = BTreeMap::new();
    for end in ends {
        // What: `.entry(...).or_default().push(end)` adds this line to its provider's list.
        // Why:  every line of one provider is counted together.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // byProvider.set(end.provider, [...(byProvider.get(end.provider) ?? []), end]);
        // ```
        by_provider
            .entry(end.provider.clone())
            .or_default()
            .push(end);
    }
    // What: `Vec::new()` starts the summaries in sorted provider order.
    // Why:  one summary is pushed for each provider map entry.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const summaries: SpotProviderSummary[] = [];
    // ```
    let mut summaries: Vec<SpotProviderSummary> = Vec::new();
    for (provider, provider_ends) in by_provider {
        // What: `newest_end_of` finds the newest line of this provider among its lines.
        // Why:  the verdict rests on that line, and the provider always has one here.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const newest = newestEndOf({ ends: providerEnds, provider });
        // ```
        let Some(newest) = newest_end_of(provider_ends.as_slice(), provider.as_str()) else {
            continue;
        };
        let mut kept_last_day: usize = 0;
        let mut taken_away_last_day: usize = 0;
        let mut kept_total: usize = 0;
        let mut taken_away_total: usize = 0;
        // What: `None` starts as "no taken-away line seen yet".
        // Why:  the newest taken-away moment is kept separately from the newest line overall.
        //
        // In TS you'd write (pseudocode):
        // let newestTakenAway: SpotMachineEnd | undefined;
        let mut newest_taken_away: Option<&SpotMachineEnd> = None;
        for end in provider_ends.as_slice() {
            // What: the line's age in milliseconds, negative for a future moment.
            // Why:  only ages from zero to a day count in the last day.
            //
            // In TS you'd write (pseudocode):
            // const ageMs = now - end.endedAtMs;
            let age_ms: i64 = now.saturating_sub(end.ended_at_ms);
            let in_last_day: bool = (0..DAY_MS).contains(&age_ms);
            if end.taken_away {
                taken_away_total += 1;
                if in_last_day {
                    taken_away_last_day += 1;
                }
                let is_newer: bool = match newest_taken_away {
                    // No line yet means this one becomes the newest taken-away line.
                    None => true,
                    // `Some(best)` compares the moments; a tie keeps the later line.
                    Some(best) => end.ended_at_ms >= best.ended_at_ms,
                };
                if is_newer {
                    newest_taken_away = Some(end);
                }
            } else {
                kept_total += 1;
                if in_last_day {
                    kept_last_day += 1;
                }
            }
        }
        let newest_age_ms: i64 = now.saturating_sub(newest.ended_at_ms);
        let naughty: bool =
            newest.taken_away && (0..SPOT_PROVIDER_NAUGHTY_WINDOW_MS).contains(&newest_age_ms);
        let last_taken_away_at: Option<String> = newest_taken_away.map(ended_at_clone);
        let naughty_until: Option<String> = if naughty {
            newest_taken_away.map(naughty_until_of)
        } else {
            None
        };
        summaries.push(SpotProviderSummary {
            provider,
            naughty,
            kept_last_day,
            taken_away_last_day,
            kept_total,
            taken_away_total,
            last_taken_away_at,
            naughty_until,
        });
    }
    return summaries;
}

/// Read the moment every age is judged at.
/// What:
///     `fn clock_ms(who: &WhoAsked) -> i64` reads `MVM_TEST_CLOCK_MS` from who asked when it holds a whole number,
///     else the system clock's milliseconds since 1970.
///     Its sibling `system_clock_ms` reads the wall clock alone.
/// Why:
///     A test fixes one moment for both programs,
/// and a real call still reads now.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function clockMs(): number {
///   const fixed = process.env.MVM_TEST_CLOCK_MS;
///   return fixed === undefined || fixed === '' ? Date.now() : Number(fixed);
/// }
/// ```
fn clock_ms(who: &WhoAsked) -> i64 {
    if let Some(value) = who.environment_variable(TEST_CLOCK_MS_ENV)
        && !value.is_empty()
        && let Some(text) = value.to_str()
        && let Ok(fixed) = text.parse::<i64>()
    {
        return fixed;
    }
    return system_clock_ms();
}

/// Read the wall clock as milliseconds since 1970.
/// What:
///     `fn system_clock_ms() -> i64` subtracts `UNIX_EPOCH` from `SystemTime::now()`,
///     answering negative milliseconds for a moment before it.
///     Its sibling `clock_ms` adds the test override.
/// Why:
///     An unset test clock judges the log at the real current moment.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function systemClockMs(): number { return Date.now(); }
/// ```
fn system_clock_ms() -> i64 {
    match SystemTime::now().duration_since(UNIX_EPOCH) {
        // `Ok(span)` is the time since 1970; its whole milliseconds become the count.
        Ok(span) => return i64::try_from(span.as_millis()).unwrap_or(i64::MAX),
        // Before 1970 the span is how far before, answered as a negative count.
        Err(error) => {
            return -i64::try_from(error.duration().as_millis()).unwrap_or(i64::MAX);
        }
    }
}

/// Copy one end line's original moment text for the summary.
fn ended_at_clone(end: &SpotMachineEnd) -> String {
    return end.ended_at.clone();
}

/// Print one end line's naughty-window end in ISO text.
fn naughty_until_of(end: &SpotMachineEnd) -> String {
    return format_iso_millis(end.ended_at_ms + SPOT_PROVIDER_NAUGHTY_WINDOW_MS);
}
