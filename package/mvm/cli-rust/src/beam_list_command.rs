//! What:
//!     Runs Beam calls with today's configured command,
//!     words and deadlines.
//! Why:
//!     Beam's listing is one `beam vm list` call,
//!     and Beam's destroy runs the listing,
//!     template listing and delete with the same command and today's limits.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // package/mvm/cli/src/backend/beam-command-runner.ts, beam-configuration.ts and machine-presence.ts
//! ```

/// Import the shared program runner and its command reader.
/// What:
///     `run_program` starts one configured program with its words and deadline,
///     `command_from_variable` reads the JSON array a tool variable holds,
///     and `ProgramAnswer` holds one run's streams and status.
///     Their sibling is the TypeScript `BeamAnswer` type,
/// which also carries a signal name this crate never reads.
/// Why:
///     Beam's calls share the process start and deadline handling with Podman's and libvirt's.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { runBeam } from './backend/beam-command-runner.ts';
/// ```
use crate::running_a_program_with_a_deadline::{
    ProgramAnswer,
    command_from_variable,
    run_program,
};

/// Import the error kind that names a missing program.
/// What:
///     `ErrorKind::NotFound` is the standard library's name for a path with no entry.
///     Its sibling `ErrorKind::PermissionDenied` names a program that exists but may not run.
/// Why:
///     Beam's destroy prints today's missing-program sentence only for `NotFound`,
/// and quotes another start failure as it is.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: error.code === 'ENOENT'.
/// ```
use std::io::ErrorKind;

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

/// Build today's missing-program sentence for one configured executable.
/// What:
///     `fn missing_program_sentence(executable: &str) -> String` answers the two lines
///     `ExecutableNotFoundError` builds for a name not found or a path that does not exist.
///     Its sibling is `run_with`,
///which returns it when a call cannot start.
/// Why:
///     `mvm --backend beam destroy` prints today's words without starting Node,
///     and the first failure of a Beam call is this sentence.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function missingProgramSentence(executable: string): string { return executable.includes('/') ? `The executable ${executable} does not exist, so nothing ran.\n${BEAM_REMEDY}` : `The executable \`${executable}\` was not found in any directory of PATH, so nothing ran.\n${BEAM_REMEDY}`; }
/// ```
pub(crate) fn missing_program_sentence(executable: &str) -> String {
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
    pub(crate) executable: String,
    /// Arguments placed before today's own words.
    pub(crate) leading: Vec<String>,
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
    // What: the configured executable and leading words, or nothing when the variable is malformed.
    // Why:  a malformed variable is handed over to today's precise refusal.
    let (executable, leading) = command_from_variable(BEAM_COMMAND_ENV, "beam")?;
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
///     A listing asks for one call,
/// and a destroy asks for a listing,
/// a template listing and a delete with two different deadlines.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function runWith(command, args, deadlineMs) { return await runBeam({ args, deadlineMs }); }
/// ```
pub(crate) fn run_with(
    command_words: &BeamCommand,
    args: &[&str],
    deadline_ms: u64,
) -> Result<ProgramAnswer, String> {
    // What: every word after the executable: today's fixed Beam options then the call's own words.
    // Why:  today's `runBeam` adds `--no-input --json` before every subcommand.
    let mut words: Vec<&str> = Vec::with_capacity(args.len() + 2);
    words.push("--no-input");
    words.push("--json");
    words.extend_from_slice(args);
    return match run_program(
        command_words.executable.as_str(),
        command_words.leading.as_slice(),
        words.as_slice(),
        &[],
        Some(deadline_ms),
    ) {
        // Beam answered; its streams and status are ready for today's parser.
        Ok(answer) => Ok(answer),
        // A missing program gets today's missing-program sentence.
        Err(error) if error.kind() == ErrorKind::NotFound => {
            Err(missing_program_sentence(command_words.executable.as_str()))
        }
        // Any other start failure keeps the operating system's own words.
        Err(error) => Err(error.to_string()),
    };
}

/// Run one Beam listing call,
/// or ask for a hand-over.
/// What:
///     `pub(crate) fn run_listing() -> Option<ProgramAnswer>` reads the configured Beam command,
///     starts it with today's words and deadline and answers its result.
///     Its sibling is today's `listBeamMachines`.
/// Why:
///     The dispatcher needs either one complete answer or a hand-over before Beam starts.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function listBeamMachines() { const command = beamCommand(); return runBeam(command, ['vm', 'list'], 60_000); }
/// ```
pub(crate) fn run_listing() -> Option<ProgramAnswer> {
    // What: the configured Beam command, or nothing when the variable is malformed.
    // Why:  a malformed command variable is handed over to today's precise refusal.
    let command_words: BeamCommand = parse_beam_command()?;
    // What: the one listing call, with any start failure handed over.
    // Why:  today's program prints the precise refusal.
    return run_with(&command_words, &["vm", "list"], LIST_TIMEOUT_MS).ok();
}
