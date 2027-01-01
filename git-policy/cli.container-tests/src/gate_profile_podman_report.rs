//! What:
//!  Reading podman's reported security settings and the injectable podman query seam.
//! Why:
//!  The gate refuses a report it cannot read in podman's own printed words,
//!  and tests need to run the container profile writer without a real podman or host change.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // async function reportedSecurity({ environment }) { ... }
//! ```

/// Import the podman query constants and deadline.
///
/// What:
///     `CAPTURE_LIMIT_BYTES`,
///     `PODMAN_PROGRAM` and `PODMAN_QUERY_DEADLINE_MILLISECONDS` size the production runner.
///     Its sibling hardcoding each number would let the runner drift from the constants.
/// Why:
///     `PlainPodmanSecurity::new` builds the production query from these values.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // const command = 'podman'; const deadlineMilliseconds = 60_000;
/// ```
use crate::gate_profile_constants::{
    CAPTURE_LIMIT_BYTES,
    PODMAN_PROGRAM,
    PODMAN_QUERY_DEADLINE_MILLISECONDS,
};
/// Import the refusal type.
///
/// What:
///     `GateProfileError` carries the reported-security refusal branches.
///     Its sibling returning a boolean would lose the reason.
/// Why:
///     The gate refuses unreadable or wrongly shaped podman output.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // throw new NativeVerificationError(...)
/// ```
use crate::gate_profile_error::GateProfileError;
/// Import the ordered JSON value the parsed report holds.
///
/// What:
///     `GateProfileJson` is the parsed document the field checks inspect.
///     Its sibling `serde_json::Value` would sort keys,
///     which this read does not need.
/// Why:
///     `parsed_json` returns this value.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // JSON.parse(printed)
/// ```
use crate::gate_profile_ordered_json::GateProfileJson;
/// Import the command runner this production reporter calls.
///
/// What:
///     `run_podman_security_command` starts podman through the shared supervisor.
///     Its sibling calling `Command::output` would wait with no bound.
/// Why:
///     Production podman queries use the shared bounded runner.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // runCommand({ command: 'podman', args, capture: true, deadlineMilliseconds, env })
/// ```
use crate::gate_profile_podman_command::run_podman_security_command;
/// Import the parse answer record.
///
/// What:
///     `ParsedJson` distinguishes a parsed value from an unread text with a parser message.
///     Its sibling matching a raw `Result` would need the same two branches.
/// Why:
///     The read refusal appends the parser's message when there is one.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // type ParsedJson = { kind: 'read' } | { kind: 'unread'; said?: string };
/// ```
use crate::gate_profile_records::ParsedJson;
/// Import the parsed-security record.
///
/// What:
///     `ReportedSecurity` holds the optional enabled flag and profile path.
///     Its sibling reading those fields inline would repeat the option rules.
/// Why:
///     The container profile writer reads both fields from this record.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // type ReportedSecurity = { seccompEnabled?: boolean; seccompProfilePath?: string };
/// ```
use crate::gate_profile_records::ReportedSecurity;
/// Import the JSON parser and the report shape check.
///
/// What:
///     `parsed_json` reads the printed text and `is_reported_security` validates its types.
///     Its sibling parsing directly here would duplicate the parser's answer handling.
/// Why:
///     Each refusal names either the parser's message or the printed text.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // parsedJson(printed); isReportedSecurity(value)
/// ```
use crate::gate_profile_rule_shapes::{
    is_reported_security,
    parsed_json,
};
/// Import the ECMAScript whitespace trimmer.
///
/// What:
///     `trim_javascript_whitespace` removes the whitespace `String.prototype.trim` removes.
///     Its sibling Rust `str::trim` trims a different set for U+0085 and U+FEFF.
/// Why:
///     The TypeScript trims podman's printed output with JavaScript rules.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // reported.stdout.trim()
/// ```
use monochromatic_javascript_text::trim_javascript as trim_javascript_whitespace;
/// Import the duration type for the injected ceiling.
///
/// What:
///     `Duration` holds the injected wait span;
///     its sibling `Instant` is a clock reading.
/// Why:
///     Tests shorten the production ceiling through the constructor seam.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // const deadline = 60_000;
/// ```
use std::time::Duration;

/// One injectable podman security query seam.
///
/// What:
///     `PodmanSecurityReporter` answers the raw standard output text or a query refusal.
///     Its sibling a concrete function cannot be scripted without a real podman process.
/// Why:
///     Production uses the real bounded podman runner and fixture tests can supply output.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// interface PodmanSecurityReporter { report(environment): Promise<string>; }
/// ```
pub trait PodmanSecurityReporter {
    /// Run one podman security query and return its standard output.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// report(environment: NodeJS.ProcessEnv | undefined): Promise<string>
    /// ```
    fn report(
        &self,
        environment: Option<&[(String, String)]>,
    ) -> Result<String, GateProfileError>;
}

/// The production runner that starts the podman program directly.
///
/// What:
///     `PlainPodmanSecurity` holds the program word,
///     wait ceiling and capture limit.
///     Its sibling a bare `podman` call would hardcode the program and cannot be pointed at a stand-in.
/// Why:
///     Production uses `podman` at the captured bound and tests inject a native stand-in program.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const reporter = { program: 'podman', ceiling: 60_000, captureLimitBytes: 67_108_864 };
/// ```
#[derive(Clone, Debug)]
pub struct PlainPodmanSecurity {
    /// The program word or path to start;
    /// `podman` in production.
    program: String,
    /// The wait ceiling for one query.
    ceiling: Duration,
    /// The byte limit one output stream may produce.
    capture_limit_bytes: usize,
}

/// Constructors for the production podman runner and its test seams.
impl PlainPodmanSecurity {
    /// Build the production podman runner with the captured deadline and capture limit.
    ///
    /// What:
    ///     returns a runner for `podman` with the exported constants.
    /// Why:
    ///     Callers do not repeat the captured constants.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// new PlainPodmanSecurity('podman', 60_000, 67_108_864)
    /// ```
    pub fn new() -> Self {
        // What: `Self { ... }` constructs the runner struct once.
        // Why:  the production runner needs no caller input.
        return Self {
            // What: `to_string` allocates the owned program word from the borrowed constant.
            // Why:  the runner struct owns its program field.
            program: PODMAN_PROGRAM.to_string(),
            // What: `Duration::from_millis` turns the exported bound into a span.
            // Why:  the shared wait takes a span.
            ceiling: Duration::from_millis(PODMAN_QUERY_DEADLINE_MILLISECONDS),
            capture_limit_bytes: CAPTURE_LIMIT_BYTES,
        };
    }

    /// Build a runner that starts another program at the production limits.
    ///
    /// What:
    ///     returns a runner whose program is the injected path or word.
    /// Why:
    ///     A test points the runner at a native stand-in program without a real podman.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// new PlainPodmanSecurity(program, 60_000, 67_108_864)
    /// ```
    pub fn with_program(program: &str) -> Self {
        // What: `new` supplies the production ceiling and capture limit.
        // Why:  only the program word changes.
        let mut runner: Self = Self::new();
        // What: `to_string` allocates the borrowed program into the owned field.
        // Why:  the runner outlives the borrowed constructor argument.
        runner.program = program.to_string();
        return runner;
    }

    /// Build a runner with injected program,
    /// ceiling and capture limit.
    ///
    /// What:
    ///     the ceiling and capture limit let a control exercise the deadline and overflow branches
    ///     without waiting a minute or writing 64 MiB;
    ///     its sibling `with_program` keeps the production limits.
    /// Why:
    ///     Those two refusal branches must be shown to fail while staying cheap.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// function runnerForTest(program, ceiling, captureLimitBytes) { ... }
    /// ```
    pub fn with_program_and_limits(
        program: &str,
        ceiling: Duration,
        capture_limit_bytes: usize,
    ) -> Self {
        // What: `to_string` allocates the injected program word.
        // Why:  the returned runner owns its program field.
        return Self {
            program: program.to_string(),
            ceiling,
            capture_limit_bytes,
        };
    }
}

/// Use the production runner when a default value is asked for.
impl Default for PlainPodmanSecurity {
    /// Build the production podman runner.
    fn default() -> Self {
        return Self::new();
    }
}

/// Run the production podman query when a reporter is asked for its answer.
impl PodmanSecurityReporter for PlainPodmanSecurity {
    /// Run one bounded podman security query.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// runPodmanSecurityCommand({ program, environment, ceiling, captureLimitBytes })
    /// ```
    fn report(
        &self,
        environment: Option<&[(String, String)]>,
    ) -> Result<String, GateProfileError> {
        return run_podman_security_command(
            self.program.as_str(),
            environment,
            self.ceiling,
            self.capture_limit_bytes,
        );
    }
}

/// Read and validate podman's reported security settings.
///
/// What:
///     trims the reported text,
///     parses it as ordered JSON,
///     refuses unread or wrongly shaped reports in podman's printed words,
///     and extracts the optional flag and profile path.
///     Its sibling reading fields before validation would accept wrong types.
/// Why:
///     The gate needs the host profile path only when podman reports a filter.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function reportedSecurity({ environment }) {
///   const reported = await runCommand({ command: 'podman', args: ['info', '--format', '{{json .Host.Security}}'], capture: true, deadlineMilliseconds: 60000, env: environment });
///   const printed = reported.stdout.trim();
///   const read = parsedJson(printed);
///   if (read.kind === 'unread') throw new NativeVerificationError(`podman reported its security settings in a form this gate cannot read: ${printed} (${read.said ?? ''})`);
///   if (!isReportedSecurity(read.value)) throw new NativeVerificationError(`podman reported its security settings in a form this gate cannot read: ${printed}`);
///   return read.value;
/// }
/// ```
pub fn reported_security(
    reporter: &dyn PodmanSecurityReporter,
    environment: Option<&[(String, String)]>,
) -> Result<ReportedSecurity, GateProfileError> {
    let stdout: String = reporter.report(environment)?;
    let printed: &str = trim_javascript_whitespace(stdout.as_str());
    let read: ParsedJson = parsed_json(printed);
    let value: GateProfileJson = match read {
        ParsedJson::Read(found) => found,
        ParsedJson::Unread(said) => {
            // What: `Err` returns the unread-report refusal with printed text and parser message.
            // Why:  the TypeScript message appends the parser's words in parentheses.
            return Err(GateProfileError::PodmanSecurityNotJson {
                printed: printed.to_string(),
                said,
            });
        }
    };
    if !is_reported_security(&value) {
        // What: `Err` returns the wrong-shape refusal with the printed text alone.
        // Why:  the TypeScript message omits the parser parenthesis for this branch.
        return Err(GateProfileError::PodmanSecurityNotReport {
            printed: printed.to_string(),
        });
    }
    let seccomp_enabled: Option<bool> = match value.member("seccompEnabled") {
        Some(GateProfileJson::Bool(flag)) => Some(*flag),
        _ => None,
    };
    let seccomp_profile_path: Option<String> = match value.member("seccompProfilePath") {
        Some(GateProfileJson::String(path)) => Some(path.clone()),
        _ => None,
    };
    // What: `Ok` wraps the two optional report fields as the reported security record.
    // Why:  the caller branches on whether the flag is true and reads the path only then.
    return Ok(ReportedSecurity {
        seccomp_enabled,
        seccomp_profile_path,
    });
}
