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

/// Import the provider-neutral gone reason.
/// What:
///     `RunCommitMachineGoneReason` says whether Beam took a spot machine back,
///     gave its own words,
///     or gave no reason.
///     Its sibling is the provider-owned reason wording of the TypeScript backend.
/// Why:
///     The provider-neutral outcome carries this reason,
///     so no provider name belongs in it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { RunCommitMachineGoneReason } from '../run-commit/machine-gone.ts';
/// ```
use monochromatic_mvm_run_commit::sentences_and_exit_statuses::RunCommitMachineGoneReason;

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

/// Exit status meaning Beam's listing no longer names the machine,
/// copied from `RUN_COMMIT_MACHINE_GONE_EXIT_STATUS` in `package/mvm/cli/src/backend/run-commit/machine-gone.ts:26`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const RUN_COMMIT_MACHINE_GONE_EXIT_STATUS = 121;
/// ```
pub(crate) const RUN_COMMIT_MACHINE_GONE_EXIT_STATUS: i32 = 121;

/// Exit status meaning the connection broke while the machine still runs,
/// copied from `RUN_COMMIT_CONNECTION_LOST_EXIT_STATUS` in
/// `package/mvm/cli/src/backend/run-commit/connection-gave-up.ts:31`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const RUN_COMMIT_CONNECTION_LOST_EXIT_STATUS = 123;
/// ```
pub(crate) const RUN_COMMIT_CONNECTION_LOST_EXIT_STATUS: i32 = 123;

/// Last line Beam's client prints when its sandbox process manager address is unavailable,
/// copied from `BEAM_CLIENT_PROCESS_MANAGER_ERROR_LINE` in `package/mvm/cli/src/backend/beam/beam-client-end.ts:37`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const BEAM_CLIENT_PROCESS_MANAGER_ERROR_LINE = '✗ sandbox process manager address unavailable';
/// ```
const BEAM_CLIENT_PROCESS_MANAGER_ERROR_LINE: &str =
    "✗ sandbox process manager address unavailable";

/// Tail every gone-machine sentence ends with,
/// copied from `runCommitMachineGoneSentence` in `package/mvm/cli/src/backend/run-commit/machine-gone.ts:115`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const tail = "so the run cannot read the command's output or exit status any more; the command is lost with the machine";
/// ```
const GONE_MACHINE_TAIL: &str = "so the run cannot read the command's output or exit status any more; the command is lost with the machine";

/// Counter keeping two wrapper delimiters apart inside one process.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // randomUUID() differs every time.
/// ```
static NEXT_DELIMITER: AtomicU64 = AtomicU64::new(0);

/// Read the streaming deadline from its environment override,
/// or answer today's one-hour bound.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const deadline = millisecondsFromEnv({ fallback: STREAM_EXEC_TIMEOUT_MS, name: STREAM_EXEC_TIMEOUT_ENV });
/// ```
pub(crate) fn deadline_ms() -> u64 {
    let raw: String = std::env::var(STREAM_EXEC_TIMEOUT_ENV).unwrap_or_default();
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

/// Build today's sentence for a gone Beam machine.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function runCommitMachineGoneSentence({ fullName, provider: 'beam', reason }): string { ... }
/// ```
pub(crate) fn gone_machine_sentence(
    full_name: &str,
    reason: Option<&str>,
) -> String {
    let Some(reason_text) = reason else {
        return format!("mvm: the machine {full_name} on beam is gone, {GONE_MACHINE_TAIL}");
    };
    let trimmed: &str = trim_javascript(reason_text);
    if trimmed.is_empty() {
        return format!(
            "mvm: the machine {full_name} on beam is gone and no reason is known, {GONE_MACHINE_TAIL}"
        );
    }
    if trimmed == "preempted" {
        return format!(
            "mvm: the spot machine {full_name} on beam was taken back by Beam, {GONE_MACHINE_TAIL}"
        );
    }
    let masked: String = mask_beam_text(trimmed);
    return format!(
        "mvm: the machine {full_name} on beam is gone because Beam reported {masked}, {GONE_MACHINE_TAIL}"
    );
}

/// Build today's sentence for a connection that broke while the machine still runs.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const connectionBrokeWhileRunningSentence = ({ fullName }) => `mvm: the connection to ${fullName} broke off while its machine still runs, so the run cannot read the command's output or exit status any more; the command may still be running in the guest`;
/// ```
pub(crate) fn connection_broke_while_running_sentence(full_name: &str) -> String {
    return format!(
        "mvm: the connection to {full_name} broke off while its machine still runs, so the run cannot read the command's output or exit status any more; the command may still be running in the guest"
    );
}

/// Build today's sentence for a connection that broke when Beam could not be asked.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const connectionBrokeBeamUnansweredSentence = ({ fullName }) => `mvm: the connection to ${fullName} broke off and Beam could not be asked whether its machine still runs, so the run cannot read the command's output or exit status any more; the command may still be running in the guest`;
/// ```
pub(crate) fn connection_broke_unanswered_sentence(full_name: &str) -> String {
    return format!(
        "mvm: the connection to {full_name} broke off and Beam could not be asked whether its machine still runs, so the run cannot read the command's output or exit status any more; the command may still be running in the guest"
    );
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
    full_name: &str,
    command: &BeamCommand,
) -> GoneResolution {
    let answer = match run_with(command, &["vm", "list"], LIST_TIMEOUT_MS) {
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
    let reason: RunCommitMachineGoneReason = match machine_reason.map(trim_javascript) {
        Some(words) if words == "preempted" => RunCommitMachineGoneReason::SpotTakenBack,
        Some(words) if !words.is_empty() => RunCommitMachineGoneReason::Because {
            words: format!("Beam reported {}", mask_beam_text(words)),
            by_provider: false,
        },
        _other => RunCommitMachineGoneReason::Unknown,
    };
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
