//! Checks helper liveness and waits for recorded speech to become quiet.
//!
//! Reads the event log,
//!  reports records after a sequence number once the quiet period passes,
//!  and fails with the exited helper when one disappears.

/// Imports the duration,
///  instant,
///  and wall-clock types for quiet waits and event times.
use std::time::{
    Duration,
    Instant,
    SystemTime,
    UNIX_EPOCH,
};

/// Imports shared error context and the result channel.
use anyhow::{
    Context,
    Result,
    bail,
};

/// Imports the event type the quiet check reads from the log.
use crate::speech_record_log::SpeechLogEvent;

/// Imports the process check shared with the server start and stop code.
use super::configuration_files_and_process_checks::process_is_running;

/// Imports the server type,
///  its constants,
///  and the log readers from the module root.
use super::{
    POLL_INTERVAL,
    SPEECH_DISPATCHER_NAME,
    SPEECH_RECORDING_MODULE_NAME,
    SpeechCapture,
    SpeechRecord,
    assemble_messages,
    error_message_from_events,
    read_log_events,
    records_from_messages,
};

/// Answers whether an error chain reached a failure from running out of file descriptors.
///
/// What:
///      `fn too_many_open_files(error: &anyhow::Error) -> bool`.
///  Checks each cause for an `io::Error` with `EMFILE`.
/// Why:
///      The child-exit poll keeps checking helpers while every descriptor may be taken,
///  and the session must stay up so its servers can still answer clients.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const tooManyOpenFiles = (error) => error.cause?.code === 'EMFILE';
/// ```
fn too_many_open_files(error: &anyhow::Error) -> bool {
    for cause in error.chain() {
        if let Some(io_error) = cause.downcast_ref::<std::io::Error>() {
            if io_error.raw_os_error() == Some(libc::EMFILE) {
                return true;
            }
        }
    }
    return false;
}

/// Returns the current wall-clock time in Unix milliseconds.
///
/// What:
///      `fn current_unix_milliseconds() -> u64`.
/// Why:
///       Event times in the log and quiet checks use the same cross-process clock.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function nowMs(): number { return Date.now(); }
/// ```
fn current_unix_milliseconds() -> u64 {
    let since_epoch = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_else(|_error| return Duration::ZERO);
    return u64::try_from(since_epoch.as_millis()).unwrap_or(u64::MAX);
}

/// Checks helper liveness while a quiet read waits for recorded speech.
impl SpeechCapture {
    /// Fails when the server or the recording module has exited.
    ///
    /// What:
    ///      `pub fn ensure_running(&mut self) -> Result<()>`.
    /// Why:
    ///       A missing or exiting helper is an error that names it,
    ///  instead of a read that looks like silence.
    ///
    /// # Errors
    ///
    /// Fails with a recorded forwarding error naming the user's speech service,
    ///  or with the exited helper's name and status.
    pub fn ensure_running(&mut self) -> Result<()> {
        let events = match read_log_events(&self.record_file) {
            Ok(events) => events,
            Err(error) if too_many_open_files(&error) => Vec::new(),
            Err(error) => return Err(error),
        };
        if let Some(message) = error_message_from_events(&events) {
            bail!("{message}");
        }
        match self
            .supervisor
            .try_wait()
            .context("checking the speech-dispatcher supervisor")?
        {
            None => {}
            Some(status) => bail!("{SPEECH_DISPATCHER_NAME} exited: {status}"),
        }
        if !process_is_running(self.module_pid) {
            // The module ends with its dispatcher parent. Give the supervisor one poll
            // interval to reap the dispatcher so a killed dispatcher is reported by its name.
            let grace = Instant::now() + Duration::from_millis(100);
            while Instant::now() < grace {
                if let Some(status) = self
                    .supervisor
                    .try_wait()
                    .context("checking the speech-dispatcher supervisor")?
                {
                    bail!("{SPEECH_DISPATCHER_NAME} exited: {status}");
                }
                std::thread::sleep(Duration::from_millis(10));
            }
            bail!(
                "{SPEECH_RECORDING_MODULE_NAME} (process {}) exited",
                self.module_pid,
            );
        }
        return Ok(());
    }

    /// Reads records after `after_sequence` once speech has been quiet for `quiet`.
    ///
    /// What:
    ///      `pub fn read_since(&mut self, after_sequence: u64, quiet: Duration, timeout: Duration) -> Result<Vec<SpeechRecord>>`.
    ///  Waits at least `quiet` from the call,
    ///  requires no active message and no new event for `quiet`,
    ///  and returns records whose sequence is greater than `after_sequence`.
    ///  Fails at `timeout` when quiet is not reached.
    /// Why:
    ///       A caller acts through the app or Orca and then reads the new speech;
    ///  waiting a minimum time catches speech that starts just after the call,
    ///  and a quiet period catches a follow-up utterance or interruption.
    ///
    /// # Errors
    ///
    /// Fails when a helper exited,
    ///  when the event log is unreadable,
    ///  or when the quiet period is not reached within `timeout`.
    pub fn read_since(
        &mut self,
        after_sequence: u64,
        quiet: Duration,
        timeout: Duration,
    ) -> Result<Vec<SpeechRecord>> {
        let start = Instant::now();
        loop {
            if let Some(records) = self.poll_since(after_sequence, quiet, start, timeout)? {
                return Ok(records);
            }
            std::thread::sleep(POLL_INTERVAL);
        }
    }

    /// Polls once whether the quiet read has ended,
    ///  without sleeping.
    ///
    /// What:
    ///      `pub fn poll_since(&mut self, after_sequence: u64, quiet: Duration, start: Instant, timeout: Duration) -> Result<Option<Vec<SpeechRecord>>>`.
    ///  Returns `Some(records)` when at least `quiet` has passed since `start`,
    ///  no message is active,
    ///  and no event arrived for `quiet`;
    ///  `None` while waiting;
    ///  and an error when a helper exited or `start + timeout` passed.
    /// Why:
    ///       The control socket's speech read runs on the compositor event loop timer,
    ///  which must not block while it waits for quiet.
    ///
    /// # Errors
    ///
    /// Fails when a helper exited,
    ///  when the event log is unreadable,
    ///  when the timeout is too large,
    ///  or when the quiet period is not reached within `timeout`.
    pub fn poll_since(
        &mut self,
        after_sequence: u64,
        quiet: Duration,
        start: Instant,
        timeout: Duration,
    ) -> Result<Option<Vec<SpeechRecord>>> {
        let deadline = start
            .checked_add(timeout)
            .context("the speech read timeout is too large")?;
        let quiet_milliseconds = u64::try_from(quiet.as_millis()).unwrap_or(u64::MAX);
        self.ensure_running()?;
        let events = read_log_events(&self.record_file)?;
        let messages = assemble_messages(&events)?;
        let (records, active) = records_from_messages(&messages, after_sequence);
        let last_activity_ms = events
            .iter()
            .filter_map(|event| match event {
                SpeechLogEvent::Ready {
                    ..
                }
                | SpeechLogEvent::Error {
                    ..
                } => return None,
                SpeechLogEvent::Begin {
                    at_ms,
                    ..
                }
                | SpeechLogEvent::End {
                    at_ms,
                    ..
                }
                | SpeechLogEvent::Stop {
                    at_ms,
                    ..
                } => return Some(*at_ms),
            })
            .max();
        let now_ms = current_unix_milliseconds();
        let quiet_since_event = last_activity_ms.is_none_or(|last| {
            return now_ms.saturating_sub(last) >= quiet_milliseconds;
        });
        let waited_minimum = start.elapsed() >= quiet;
        if !active && quiet_since_event && waited_minimum {
            return Ok(Some(records));
        }
        let now = Instant::now();
        if now >= deadline {
            bail!(
                "speech read after sequence {after_sequence} timed out after {timeout:?}: active={active}, quiet={quiet:?}, last_activity_ms={last_activity_ms:?}",
            );
        }
        return Ok(None);
    }

    /// Reads the highest speech sequence number recorded so far,
    ///  including an utterance still in progress.
    ///
    /// What:
    ///      `pub fn latest_sequence(&mut self) -> Result<u64>`.
    ///  Returns `0` when the log has no messages yet.
    /// Why:
    ///       A new AT Driver session starts its event cursor here so older speech is not replayed,
    ///  while speech that starts after the session still becomes an event.
    ///
    /// # Errors
    ///
    /// Fails when a speech helper exited or the record log is unreadable.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// function latestSequence(): number {
    ///   this.ensureRunning();
    ///   const messages = assembleMessages(readLogEvents(this.recordFile));
    ///   return messages.at(-1)?.sequence ?? 0;
    /// }
    /// ```
    pub fn latest_sequence(&mut self) -> Result<u64> {
        self.ensure_running()?;
        let events = read_log_events(&self.record_file)?;
        let messages = assemble_messages(&events)?;
        let mut latest: u64 = 0;
        for message in &messages {
            if message.sequence > latest {
                latest = message.sequence;
            }
        }
        return Ok(latest);
    }
}
