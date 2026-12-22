//! Answers the `speech` control command without blocking the event loop.
//!
//! A speech read waits for a quiet period that can last seconds.
//! Blocking the compositor event loop for that time would freeze the hosted client and Orca.
//! The request is therefore queued in the compositor state,
//!  and a repeating timer polls it,
//!  checks the screen reader helpers and the accessibility helpers,
//!  and replies on the request's channel as soon as the read finishes or fails.

/// Imports the reply channel type and the pending request state.
use std::{
    sync::mpsc::SyncSender,
    time::{
        Duration,
        Instant,
    },
};

/// Imports the calloop loop handle and timer types.
use smithay::reexports::calloop::{
    LoopHandle,
    timer::{
        TimeoutAction,
        Timer,
    },
};

/// Imports error context and the result channel for the helper checks.
use anyhow::{
    Context,
    Result,
};

/// Imports the protocol response type and the speech parser's request type.
use crate::{
    a11y_applications::registered_application_bus_names,
    protocol::{
        Response,
        SpeechRequest,
    },
    speech_capture::{
        SpeechOutcome,
        SpeechRecord,
    },
    state::Compositor,
    wire_text::{
        encode_text,
        format_records,
    },
};

/// How often the timer checks a pending speech read.
///
/// What:
///      `const SPEECH_POLL_INTERVAL: Duration = Duration::from_millis(10)`.
/// Why:
///       The speech capture reads its log every 10 ms while waiting for quiet;
///  the timer uses the same step so a quiet read answers within one poll.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const SPEECH_POLL_INTERVAL_MS = 10;
/// ```
const SPEECH_POLL_INTERVAL: Duration = Duration::from_millis(10);

/// The name of the refusal when no screen reader session was started.
///
/// What:
///      `const NO_SCREEN_READER_MESSAGE: &str`.
/// Why:
///       Every refusal names the option that starts the screen reader.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const NO_SCREEN_READER_MESSAGE = "no screen reader (start with --screen-reader orca)";
/// ```
const NO_SCREEN_READER_MESSAGE: &str = "no screen reader (start with --screen-reader orca)";

/// One queued `speech` request waiting for its answer.
///
/// What:
///      `pub struct PendingSpeechRead { ... }`.
///  Holds the parsed request,
///  the reply sender,
///  and the call instant used for the minimum wait and timeout.
/// Why:
///       The timer needs the request across polls,
///  and the control thread waits on the reply channel.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type PendingSpeechRead = { request: SpeechRequest; reply: (response: Response) => void; started: Instant };
/// ```
pub struct PendingSpeechRead {
    /// The parsed parameters of the command.
    request: SpeechRequest,
    /// Channel the main thread sends the one answer on.
    reply: SyncSender<Response>,
    /// Call instant used for the minimum quiet wait and the timeout.
    started: Instant,
}

/// The outcome of checking one pending speech read on a timer tick.
enum SpeechStep {
    /// The read is still waiting for quiet or an answer deadline.
    Pending,
    /// The read finished or failed and has its answer.
    Answered(
        /// The response to send to the control client.
        Response,
    ),
}

/// Queues one `speech` request for the timer,
/// or answers the refusal immediately when no screen reader runs.
///
/// What:
///      `pub fn submit(state: &mut Compositor, request: SpeechRequest, reply: SyncSender<Response>)`.
/// Why:
///       The executor must return at once;
///  the timer will answer when the quiet wait finishes.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function submit(state: Compositor, request: SpeechRequest, reply: (r: Response) => void): void {
///   if (!state.screenReader) { reply({ ok: false, error: NO_SCREEN_READER_MESSAGE }); return; }
///   state.pendingSpeechReads.push({ request, reply, started: Instant.now() });
/// }
/// ```
pub fn submit(
    state: &mut Compositor,
    request: SpeechRequest,
    reply: SyncSender<Response>,
) {
    if state.screen_reader.is_none() {
        let _ = reply.send(Response::Err(NO_SCREEN_READER_MESSAGE.to_string()));
        return;
    }
    state.pending_speech_reads.push(PendingSpeechRead {
        request,
        reply,
        started: Instant::now(),
    });
}

/// Registers the repeating timer that advances queued speech reads.
///
/// What:
///      `pub fn register(loop_handle: &LoopHandle<Compositor>)`.
///  Inserts a timer that calls `on_speech_poll` every `SPEECH_POLL_INTERVAL`.
/// Why:
///       Only a screen reader session queues speech reads;
///  `run` calls this only when one started.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function register(loopHandle): void {
///   loopHandle.insertSource(Timer.fromDuration(10), onSpeechPoll);
/// }
/// ```
pub fn register(loop_handle: &LoopHandle<Compositor>) {
    let inserted = loop_handle.insert_source(
        Timer::from_duration(SPEECH_POLL_INTERVAL),
        on_speech_poll,
    );
    if inserted.is_err() {
        tracing::error!("failed to register the speech read timer");
    }
}

/// The timer callback:
///  advance every queued speech read and schedule the next tick.
///
/// What:
///      `fn on_speech_poll(_deadline: Instant, _metadata: &mut (), state: &mut Compositor) -> TimeoutAction`.
/// Why:
///       A named function fills calloop's callback signature without a closure.
fn on_speech_poll(
    _deadline: Instant,
    _metadata: &mut (),
    state: &mut Compositor,
) -> TimeoutAction {
    advance_pending(state);
    return TimeoutAction::ToDuration(SPEECH_POLL_INTERVAL);
}

/// Advances every queued speech read once and sends the finished answers.
///
/// What:
///      `fn advance_pending(state: &mut Compositor)`.
///  Takes the pending list out of the state,
///  checks each request,
///  re-queues the still-pending ones,
///  and sends each finished response.
/// Why:
///       Taking the list out avoids holding a borrow of the state across the helper checks
///  and the reply channel.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function advancePending(state: Compositor): void {
///   const pending = state.pendingSpeechReads; state.pendingSpeechReads = [];
///   for (const read of pending) {
///     const step = stepSpeechRead(state, read);
///     if (step === "pending") state.pendingSpeechReads.push(read);
///     else read.reply(step.answered);
///   }
/// }
/// ```
fn advance_pending(state: &mut Compositor) {
    let pending: Vec<PendingSpeechRead> = std::mem::take(&mut state.pending_speech_reads);
    for read in pending {
        match step_speech_read(state, &read) {
            SpeechStep::Pending => state.pending_speech_reads.push(read),
            SpeechStep::Answered(response) => {
                if read.reply.send(response).is_err() {
                    tracing::warn!("the speech control client closed before its answer was sent");
                }
            }
        }
    }
}

/// Checks the accessibility helpers before a speech answer.
///
/// What:
///      `fn check_accessibility_helpers(state: &Compositor) -> Result<()>`.
/// Why:
///       An exited accessibility bus or registry daemon is a broken part that must be
///  named instead of returning silence.
///
/// # Errors
///
/// Fails when the accessibility service is missing or one of its helpers exited.
fn check_accessibility_helpers(state: &Compositor) -> Result<()> {
    let Some(accessibility) = state.a11y.as_ref() else {
        anyhow::bail!("no accessibility service (start with --accessibility)");
    };
    let mut guard = accessibility
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner);
    return guard
        .check_helpers()
        .context("checking the accessibility service helpers for the speech read");
}

/// Asks whether any application other than Orca is registered on the accessibility bus.
///
/// What:
///      `fn hosted_application_registered(state: &Compositor, orca_bus_name: &str) -> Result<bool>`.
/// Why:
///       Silence is only valid when the hosted application publishes its tree;
///  otherwise it is an error or a queryable status.
///
/// # Errors
///
/// Fails when the accessibility service is missing or the registry cannot be asked.
fn hosted_application_registered(
    state: &Compositor,
    orca_bus_name: &str,
) -> Result<bool> {
    let Some(accessibility) = state.a11y.as_ref() else {
        anyhow::bail!("no accessibility service (start with --accessibility)");
    };
    let mut guard = accessibility
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner);
    let names = registered_application_bus_names(&mut guard)?;
    for name in names {
        if name != orca_bus_name {
            return Ok(true);
        }
    }
    return Ok(false);
}

/// Checks and advances one queued speech read.
///
/// What:
///      `fn step_speech_read(state: &mut Compositor, read: &PendingSpeechRead) -> SpeechStep`.
///  Checks the helpers,
///  polls the speech log,
///  and when the read is quiet with no records asks the registry whether the hosted application
///  registered.
/// Why:
///       The quiet answer is the one moment when all conditions for a truthful speech result are
///  known at once.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function stepSpeechRead(state: Compositor, read: PendingSpeechRead): SpeechStep {
///   checkHelpers(state);
///   const records = state.screenReader.pollSince(...);
///   if (records === undefined) return "pending";
///   if (records.length === 0) {
///     if (!hostedApplicationRegistered(state)) {
///       return read.request.unregisteredAppStatus
///         ? { ok: true, data: "status=unregistered" }
///         : { ok: false, error: "no application registered on the accessibility bus ..." };
///     }
///     return { ok: true, data: "0" };
///   }
///   return { ok: true, data: formatSpeechRecords(records) };
/// }
/// ```
fn step_speech_read(
    state: &mut Compositor,
    read: &PendingSpeechRead,
) -> SpeechStep {
    if let Err(error) = check_accessibility_helpers(state) {
        return SpeechStep::Answered(Response::Err(format!("{error:#}")));
    }
    let quiet = Duration::from_millis(read.request.quiet_ms);
    let timeout = Duration::from_millis(read.request.timeout_ms);
    let polled = match state.screen_reader.as_mut() {
        Some(reader) => {
            match reader.poll_ready() {
                Ok(true) => {}
                Ok(false) => {
                    return SpeechStep::Answered(Response::Err(
                        "Orca screen reader is not ready yet; its accessibility event listeners are not registered"
                            .to_string(),
                    ));
                }
                Err(error) => {
                    return SpeechStep::Answered(Response::Err(format!("{error:#}")));
                }
            }
            if let Err(error) = reader.check_helpers() {
                return SpeechStep::Answered(Response::Err(format!("{error:#}")));
            }
            if let Some(message) = reader.monitor_error() {
                return SpeechStep::Answered(Response::Err(message));
            }
            let Some(orca_bus_name) = reader.orca_bus_name().map(str::to_owned) else {
                return SpeechStep::Answered(Response::Err(
                    "Orca screen reader is not ready yet".to_string(),
                ));
            };
            let result = reader.poll_since(
                read.request.after_sequence,
                quiet,
                read.started,
                timeout,
            );
            (result, orca_bus_name)
        }
        None => {
            return SpeechStep::Answered(Response::Err(
                NO_SCREEN_READER_MESSAGE.to_string(),
            ));
        }
    };
    let (result, orca_bus_name) = polled;
    let records: Vec<SpeechRecord> = match result {
        Ok(Some(records)) => records,
        Ok(None) => return SpeechStep::Pending,
        Err(error) => return SpeechStep::Answered(Response::Err(format!("{error:#}"))),
    };
    if records.is_empty() {
        let registered = match hosted_application_registered(state, &orca_bus_name) {
            Ok(registered) => registered,
            Err(error) => return SpeechStep::Answered(Response::Err(format!("{error:#}"))),
        };
        if !registered {
            if read.request.unregistered_app_status {
                return SpeechStep::Answered(Response::OkWith(
                    "status=unregistered".to_string(),
                ));
            }
            return SpeechStep::Answered(Response::Err(
                "no application registered on the accessibility bus and no speech was recorded; \
                 pass --unregistered-app=status to receive ok status=unregistered instead"
                    .to_string(),
            ));
        }
        return SpeechStep::Answered(Response::OkWith("0".to_string()));
    }
    return SpeechStep::Answered(Response::OkWith(format_speech_records(&records)));
}

/// The lowercase wire name of one recorded utterance outcome.
fn outcome_name(outcome: SpeechOutcome) -> &'static str {
    match outcome {
        SpeechOutcome::Spoken => return "spoken",
        SpeechOutcome::Interrupted => return "interrupted",
        SpeechOutcome::Cancelled => return "cancelled",
    }
}

/// Formats speech records with the shared count-and-list grammar.
///
/// What:
///      `pub fn format_speech_records(records: &[SpeechRecord]) -> String`.
///  One record per utterance:
///  `sequence=N outcome=spoken|interrupted|cancelled text=<percent-encoded>`,
///  records joined by `; ` after the count.
/// Why:
///       The answer matches `launcher-log` and `a11y`,
///  and percent-encoding keeps spoken text from splitting a record.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function formatSpeechRecords(records: SpeechRecord[]): string {
///   return formatRecords(records.map(r => `sequence=${r.sequence} outcome=${r.outcome} text=${encodeText(r.text)}`));
/// }
/// ```
#[must_use]
pub fn format_speech_records(records: &[SpeechRecord]) -> String {
    let formatted: Vec<String> = records
        .iter()
        .map(|record| {
            return format!(
                "sequence={} outcome={} text={}",
                record.sequence,
                outcome_name(record.outcome),
                encode_text(&record.text),
            );
        })
        .collect();
    return format_records(&formatted);
}

/// Reads the no-screen-reader refusal the control command gives without a session.
#[must_use]
pub fn no_screen_reader_message() -> &'static str {
    return NO_SCREEN_READER_MESSAGE;
}

/// Unit tests for speech answer formatting and refusal text.
#[cfg(test)]
#[path = "control_speech_tests.rs"]
mod tests;
