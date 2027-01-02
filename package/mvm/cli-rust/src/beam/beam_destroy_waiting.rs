//! What:
//!     Reads Beam's machine listing in a loop until two reads in a row find the machine gone,
//!     and builds today's timeout sentence when the bound passes.
//! Why:
//!     A destroy returns only once Beam's listing lets its machine go,
//!     and a failed or incomplete read resets the count and is quoted in the refusal.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // package/mvm/cli/src/backend/beam/machine-presence.ts: readListing and waitUntilBeamGone
//! ```

/// Import JavaScript's own whitespace trim.
/// What:
///     `trim_javascript` removes the whitespace `String.prototype.trim` removes from both ends.
///     Its sibling `str::trim` follows Unicode White_Space and differs at U+FEFF and U+0085.
/// Why:
///     Today's poll override is read after JavaScript trimmed it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// Number(process.env.MVM_BEAM_DESTROY_POLL_MS ?? '');
/// ```
use monochromatic_javascript_text::trim_javascript;

/// Import the Beam runner helpers shared with the listing and destroy commands.
/// What:
///     `run_with` runs one Beam call with a chosen deadline,
///     `BeamCommand` carries the executable and leading words,
///     and `list_timeout_ms()` is today's listing bound.
///     Their sibling is the delete deadline this module never reads.
/// Why:
///     Every poll of the gone wait is one `beam vm list` call with today's words and deadline.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { runBeam } from './backend/beam/runner.ts';
/// ```
use crate::beam::beam_list_command::{
    BeamCommand,
    list_timeout_ms,
    run_with,
};

/// Import one Beam call's streams and status.
/// What:
///     `ProgramAnswer` carries a call's exit status,
/// streams and deadline flag.
///     Its sibling is the machine list this module reads from it.
/// Why:
///     Each poll parses one Beam answer into the machines it lists.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { BeamAnswer } from './backend/beam-command-runner.ts';
/// ```
use crate::starting_programs_and_ssh::running_a_program_with_a_deadline::ProgramAnswer;

/// Import the machine listing reader shared with the listing command.
/// What:
///     `machines_from_list_answer` parses a machine listing answer into readable owned rows,
///     `ListFailure` says why a listing failed,
///     and `Machine` is one readable row.
///     Their sibling is the display printer used only by `list`.
/// Why:
///     The wait looks for the exact full name and quotes each listing failure.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { machinesFromListAnswer } from './backend/beam/records.ts';
/// ```
use crate::beam::beam_list_reading::{
    ListFailure,
    machines_from_list_answer,
};
/// Import more names from the shared module.
use crate::reading_words_and_printing::machine_listing_record::Machine;

/// Import the shared timeout sentence builder.
/// What:
///     `destroy_not_confirmed` names the full machine name and both commands today's sentence gives.
///     Its sibling is `rm_failure_reason`,
/// which builds only the delete's part.
/// Why:
///     A wait that runs out prints the same sentence a failed delete prints.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { destroyNotConfirmedMessage } from './backend/beam/machine-presence.ts';
/// ```
use crate::checking_and_wording_a_destroy::destroy_text::destroy_not_confirmed;

/// Import the environment reader for the poll override.
/// What:
///     `std::env::var` reads one variable's text value.
///     Its sibling `var_os` reads a value that need not be UTF-8 text.
/// Why:
///     A test overrides the delay through `MVM_BEAM_DESTROY_POLL_MS`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: process.env.
/// ```
use std::env;

/// Import the sleep call that waits between two listing reads.
/// What:
///     `std::thread::sleep` stops this thread for a span of time.
///     Its sibling `tokio::time::sleep` awaits inside an async task,
/// which this synchronous wait is not.
/// Why:
///     Today's wait polls the listing an interval apart.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// await wait(pollMs);
/// ```
use std::thread;

/// Import the clock types for the wait's deadline.
/// What:
///     `Duration` is a span of time and `Instant` a monotonic moment.
///     Their sibling `SystemTime` is wall-clock time and can step.
/// Why:
///     The bound is a monotonic moment so a clock step neither shortens nor lengthens it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Date.now() + timeoutMs for the deadline.
/// ```
use std::time::{
    Duration,
    Instant,
};

/// How long a destroy keeps reading the listing for a machine its delete was accepted for,
/// copied from `DESTROY_TIMEOUT_MS` in `package/mvm/cli/src/backend/beam-configuration.ts:253`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const DESTROY_TIMEOUT_MS = 120_000;
/// ```
const DESTROY_TIMEOUT_MS: u64 = 120_000;

/// Delay between two reads of the listing while a destroy waits,
/// copied from `DESTROY_POLL_MS` in `package/mvm/cli/src/backend/beam-configuration.ts:259`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const DESTROY_POLL_MS = 1_000;
/// ```
const DESTROY_POLL_MS: u64 = 1_000;

/// Environment variable overriding the poll delay,
/// copied from `DESTROY_POLL_ENV` in `package/mvm/cli/src/backend/beam-configuration.ts:266`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const DESTROY_POLL_ENV = 'MVM_BEAM_DESTROY_POLL_MS';
/// ```
const DESTROY_POLL_ENV: &str = "MVM_BEAM_DESTROY_POLL_MS";

/// How many reads in a row must find a machine gone,
/// copied from `SETTLED_GONE_READS` in `package/mvm/cli/src/backend/beam-configuration.ts:295`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const SETTLED_GONE_READS = 2;
/// ```
const SETTLED_GONE_READS: u32 = 2;

/// Read the poll delay from the environment as today's `beamDestroyPollMs` does.
/// What:
///     `fn destroy_poll_ms() -> u64` reads `MVM_BEAM_DESTROY_POLL_MS`,
///     truncates its numeric value toward zero as JavaScript's `Math.trunc` does
///     and answers it when finite and positive,
///     else today's 1000 ms.
///     Its sibling is `beamDestroyPollMs` in `beam-configuration.ts:279`.
/// Why:
///     A test overrides the delay,
/// while an invalid or missing value keeps today's default.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function destroyPollMs(): number { const configured = Math.trunc(Number(process.env.MVM_BEAM_DESTROY_POLL_MS ?? '')); return Number.isFinite(configured) && configured > 0 ? configured : 1000; }
/// ```
fn destroy_poll_ms() -> u64 {
    // What: the variable's value as text, empty when unset.
    // Why:  an empty value parses to zero and keeps the default.
    let raw: String = env::var(DESTROY_POLL_ENV).unwrap_or_default();
    // What: the value with JavaScript's whitespace trimmed.
    // Why:  Number ignores that same whitespace around a number.
    let trimmed: &str = trim_javascript(raw.as_str());
    // What: the parsed number, or NaN when the text is not one.
    // Why:  a non-number keeps today's default.
    let parsed: f64 = if trimmed.is_empty() {
        0.0
    } else {
        trimmed.parse::<f64>().unwrap_or(f64::NAN)
    };
    // What: the number cut toward zero as `Math.trunc` does.
    // Why:  today's function truncates before testing positivity.
    let truncated: f64 = parsed.trunc();
    if truncated.is_finite() && truncated > 0.0 {
        return truncated as u64;
    }
    return DESTROY_POLL_MS;
}

/// Read one machine listing for the gone wait,
/// answering its rows or today's failure detail.
/// What:
///     `fn read_listing(command: &BeamCommand) -> Result<Vec<Machine>, String>` runs one
///     `beam vm list` call and turns a start,
/// deadline,
/// status,
/// JSON or incomplete-listing failure into the text today's `waitUntilBeamGone` keeps in its last failure.
///     Its sibling is `readListing` in `machine-presence.ts:137-157`.
/// Why:
///     A failed listing read resets the gone reads and is quoted in the timeout sentence.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function readListing(command): Promise<Machine[] | ErrorDetail> { try { return await listBeamMachines(); } catch (error) { return caughtValueText(error); } }
/// ```
fn read_listing(command: &BeamCommand) -> Result<Vec<Machine>, String> {
    // What: the listing command's answer, or the missing-program sentence.
    // Why:  a command that cannot start is today's caught error detail, which `?` returns as this function's error.
    let answer: ProgramAnswer = run_with(command, &["vm", "list"], list_timeout_ms())?;
    // What: the readable machines or the failure detail.
    // Why:  an incomplete listing's message is its safe summary, as today's caught error text is.
    return match machines_from_list_answer(&answer) {
        Ok(machines) => Ok(machines),
        Err(ListFailure::Failed {
            message,
        }) => Err(message),
        Err(ListFailure::Incomplete {
            summary,
            ..
        }) => Err(summary),
    };
}

/// Wait until two listing reads in a row find the machine gone,
/// or answer today's timeout sentence.
/// What:
///     `pub(crate) fn wait_until_gone(command: &BeamCommand, name: &str, full_name: &str) -> Result<(), String>`
///     reads the listing in a loop until `DESTROY_TIMEOUT_MS`,
///     returning when two reads in a row omit the full name,
///     sleeping the poll delay after each read,
///     and answering the masked failure sentence at the deadline.
///     Its sibling is `waitUntilBeamGone` in `machine-presence.ts:176-270`.
/// Why:
///     A destroy returns only once Beam's listing lets the machine go twice in a row.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function waitUntilBeamGone(command, name, fullName): Promise<void> { ... }
/// ```
pub(crate) fn wait_until_gone(
    command: &BeamCommand,
    name: &str,
    full_name: &str,
) -> Result<(), String> {
    // What: when this wait gives up.
    // Why:  today's two-minute bound limits the polling.
    let deadline: Instant = Instant::now() + Duration::from_millis(DESTROY_TIMEOUT_MS);
    // What: reads in a row that found the machine absent.
    // Why:  two in a row are today's confirmation.
    let mut gone_reads: u32 = 0;
    // What: the last state Beam reported while it still listed the machine.
    // Why:  the timeout sentence names it when no listing read failed.
    let mut last_status: String = String::new();
    // What: the last failure that kept a listing from being read.
    // Why:  the timeout sentence quotes it first when it is present.
    let mut last_failure: String = String::new();
    while Instant::now() < deadline {
        // What: this turn's listing read.
        // Why:  a failure resets the gone reads, and a found machine resets both fields.
        match read_listing(command) {
            Err(detail) => {
                last_failure = detail;
                last_status = String::new();
                gone_reads = 0;
            }
            Ok(machines) => {
                // What: the machine this listing names, when it still holds it.
                // Why:  the wait ends only after two reads omit it.
                let mut listed: Option<&Machine> = None;
                for machine in machines.iter() {
                    if machine.full_name == full_name {
                        listed = Some(machine);
                        break;
                    }
                }
                match listed {
                    Some(machine) => {
                        last_status = machine.status.clone();
                        last_failure = String::new();
                        gone_reads = 0;
                    }
                    None => {
                        gone_reads += 1;
                        last_failure = String::new();
                        if gone_reads >= SETTLED_GONE_READS {
                            return Ok(());
                        }
                    }
                }
            }
        }
        // What: the deliberate pause between two listing reads.
        // Why:  today's wait sleeps after every read that did not confirm the machine gone.
        thread::sleep(Duration::from_millis(destroy_poll_ms()));
    }
    // What: what the bound ended on, in today's words.
    // Why:  a failed read, a still-listed state and no answer each have their own reason.
    let reason: String = if !last_failure.is_empty() {
        format!("the listing could not be read ({last_failure})")
    } else if !last_status.is_empty() {
        format!("the listing still showed it as {last_status} after {DESTROY_TIMEOUT_MS}ms")
    } else {
        format!("the listing gave no confirming answer within {DESTROY_TIMEOUT_MS}ms")
    };
    return Err(destroy_not_confirmed(name, reason.as_str()));
}
