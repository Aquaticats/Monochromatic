//! What:
//!     Runs one Beam listing command with today's words,
//!     environment and deadline.
//! Why:
//!     One listing is one `beam vm list` call with the same limit and stream capture today's program uses.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // package/mvm/cli/src/backend/beam-command-runner.ts, beam-configuration.ts and machine-presence.ts
//! ```

/// Import the JSON value type that parses the Beam command variable.
/// What:
///     `Value` is one JSON value of any shape.
///     Its sibling is a typed `Vec<String>`,
/// which refuses every other shape with its own error message.
/// Why:
///     Today's parser accepts only a JSON array of non-empty strings and hands every other value to today's refusal.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: JSON.parse(text).
/// ```
use serde_json::Value;

/// Import the environment reader for the beam command.
/// What:
///     `std::env::var` reads one variable's text value.
///     Its sibling `var_os` reads a value that need not be UTF-8 text.
/// Why:
///     The command and its leading words come from the same variable today's program reads.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: process.env.
/// ```
use std::env;

/// Import the standard-input kind.
/// What:
///     `Stdio::null` gives a child an empty standard input.
///     Its sibling `Stdio::piped` opens a pipe,
/// which `output` sets for both output streams itself.
/// Why:
///     Beam is asked with no standard input.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: spawn(..., { stdio: ['ignore', 'pipe', 'pipe'] }).
/// ```
use std::process::Stdio;

/// Import the span type that names the listing ceiling.
/// What:
///     `Duration` is a length of time.
///     Its sibling `Instant` is a moment on the clock.
/// Why:
///     One listing may run at most today's sixty seconds.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: AbortSignal.timeout(60_000).
/// ```
use std::time::Duration;

/// Import the process builder that can be given up at a deadline.
/// What:
///     tokio's `Command` starts a program whose `output` is awaited.
///     Its sibling `std::process::Command` blocks until the program ends and knows no deadline.
/// Why:
///     Linux,
/// macOS and Windows give this one call the same meaning.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { spawn } from 'node:child_process';
/// ```
use tokio::process::Command;

/// Environment variable naming the command that runs Beam,
/// as a JSON array of non-empty strings.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const BEAM_COMMAND_ENV = 'MVM_BEAM_COMMAND';
/// ```
const BEAM_COMMAND_ENV: &str = "MVM_BEAM_COMMAND";

/// Advice today's program prints when the Beam command cannot be started,
/// copied from `BEAM_REMEDY` in `package/mvm/cli/src/backend/beam-configuration.ts:27`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const BEAM_REMEDY = 'The beam backend needs the Beam CLI (`beam`) on PATH, or MVM_BEAM_COMMAND set to a JSON array naming it (for example ["beam"]).';
/// ```
const BEAM_REMEDY: &str = "The beam backend needs the Beam CLI (`beam`) on PATH, or MVM_BEAM_COMMAND set to a JSON array naming it (for example [\"beam\"]).";

/// Longest one Beam listing may take before mvm kills it,
/// copied from `LIST_TIMEOUT_MS` in `package/mvm/cli/src/backend/beam/machine-presence.ts:46`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const LIST_TIMEOUT_MS = 60_000;
/// ```
pub(crate) const LIST_TIMEOUT_MS: u64 = 60_000;

/// What one run of the `beam` command answered.
/// What:
///     `BeamAnswer` holds the exit status when Beam ended by itself,
///     both streams and whether the deadline ended it.
///     Its sibling is the TypeScript `BeamAnswer` type.
/// Why:
///     The parser words a failure from these fields.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type BeamAnswer = { status?: number; stdout: string; stderr: string; timedOut: boolean };
/// ```
pub(crate) struct BeamAnswer {
    /// Exit status,
    /// or nothing when a signal or the deadline ended Beam.
    pub(crate) status: Option<i32>,
    /// Everything Beam wrote on standard output.
    pub(crate) stdout: String,
    /// Everything Beam wrote on standard error.
    pub(crate) stderr: String,
    /// Whether this call's deadline ended Beam.
    pub(crate) timed_out: bool,
}

/// Tell whether a word is the `--` boundary.
/// What:
///     `fn is_double_dash_word` checks the word's spelling.
///     Its sibling is the `--verbose` check that reads words before it.
/// Why:
///     The boundary ends global-flag stripping in today's splitter.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const isDoubleDash = (word: string) => word === '--';
/// ```
fn is_double_dash_word(word: &String) -> bool {
    return word == "--";
}

/// Whether the call named `--verbose` before its `--` boundary.
/// What:
///     `fn names_verbose(words: &[String]) -> bool` checks the words before the first `--`.
///     Its sibling is today's `reportCliFailure` verbose check.
/// Why:
///     A verbose failure prints Node's inspected error,
/// which this program hands over.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const namesVerbose = (rawArgs) => rawArgs.slice(0, boundary).includes('--verbose');
/// ```
pub(crate) fn names_verbose(words: &[String]) -> bool {
    // What: the index of `--`, or the list's end when absent.
    // Why:  only words before the boundary are infrastructure flags.
    let boundary: usize = match words.iter().position(is_double_dash_word) {
        Some(index) => index,
        None => words.len(),
    };
    for word in words[..boundary].iter() {
        if word == "--verbose" {
            return true;
        }
    }
    return false;
}

/// Whether the call named `--host` before its `--` boundary.
/// What:
///     `fn names_host(words: &[String]) -> bool` checks the words before the first `--`.
///     Its sibling is today's `hostAliasForKind` refusal.
/// Why:
///     Beam refuses a host alias,
/// so the call hands over before starting Beam.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const namesHost = (rawArgs) => rawArgs.slice(0, boundary).some((w) => w === '--host' || w.startsWith('--host='));
/// ```
pub(crate) fn names_host(words: &[String]) -> bool {
    let boundary: usize = match words.iter().position(is_double_dash_word) {
        Some(index) => index,
        None => words.len(),
    };
    for word in words[..boundary].iter() {
        if word == "--host" || word.starts_with("--host=") {
            return true;
        }
    }
    return false;
}

/// Read the `beam` command and its leading arguments from the environment.
/// What:
///     `fn beam_command() -> Option<(String, Vec<String>)>` answers `beam` alone
///     when the variable is unset or empty,
///     or the parsed JSON array's first word and the rest.
///     Its sibling is today's `beamCommand` and `parseToolCommand`.
/// Why:
///     A malformed variable is handed over to today's precise refusal before Beam starts.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function beamCommand(): readonly [string, ...string[]] { ... }
/// ```
fn beam_command() -> Option<(String, Vec<String>)> {
    // What: the variable's text value, empty when unset.
    // Why:  empty means the bare `beam` name on PATH.
    let value: String = env::var(BEAM_COMMAND_ENV).unwrap_or_default();
    if value.is_empty() {
        return Some((String::from("beam"), Vec::new()));
    }
    // What: the parsed JSON array value, or nothing when it is not JSON.
    // Why:  a malformed variable is today's refusal to print.
    let parsed: Value = serde_json::from_str(value.as_str()).ok()?;
    // What: the array elements.
    // Why:  every element must be a non-empty string.
    let elements = parsed.as_array()?;
    if elements.is_empty() {
        return None;
    }
    // What: the array's words collected in order.
    // Why:  the first is the executable and the rest lead its arguments.
    let mut words: Vec<String> = Vec::with_capacity(elements.len());
    for element in elements {
        // What: this element as text, or a hand-over for any other JSON shape.
        // Why:  today's parser accepts only non-empty strings.
        let word: &str = element.as_str()?;
        if word.is_empty() {
            return None;
        }
        words.push(word.to_owned());
    }
    // What: the words split into executable and leading arguments.
    // Why:  Command::new takes only the executable.
    let mut iterator = words.into_iter();
    let executable: String = iterator.next()?;
    let leading: Vec<String> = iterator.collect();
    return Some((executable, leading));
}

/// Build today's missing-program sentence for one configured executable.
/// What:
///     `fn missing_program_sentence(executable: &str) -> String` answers the two lines
///     `ExecutableNotFoundError` builds for a name not found or a path that does not exist.
///     Its sibling is `run_beam`,
/// which returns it when a call cannot start.
/// Why:
///     `mvm --backend beam destroy` prints today's words without starting Node,
///     and the first failure of a Beam call is this sentence.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function missingProgramSentence(executable: string): string { return executable.includes('/') ? `The executable ${executable} does not exist, so nothing ran.\n${BEAM_REMEDY}` : `The executable \`${executable}\` was not found in any directory of PATH, so nothing ran.\n${BEAM_REMEDY}`; }
/// ```
fn missing_program_sentence(executable: &str) -> String {
    // What: the first line, which names the executable and whether it was a path or a word.
    // Why:  today's error class picks the wording from whether the text holds a slash.
    let first_line: String = if executable.contains('/') {
        format!("The executable {executable} does not exist, so nothing ran.")
    } else {
        format!(
            "The executable `{executable}` was not found in any directory of PATH, so nothing ran."
        )
    };
    // What: both lines joined by a newline, as today's message property holds them.
    // Why:  the command line prints this text after `mvm: `.
    return format!("{first_line}\n{BEAM_REMEDY}");
}

/// Start Beam with today's words,
/// environment and deadline and keep its answer.
/// What:
///     `fn run_beam` runs the configured executable and leading arguments,
///     then `--no-input --json` and the call's own words,
///     kills it at the deadline and answers its streams and status,
///     or the text today's program throws when it cannot start.
///     Its sibling is today's `runBeam`.
/// Why:
///     Every Beam call of the destroy command uses these exact words and limits.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function runBeam(command, args, deadlineMs) { ... }
/// ```
fn run_beam(
    command_words: &BeamCommand,
    args: &[&str],
    deadline_ms: u64,
) -> Result<BeamAnswer, String> {
    // What: the complete command builder with the executable and leading words.
    // Why:  the rest adds today's flags and null input; `output` keeps both output streams.
    let mut command: Command = Command::new(command_words.executable.as_str());
    command.args(command_words.leading.as_slice());
    command.args(["--no-input", "--json"]);
    command.args(args);
    command.stdin(Stdio::null());
    // A Beam that is given up at the deadline is killed instead of running on.
    command.kill_on_drop(true);
    // What: the loop that waits for the program and for the clock on this thread.
    // Why:  one call needs no second thread.
    let runtime: tokio::runtime::Runtime = match tokio::runtime::Builder::new_current_thread()
        .enable_all()
        .build()
    {
        Ok(built) => built,
        Err(error) => return Err(format!("{error}")),
    };
    // What: Beam's status and streams, a failed start, or the deadline.
    // Why:  today's program words the three apart.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const ended = await Promise.race([outputOf(command), deadline(deadlineMs)]);
    // ```
    let ended = runtime.block_on(async {
        return tokio::time::timeout(Duration::from_millis(deadline_ms), command.output()).await;
    });
    return match ended {
        // Beam ended by itself or by a signal; its streams are text, as Node's stream collector decodes them.
        Ok(Ok(output)) => Ok(BeamAnswer {
            status: output.status.code(),
            stdout: String::from_utf8_lossy(output.stdout.as_slice()).into_owned(),
            stderr: String::from_utf8_lossy(output.stderr.as_slice()).into_owned(),
            timed_out: false,
        }),
        // Beam could not start; a missing program gets today's missing-program sentence.
        Ok(Err(cannot_start)) => {
            if cannot_start.kind() == std::io::ErrorKind::NotFound {
                Err(missing_program_sentence(command_words.executable.as_str()))
            } else {
                Err(format!("{cannot_start}"))
            }
        }
        // The deadline ended Beam, so the parser prints today's deadline sentence.
        Err(_deadline) => Ok(BeamAnswer {
            status: None,
            stdout: String::new(),
            stderr: String::new(),
            timed_out: true,
        }),
    };
}

/// The command words one Beam call starts with.
/// What:
///     `BeamCommand` holds the executable and its leading arguments.
///     Its sibling is the parsed words from the stand-in command variable.
/// Why:
///     The runner needs both parts separately to build a `Command`,
/// and one parse feeds every call of one command line.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type BeamCommand = { executable: string; leading: string[] };
/// ```
pub(crate) struct BeamCommand {
    /// Executable name or path of Beam.
    executable: String,
    /// Arguments placed before today's own words.
    leading: Vec<String>,
}

/// Read the configured Beam command once for a command that starts Beam more than once.
/// What:
///     `pub(crate) fn parse_beam_command() -> Option<BeamCommand>` answers the executable
///     and its leading arguments,
/// or nothing when the variable is malformed.
///     Its sibling is today's `beamCommand`.
/// Why:
///     A malformed variable is handed over before anything changes,
/// and the same words then reach every call.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function parseBeamCommand(): BeamCommand | undefined { const [executable, ...leading] = beamCommand(); return { executable, leading }; }
/// ```
pub(crate) fn parse_beam_command() -> Option<BeamCommand> {
    // What: the parsed pair of executable and leading words, or nothing when the variable is malformed.
    // Why:  a malformed variable is handed over to today's precise refusal.
    let (executable, leading) = beam_command()?;
    // What: both parts kept together for every call of this command line.
    // Why:  the runner takes one parsed command.
    return Some(BeamCommand {
        executable,
        leading,
    });
}

/// Run one Beam call with a chosen deadline and answer its result or today's failure text.
/// What:
///     `pub(crate) fn run_with` passes the call's own words after `--no-input --json`
///     and hands back the answer or the sentence today's program throws when the program cannot start.
///     Its sibling is today's `runBeam` callers.
/// Why:
///     A destroy asks Beam for a listing,
/// a delete and a template listing with two different deadlines.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function runWith(command, args, deadlineMs) { return await runBeam({ args, deadlineMs }); }
/// ```
pub(crate) fn run_with(
    command_words: &BeamCommand,
    args: &[&str],
    deadline_ms: u64,
) -> Result<BeamAnswer, String> {
    return run_beam(command_words, args, deadline_ms);
}

/// Run one Beam listing call,
/// or ask for a hand-over.
/// What:
///     `pub(crate) fn run_listing() -> Option<BeamAnswer>` reads the configured Beam command,
///     starts it with today's words and deadline and answers its result.
///     Its sibling is today's `listBeamMachines`.
/// Why:
///     The dispatcher needs either one complete answer or a hand-over before Beam starts.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function listBeamMachines() { const command = beamCommand(); return runBeam(command, ['vm', 'list'], 60_000); }
/// ```
pub(crate) fn run_listing() -> Option<BeamAnswer> {
    // What: `parse_beam_command()?` unwraps the present command, or returns `None`
    // from this function when the variable is malformed or not UTF-8.
    // Why:  a malformed command variable is handed over to today's precise refusal.
    // Gotcha: `?` here is the Option operator, not a try/catch: `None` leaves the
    // whole function at once.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const command = parseBeamCommand(); if (command === undefined) return undefined;
    // ```
    let command_words: BeamCommand = parse_beam_command()?;
    // What: the one listing call, with a missing program handed over like any other start failure.
    // Why:  today's program prints the precise refusal.
    return match run_with(&command_words, &["vm", "list"], LIST_TIMEOUT_MS) {
        Ok(answer) => Some(answer),
        Err(_cannot_start) => None,
    };
}
