//! What:
//!     The deadline,
//!     heredoc wrapper script and gone or broke sentences of one Beam exec.
//! Why:
//!     `beam_exec_answer.rs` calls these words and stays under its line limit.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // backend/beam/beam-exec-answer.ts and backend/run-commit/machine-gone.ts
//! ```

/// Import who asked for a command.
/// What:
///     `WhoAsked` holds the caller's environment.
///     Its sibling is this process's own value for commands not moved yet.
/// Why:
///     The streaming deadline comes from the caller's environment.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // package/who-asked-for-a-command/core-rust/src/lib.rs
/// ```
use monochromatic_who_asked_for_a_command::WhoAsked;

/// Import the JavaScript trim the sentences trim with.
/// What:
///     `trim_javascript` removes the whitespace `String.prototype.trim` removes from both ends.
///     Its sibling is the plain Rust trim,
/// which removes a different set.
/// Why:
///     Today's sentences judge the trimmed reason and tail the way JavaScript did.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: text.trim().
/// ```
use monochromatic_javascript_text::trim_javascript;

/// Import the Beam output masking.
/// What:
///     `mask_beam_text` replaces address-shaped and identifier-shaped tokens and bounds long output.
///     Its sibling is the unmasked text in a failed listing.
/// Why:
///     A gone-machine sentence quotes Beam's reason without its identifiers.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { maskBeamText } from './backend/beam-command-masking.ts';
/// ```
use crate::reading_words_and_printing::masking_addresses_and_identifiers::mask_beam_text;

/// Import the shared listing call and its command record.
/// What:
///     `BeamCommand` holds the configured Beam executable and leading words,
///     `LIST_TIMEOUT_MS` is today's bound of one listing,
///     and `run_with` runs one captured Beam call with a chosen deadline.
///     Their siblings are the streaming call and the machine record reader.
/// Why:
///     The gone-word question asks the same listing call and uses its own bound.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { runBeam } from './backend/beam-command-runner.ts';
/// import { LIST_TIMEOUT_MS } from './backend/beam/machine-presence.ts';
/// ```
use crate::beam::beam_list_command::{
    BeamCommand,
    LIST_TIMEOUT_MS,
    run_with,
};

/// Import the Beam listing reader and its failure kinds.
/// What:
///     `machines_from_list_answer` reads Beam's machines from one listing,
///     and `ListFailure` names a failed or incomplete listing.
///     Their sibling is today's `listBeamMachines`,
///     which throws instead of answering the failure.
/// Why:
///     The gone-word question asks the listing once and words its two failures
///     as the unanswered connection sentence.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { listBeamMachines } from './backend/beam/machine-presence.ts';
/// ```
use crate::beam::beam_list_reading::{
    ListFailure,
    machines_from_list_answer,
};

/// Import the machine record type.
/// What:
///     `Machine` is one listed machine with its name,
///     status and optional end reason.
///     Its sibling is the listing row that carries more provider fields.
/// Why:
///     The gone-word question reads the machine's status and reason.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { BeamMachine } from './backend/beam/records.ts';
/// ```
use crate::reading_words_and_printing::machine_listing_record::Machine;

/// Import the provider-neutral gone reason and the fate statuses.
/// What:
///     `RunCommitMachineGoneReason` says whether Beam took a spot machine back,
///     gave its own words,
///     or gave no reason,
///     and the two statuses name a gone machine and a lost connection.
///     Their sibling is the provider-owned reason wording of the TypeScript backend.
/// Why:
///     The provider-neutral outcome carries these,
///     so no provider name belongs in them.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { RunCommitMachineGoneReason } from '../run-commit/machine-gone.ts';
/// ```
use monochromatic_mvm_command_and_machine::sentences_and_exit_statuses::{
    RUN_COMMIT_CONNECTION_LOST_EXIT_STATUS,
    RUN_COMMIT_MACHINE_GONE_EXIT_STATUS,
    RunCommitMachineGoneReason,
};

/// Import the end marker the wrapper prints.
/// What:
///     `BEAM_STREAM_END_MARKER` is the marker the guest wrapper prints after the script exits.
///     Its sibling is the streamed stderr reader that strips it.
/// Why:
///     The wrapper script below prints exactly this marker.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { BEAM_STREAM_END_MARKER } from './backend/beam/beam-exec-answer.ts';
/// ```
use crate::beam::beam_streamed_stderr::BEAM_STREAM_END_MARKER;

/// Import the atomic counter and clock for the guest script's heredoc delimiter.
/// What:
///     `AtomicU64` counts delimiters inside this process,
///     and `Ordering::Relaxed` lets each fetch add one.
///     Their siblings are `SystemTime` and `UNIX_EPOCH`,
///     which name wall-clock time.
/// Why:
///     Two wrapper scripts in one process must not share a delimiter,
///     and a guest script must not contain its own.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { randomUUID } from 'node:crypto';
/// ```
use std::sync::atomic::{
    AtomicU64,
    Ordering,
};

/// Import the wall clock and its zero moment for the heredoc delimiter.
/// What:
///     `SystemTime` reads wall-clock time,
///     and `UNIX_EPOCH` names its zero.
///     Its sibling `Instant` is monotonic and measures spans.
/// Why:
///     A delimiter gets a fresh time part on every loop turn.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: Date.now().
/// ```
use std::time::{
    SystemTime,
    UNIX_EPOCH,
};

/// Longest one streaming Beam exec may run,
/// copied from `STREAM_EXEC_TIMEOUT_MS` in `package/mvm/cli/src/backend/beam/beam-command-sending.ts:39`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const STREAM_EXEC_TIMEOUT_MS = 3_600_000;
/// ```
const STREAM_EXEC_TIMEOUT_MS: u64 = 3_600_000;

/// Environment variable overriding the streaming exec deadline,
/// copied from `STREAM_EXEC_TIMEOUT_ENV` in `package/mvm/cli/src/backend/beam/beam-command-sending.ts:45`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const STREAM_EXEC_TIMEOUT_ENV = 'MVM_BEAM_STREAM_EXEC_TIMEOUT_MS';
/// ```
const STREAM_EXEC_TIMEOUT_ENV: &str = "MVM_BEAM_STREAM_EXEC_TIMEOUT_MS";

/// Last line Beam's client prints when its sandbox process manager address is unavailable,
/// copied from `BEAM_CLIENT_PROCESS_MANAGER_ERROR_LINE` in `package/mvm/cli/src/backend/beam/beam-client-end.ts:37`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const BEAM_CLIENT_PROCESS_MANAGER_ERROR_LINE = '✗ sandbox process manager address unavailable';
/// ```
const BEAM_CLIENT_PROCESS_MANAGER_ERROR_LINE: &str =
    "✗ sandbox process manager address unavailable";

/// Counter keeping two wrapper delimiters apart inside one process.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // randomUUID() differs every time.
/// ```
static NEXT_DELIMITER: AtomicU64 = AtomicU64::new(0);

/// Read the streaming deadline from who asked's environment override,
/// or answer today's one-hour bound.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const deadline = millisecondsFromEnv({ fallback: STREAM_EXEC_TIMEOUT_MS, name: STREAM_EXEC_TIMEOUT_ENV });
/// ```
pub(crate) fn deadline_ms(who: &WhoAsked) -> u64 {
    let raw: String = who
        .environment_text(STREAM_EXEC_TIMEOUT_ENV)
        .unwrap_or_default()
        .to_owned();
    let trimmed: &str = trim_javascript(raw.as_str());
    if trimmed.is_empty() {
        return STREAM_EXEC_TIMEOUT_MS;
    }
    let parsed: f64 = trimmed.parse::<f64>().unwrap_or(f64::NAN);
    if parsed.is_finite() && parsed > 0.0 {
        return parsed as u64;
    }
    return STREAM_EXEC_TIMEOUT_MS;
}

/// Build one heredoc delimiter that the guest script does not contain.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const delimiter = `MVM_BEAM_SCRIPT_${randomUUID().replaceAll('-', '')}`;
/// ```
fn unique_heredoc_delimiter(script: &str) -> String {
    loop {
        let nanos: u128 = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap_or_default()
            .as_nanos();
        let count: u64 = NEXT_DELIMITER.fetch_add(1, Ordering::Relaxed);
        // What: the candidate delimiter for this loop turn.
        // Why:  a delimiter the script already contains would end its heredoc early.
        let delimiter: String = format!(
            "MVM_BEAM_SCRIPT_{:x}{:x}{:x}",
            std::process::id(),
            nanos,
            count
        );
        if !script.contains(delimiter.as_str()) {
            return delimiter;
        }
    }
}

/// Wrap a guest script so its standard error carries the end marker after it exits.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function beamScriptWithEndMarker({ script }): string { ... }
/// ```
pub(crate) fn beam_script_with_end_marker(script: &str) -> String {
    let delimiter: String = unique_heredoc_delimiter(script);
    return format!(
        "mvm_beam_script=$(cat <<'{delimiter}'\n{script}\n{delimiter}\n)\nsh -c \"$mvm_beam_script\"\nmvm_beam_status=$?\nprintf '%s' '{BEAM_STREAM_END_MARKER}' >&2\nexit \"$mvm_beam_status\""
    );
}

/// Whether streamed standard error ends with Beam's process manager gone line.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function beamClientEndsWithGoneWords(text: string): boolean { ... }
/// ```
pub(crate) fn beam_client_ends_with_gone_words(text: &str) -> bool {
    let without_carriage_returns: String = text.replace('\r', "");
    let trimmed: &str = trim_javascript(without_carriage_returns.as_str());
    let last: &str = trimmed.split('\n').next_back().unwrap_or("");
    let last_line: &str = trim_javascript(last);
    return last_line == BEAM_CLIENT_PROCESS_MANAGER_ERROR_LINE;
}

/// Map Beam's listed reason words to the provider-neutral gone reason.
pub(crate) fn beam_gone_reason_of(reason: Option<&str>) -> Option<RunCommitMachineGoneReason> {
    let reason_text: &str = reason?;
    let trimmed: &str = trim_javascript(reason_text);
    if trimmed.is_empty() {
        return Some(RunCommitMachineGoneReason::Unknown);
    }
    if trimmed == "preempted" {
        return Some(RunCommitMachineGoneReason::SpotTakenBack);
    }
    return Some(RunCommitMachineGoneReason::Because {
        words: format!("Beam reported {}", mask_beam_text(trimmed)),
        by_provider: false,
    });
}

/// Which of the three listings answered the gone-word question.
#[derive(Clone, Debug, Eq, PartialEq)]
pub(crate) enum GoneKind {
    /// The listing no longer names a running machine.
    MachineGone,
    /// The listing names the machine still running or starting.
    StillRuns,
    /// Beam could not be asked,
    /// or its listing could not be read.
    Unanswered,
}

/// What Beam's one listing after gone words came to.
#[derive(Clone, Debug, Eq, PartialEq)]
pub(crate) struct GoneResolution {
    /// Exit status today's program ends such a call with.
    pub(crate) status: i32,
    /// Which of the three listings answered.
    pub(crate) kind: GoneKind,
    /// Why the machine is gone,
    /// when it is gone.
    pub(crate) reason: Option<RunCommitMachineGoneReason>,
}

/// Ask Beam once whether the machine still runs.
pub(crate) fn gone_resolution(
    who: &WhoAsked,
    full_name: &str,
    command: &BeamCommand,
) -> GoneResolution {
    let answer = match run_with(who, command, &["vm", "list"], LIST_TIMEOUT_MS) {
        Ok(found) => found,
        Err(_cannot_start) => {
            return GoneResolution {
                status: RUN_COMMIT_CONNECTION_LOST_EXIT_STATUS,
                kind: GoneKind::Unanswered,
                reason: Option::None,
            };
        }
    };
    let machines: Vec<Machine> = match machines_from_list_answer(&answer) {
        Ok(found) => found,
        Err(ListFailure::Failed {
            ..
        })
        | Err(ListFailure::Incomplete {
            ..
        }) => {
            return GoneResolution {
                status: RUN_COMMIT_CONNECTION_LOST_EXIT_STATUS,
                kind: GoneKind::Unanswered,
                reason: Option::None,
            };
        }
    };
    let mut listed: Option<&Machine> = None;
    for machine in machines.iter() {
        if machine.full_name == full_name {
            listed = Some(machine);
            break;
        }
    }
    if let Some(machine) = listed
        && (machine.status == "running" || machine.status == "starting")
    {
        return GoneResolution {
            status: RUN_COMMIT_CONNECTION_LOST_EXIT_STATUS,
            kind: GoneKind::StillRuns,
            reason: Option::None,
        };
    }
    // What: Beam's own reason for the listed machine's end, when one stands.
    // Why:  a named machine may carry a reason, while an absent one carries none.
    let machine_reason: Option<&str> = match listed {
        Some(machine) => machine.reason.as_deref(),
        None => Option::None,
    };
    let reason: RunCommitMachineGoneReason =
        beam_gone_reason_of(machine_reason).unwrap_or(RunCommitMachineGoneReason::Unknown);
    return GoneResolution {
        status: RUN_COMMIT_MACHINE_GONE_EXIT_STATUS,
        kind: GoneKind::MachineGone,
        reason: Some(reason),
    };
}

/// Build today's sentence for a streaming call its deadline ended.
pub(crate) fn deadline_message(
    stderr_text: &str,
    stdout_text: &str,
) -> String {
    let combined: String = format!("{stderr_text}{stdout_text}");
    let said: String = mask_beam_text(trim_javascript(combined.as_str()));
    if said.is_empty() {
        return String::from("the beam command for vm exec did not finish before its deadline");
    }
    return format!(
        "the beam command for vm exec did not finish before its deadline; it said: {said}"
    );
}
