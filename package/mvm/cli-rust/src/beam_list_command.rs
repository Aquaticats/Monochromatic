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

/// Import the shared program runner and its command reader.
/// What:
///     `run_program` starts one configured program with its words and deadline,
///     `command_from_variable` reads the JSON array a tool variable holds,
///     and `ProgramAnswer` holds one run's streams and status.
///     Their sibling is the TypeScript `BeamAnswer` type,
/// which also carries a signal name the listing never reads.
/// Why:
///     Beam's listing shares the process start and deadline handling with Podman's and libvirt's.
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

/// Environment variable naming the command that runs Beam,
/// as a JSON array of non-empty strings.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const BEAM_COMMAND_ENV = 'MVM_BEAM_COMMAND';
/// ```
const BEAM_COMMAND_ENV: &str = "MVM_BEAM_COMMAND";

/// Longest one Beam listing may take before mvm kills it,
/// copied from `LIST_TIMEOUT_MS` in `package/mvm/cli/src/backend/beam/machine-presence.ts:46`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const LIST_TIMEOUT_MS = 60_000;
/// ```
const LIST_TIMEOUT_MS: u64 = 60_000;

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
    // What: the configured executable and its leading words, or nothing when the variable is malformed.
    // Why:  a malformed command variable is handed over to today's precise refusal before Beam starts.
    let (executable, leading) = command_from_variable(BEAM_COMMAND_ENV, "beam")?;
    return run_program(
        executable.as_str(),
        leading.as_slice(),
        &["--no-input", "--json", "vm", "list"],
        &[],
        Some(LIST_TIMEOUT_MS),
    );
}
