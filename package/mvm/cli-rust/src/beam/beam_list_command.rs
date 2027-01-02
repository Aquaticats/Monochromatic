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

/// Import who asked for a command.
/// What:
///     `WhoAsked` holds the caller's environment.
///     Its sibling is this process's own value for commands not moved yet.
/// Why:
///     The configured Beam command and its limits come from the caller's environment.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // package/who-asked-for-a-command/core-rust/src/lib.rs
/// ```
use monochromatic_who_asked_for_a_command::WhoAsked;

/// Import the shared program runner and its command reader.
/// What:
///     `run_program_for` starts one configured program with who asked's environment and deadline,
///     `command_from_variable_for` reads the JSON array a tool variable in who asked's environment holds,
///     `missing_program_sentence` builds today's two-line missing-program sentence,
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
use crate::starting_programs_and_ssh::running_a_program_with_a_deadline::{
    ProgramAnswer,
    command_from_variable_for,
    missing_program_sentence,
    run_program_for,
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
pub(crate) const BEAM_REMEDY: &str = "The beam backend needs the Beam CLI (`beam`) on PATH, or MVM_BEAM_COMMAND set to a JSON array naming it (for example [\"beam\"]).";

/// Longest one Beam listing may take before mvm kills it,
/// copied from `LIST_TIMEOUT_MS` in `package/mvm/cli/src/backend/beam/machine-presence.ts:46`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const LIST_TIMEOUT_MS = 60_000;
/// ```
pub(crate) const LIST_TIMEOUT_MS: u64 = 60_000;

/// Environment variable overriding `LIST_TIMEOUT_MS`.
/// Holds milliseconds,
/// mirroring today's `LIST_TIMEOUT_ENV` in `package/mvm/cli/src/backend/beam/machine-presence.ts`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const LIST_TIMEOUT_ENV = 'MVM_BEAM_LIST_TIMEOUT_MS';
/// ```
const LIST_TIMEOUT_ENV: &str = "MVM_BEAM_LIST_TIMEOUT_MS";

/// Read one listing's deadline from who asked's environment or today's default.
/// What:
///     `pub(crate) fn list_timeout_ms(who: &WhoAsked) -> u64`.
///     It answers the positive whole number `MVM_BEAM_LIST_TIMEOUT_MS` in who asked's environment holds,
///     or `LIST_TIMEOUT_MS`.
///     Its sibling is today's `beamListTimeoutMs`.
/// Why:
///     A test that cannot wait a real minute sets the bound to two seconds for both programs,
///     and two commands in one server keep their own bounds.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function beamListTimeoutMs(who): number { const configured = Math.trunc(Number(who.environment.get('MVM_BEAM_LIST_TIMEOUT_MS') ?? '')); return Number.isFinite(configured) && configured > 0 ? configured : 60_000; }
/// ```
pub(crate) fn list_timeout_ms(who: &WhoAsked) -> u64 {
    return crate::reading_words_and_printing::positive_milliseconds_from_the_environment::positive_milliseconds_for(who, LIST_TIMEOUT_ENV, LIST_TIMEOUT_MS);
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
///     `pub(crate) fn parse_beam_command(who: &WhoAsked) -> Option<BeamCommand>` answers the executable
///     and its leading arguments from who asked's environment,
/// or nothing when the variable is malformed.
///     Its sibling is today's `beamCommand`.
/// Why:
///     A malformed variable is handed over before anything changes,
/// and the same words then reach every call.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function parseBeamCommand(who): BeamCommand | undefined { const [executable, ...leading] = beamCommand(who); return { executable, leading }; }
/// ```
pub(crate) fn parse_beam_command(who: &WhoAsked) -> Option<BeamCommand> {
    // What: the configured executable and leading words, or nothing when the variable is malformed.
    // Why:  a malformed variable is handed over to today's precise refusal.
    let (executable, leading) = command_from_variable_for(who, BEAM_COMMAND_ENV, "beam")?;
    return Some(BeamCommand {
        executable,
        leading,
    });
}

/// Run one Beam call with a chosen deadline and answer its result or today's failure text.
/// What:
///     `pub(crate) fn run_with` passes the call's own words after `--no-input --json`
///     and starts Beam with who asked's environment and folder,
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
    who: &WhoAsked,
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
    return match run_program_for(
        who,
        command_words.executable.as_str(),
        command_words.leading.as_slice(),
        words.as_slice(),
        &[],
        Option::None,
        Some(deadline_ms),
    ) {
        // Beam answered; its streams and status are ready for today's parser.
        Ok(answer) => Ok(answer),
        // A missing program gets today's missing-program sentence.
        Err(error) if error.kind() == ErrorKind::NotFound => Err(missing_program_sentence(
            command_words.executable.as_str(),
            BEAM_REMEDY,
        )),
        // Any other start failure keeps the operating system's own words.
        Err(error) => Err(error.to_string()),
    };
}

/// Run one Beam listing call,
/// or ask for a hand-over.
/// What:
///     `pub(crate) fn run_listing(who: &WhoAsked) -> Option<ProgramAnswer>` reads the configured Beam command,
///     starts it with today's words and deadline and answers its result.
///     Its sibling is today's `listBeamMachines`.
/// Why:
///     The dispatcher needs either one complete answer or a hand-over before Beam starts.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function listBeamMachines() { const command = beamCommand(); return runBeam(command, ['vm', 'list'], 60_000); }
/// ```
pub(crate) fn run_listing(who: &WhoAsked) -> Option<ProgramAnswer> {
    // What: the configured Beam command, or nothing when the variable is malformed.
    // Why:  a malformed command variable is handed over to today's precise refusal.
    let command_words: BeamCommand = parse_beam_command(who)?;
    // What: the one listing call, with any start failure handed over.
    // Why:  today's program prints the precise refusal.
    return run_with(who, &command_words, &["vm", "list"], list_timeout_ms(who)).ok();
}
