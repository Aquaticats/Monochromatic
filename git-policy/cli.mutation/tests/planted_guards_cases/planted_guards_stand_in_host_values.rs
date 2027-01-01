//! Typed recorded stand-in responses and outcome builders for planted guard fixture replay.
//!
//! What:
//!  Parses one case's recorded start and failure responses and maps them to command outcomes.
//! Why:
//!  The host module stays under the file size limit while both files share these record shapes.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // recorded response parsing helpers
//! ```

/// Import the shared captured command outcome record.
///
/// What:
///     `CommandOutcome` holds status,
///     signal name and both captured streams.
///     Its sibling a tuple would hide which field is the signal.
/// Why:
///     recorded stand-in responses become the same outcome type the production host returns.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type CommandOutcome = { status?: number; signal?: string; stdout: string; stderr: string };
/// ```
use git_policy_cli_container_tests::base_image_command_process::CommandOutcome;
/// Import parsed JSON values for reading recorded response fields.
///
/// What:
///     `Value` reads status,
///     signal and stream fields from the fixture.
///     Its sibling a typed struct would duplicate the fixture schema in test code.
/// Why:
///     scenarios arrive as parsed JSON records.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// Record<string, unknown>
/// ```
use serde_json::Value;

/// One recorded container start response.
///
/// What:
///     `RecordedStartResponse` stores optional status,
///     optional signal name and both output streams.
///     Its sibling re-reading JSON on every start would repeat parsing.
/// Why:
///     the stand-in returns the recorded response for each container index.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type StartResponse = { status?: number; signal?: string; stdout: string; stderr: string };
/// ```
#[derive(Clone, Debug)]
pub struct RecordedStartResponse {
    /// Exit status when the stand-in exits by itself.
    pub status: Option<i32>,
    /// Signal name when the stand-in simulates a signaled exit.
    pub signal: Option<String>,
    /// Captured standard output.
    pub stdout: String,
    /// Captured standard error.
    pub stderr: String,
}

/// One recorded nonzero command response for a named action.
///
/// What:
///     `RecordedFailure` stores optional status,
///     optional signal and both streams.
///     Its sibling reusing `CommandOutcome` would omit the default status of one.
/// Why:
///     scenario injection can refuse create,
///     copy,
///     start or removal.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Failure = { status?: number; signal?: string; stdout?: string; stderr?: string };
/// ```
#[derive(Clone, Debug)]
pub struct RecordedFailure {
    /// Exit status,
    /// defaulting to one when a nonzero status is absent.
    pub status: Option<i32>,
    /// Signal name when the failure simulates a signal.
    pub signal: Option<String>,
    /// Captured standard output.
    pub stdout: String,
    /// Captured standard error.
    pub stderr: String,
}

/// Parse one optional status number from a JSON value.
///
/// What:
///     `status_of` converts a whole JSON number into `i32` when present.
///     Its sibling a required number would reject a signal-only response.
/// Why:
///     signaled transitions omit status.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// value.status === undefined ? undefined : Number(value.status)
/// ```
pub fn status_of(value: &Value) -> Option<i32> {
    // What: Read the optional integer and convert it to the narrower status type.
    // Why:  CommandOutcome stores exit status as Option<i32>.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return value.status;
    // ```
    return value
        .get("status")
        .and_then(Value::as_i64)
        .map(|number| return number as i32);
}

/// Parse one optional signal name from a JSON value.
///
/// What:
///     `signal_of` clones a signal text when present.
///     Its sibling returning a borrowed slice would tie it to the fixture value.
/// Why:
///     command outcomes own their optional signal name.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// value.signal ?? undefined
/// ```
pub fn signal_of(value: &Value) -> Option<String> {
    // What: Read and own the optional signal text.
    // Why:  The recorded response outlives the borrowed fixture lookup.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return value.signal;
    // ```
    return value
        .get("signal")
        .and_then(Value::as_str)
        .map(String::from);
}

/// Read one stdout or stderr field,
/// defaulting to empty text.
///
/// What:
///     `stream_of` returns the string at `key` or an empty owned string.
///     Its sibling a required field would reject a response that only names a status.
/// Why:
///     recorded responses may omit either output stream.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// value[key] ?? ''
/// ```
pub fn stream_of(
    value: &Value,
    key: &str,
) -> String {
    // What: Borrow optional text and copy it into an owned string.
    // Why:  The command outcome keeps the stream after lookup.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return value[key] ?? '';
    // ```
    return value
        .get(key)
        .and_then(Value::as_str)
        .unwrap_or("")
        .to_string();
}

/// Parse one recorded start response object.
///
/// What:
///     `start_response_of` reads status,
///     signal and both streams from a JSON object.
///     Its sibling returning the raw JSON value would re-read fields per start.
/// Why:
///     start responses are indexed once when the stand-in is built.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// { status: value.status, signal: value.signal, stdout: value.stdout ?? '', stderr: value.stderr ?? '' }
/// ```
pub fn start_response_of(value: &Value) -> RecordedStartResponse {
    // What: Build the typed response from the four optional fields.
    // Why:  The stand-in returns this response when the container starts.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return { status: value.status, signal: value.signal, stdout: value.stdout ?? '', stderr: value.stderr ?? '' };
    // ```
    return RecordedStartResponse {
        status: status_of(value),
        signal: signal_of(value),
        stdout: stream_of(value, "stdout"),
        stderr: stream_of(value, "stderr"),
    };
}

/// Parse one recorded failure response object.
///
/// What:
///     `failure_of` reads status,
///     signal and both streams for a refused command.
///     Its sibling reusing start responses would hide the default status one.
/// Why:
///     command failure injection answers with the recorded nonzero outcome.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// { status: value.status ?? 1, signal: value.signal, stdout: value.stdout ?? '', stderr: value.stderr ?? '' }
/// ```
pub fn failure_of(value: &Value) -> RecordedFailure {
    // What: Build the typed failure response from the fixture object.
    // Why:  The stand-in returns it before performing the normal action.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return { status: value.status, signal: value.signal, stdout: value.stdout ?? '', stderr: value.stderr ?? '' };
    // ```
    return RecordedFailure {
        status: status_of(value),
        signal: signal_of(value),
        stdout: stream_of(value, "stdout"),
        stderr: stream_of(value, "stderr"),
    };
}

/// Build a captured nonzero command outcome from one recorded failure.
///
/// What:
///     `outcome_of_failure` maps a failure record to a `CommandOutcome`,
///     using status one when no status or signal is given.
///     Its sibling preserving both status and signal would disagree with Node's killed-child shape.
/// Why:
///     a simulated signal leaves status absent and a nonzero exit keeps its code.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// { status: failure.signal === undefined ? (failure.status ?? 1) : undefined, signal: failure.signal, stdout: failure.stdout, stderr: failure.stderr }
/// ```
pub fn outcome_of_failure(failure: &RecordedFailure) -> CommandOutcome {
    // What: Choose missing status when a signal ended the simulated command.
    // Why:  Node reports no exit status for a signaled child.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const status = failure.signal === undefined ? (failure.status ?? 1) : undefined;
    // ```
    let status: Option<i32> = if failure.signal.is_some() {
        None
    } else {
        Some(failure.status.unwrap_or(1))
    };
    // What: Return the captured outcome with the failure's streams.
    // Why:  run_podman formats allow-failure refusals from these fields.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return { status, signal: failure.signal, stdout: failure.stdout, stderr: failure.stderr };
    // ```
    return CommandOutcome {
        status,
        signal: failure.signal.clone(),
        stdout: failure.stdout.clone(),
        stderr: failure.stderr.clone(),
    };
}

/// Build a successful captured outcome with empty streams.
///
/// What:
///     `success_outcome` returns status zero and no signal.
///     Its sibling requiring a stdout argument would add noise for empty-success calls.
/// Why:
///     copy,
///     removal and many start answers exit zero with empty output.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// { status: 0, signal: undefined, stdout: '', stderr: '' }
/// ```
pub fn success_outcome() -> CommandOutcome {
    // What: Construct the zero-status outcome with empty streams.
    // Why:  Several recorded actions succeed silently.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return { status: 0, signal: undefined, stdout: '', stderr: '' };
    // ```
    return CommandOutcome {
        status: Some(0),
        signal: None,
        stdout: String::new(),
        stderr: String::new(),
    };
}

/// Build a captured refusal outcome with status one and one stderr sentence.
///
/// What:
///     `refusal_outcome` builds a nonzero outcome carrying a deterministic stand-in stderr line.
///     Its sibling panicking would stop the test instead of exercising the runner's refusal path.
/// Why:
///     malformed recordings and missing recorded files answer as refused Podman commands.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// { status: 1, signal: undefined, stdout: '', stderr }
/// ```
pub fn refusal_outcome(stderr: &str) -> CommandOutcome {
    // What: Return a one-status outcome with the given stderr text.
    // Why:  The runner formats it as a Podman refusal.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return { status: 1, signal: undefined, stdout: '', stderr };
    // ```
    return CommandOutcome {
        status: Some(1),
        signal: None,
        stdout: String::new(),
        stderr: String::from(stderr),
    };
}
