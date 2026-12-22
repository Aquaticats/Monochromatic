//! Polling captured speech on the compositor thread and emitting AT Driver events.
//!
//! The timer records the starting speech cursor on the first poll after `session.new`
//! and emits `interaction.capturedOutput` for each newly completed utterance.

/// The timer return type and the instant and duration types.
use std::time::{
    Duration,
    Instant,
};
/// The calloop timer return value.
use smithay::reexports::calloop::timer::TimeoutAction;
/// The compositor state holding the screen reader.
use crate::state::Compositor;
/// The recorded utterance type.
use crate::speech_capture::SpeechRecord;
/// The root AT Driver value holding connections and the active session.
use super::AtDriver;
/// The captured-output event builder.
use super::answers_and_events::captured_output_event;
/// Closing a broken session and queuing text responses.
use super::driver_connection_answers::{
    close_broken_session,
    send_text,
};
/// The screen-reader helper health check.
use super::screen_reader_health::check_driver_helpers;

/// How often the timer polls recorded speech and helper liveness.
///
/// What:
///      `const SPEECH_EVENT_POLL_INTERVAL: Duration = Duration::from_millis(25);`.
/// Why:
///      A ten-millisecond speech log poll catches a completed utterance promptly without freezing the compositor;
///  twenty-five milliseconds is the same order as a frame and keeps idle wakeups low.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const SPEECH_EVENT_POLL_INTERVAL_MS = 25;
/// ```
pub(super) const SPEECH_EVENT_POLL_INTERVAL: Duration = Duration::from_millis(25);

/// The timer callback that polls speech and schedules the next tick.
///
/// What:
///      `pub(super) fn on_poll(_deadline, _metadata, state) -> TimeoutAction`.
/// Why:
///      The event loop must keep running while Orca speaks,
///  so speech events are polled from a timer rather than blocking.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const onPoll = (_, __, state) => { pollSpeech(state); return "after 25ms"; };
/// ```
pub(super) fn on_poll(
    _deadline: Instant,
    _metadata: &mut (),
    state: &mut Compositor,
) -> TimeoutAction {
    let Some(mut driver) = state.at_driver.take() else {
        return TimeoutAction::Drop;
    };
    poll_speech_events(state, &mut driver);
    state.at_driver = Some(driver);
    return TimeoutAction::ToDuration(SPEECH_EVENT_POLL_INTERVAL);
}

/// Polls speech and emits one captured-output event per newly completed utterance.
///
/// What:
///      `fn poll_speech_events(state, driver)`.
///  Each poll emits every new record after the session's speech cursor to the session connection.
///  A broken helper closes the connection with code 1011 and removes the session.
/// Why:
///      The draft emits `interaction.capturedOutput` when the AT conveys new text,
///  and old speech must not leak into a new session.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function pollSpeechEvents(state, driver) {
///   const session = driver.activeSession; if (!session) return;
///   checkDriverHelpers(state);
///   const records = state.screenReader.pollSpeech(session.eventSequence);
///   session.eventSequence = maxSequence(records, session.eventSequence);
///   for (const record of records) sendText(driver, session.connection, capturedOutputEvent(record.text));
/// }
/// ```
fn poll_speech_events(
    state: &mut Compositor,
    driver: &mut AtDriver,
) {
    let Some(session) = driver.active_session.as_ref() else {
        return;
    };
    let connection = session.connection;
    let cursor = session.event_sequence;
    if let Err(error) = check_driver_helpers(state) {
        close_broken_session(driver, connection, &format!("{error:#}"));
        return;
    }
    let polled = {
        let Some(reader) = state.screen_reader.as_mut() else {
            close_broken_session(
                driver,
                connection,
                "no screen reader (start with --screen-reader orca)",
            );
            return;
        };
        let immediate = Duration::ZERO;
        let bound = Duration::from_secs(3600);
        let started = Instant::now();
        reader.poll_since(cursor, immediate, started, bound)
    };
    let records: Vec<SpeechRecord> = match polled {
        Ok(Some(records)) => records,
        Ok(None) => return,
        Err(error) => {
            close_broken_session(driver, connection, &format!("{error:#}"));
            return;
        }
    };
    let mut latest = cursor;
    for record in &records {
        if record.sequence > latest {
            latest = record.sequence;
        }
    }
    match driver.active_session.as_mut() {
        Some(active) if active.connection == connection => {
            active.event_sequence = latest;
        }
        _ => return,
    }
    for record in records {
        send_text(
            driver,
            connection,
            captured_output_event(&record.text),
        );
    }
}
