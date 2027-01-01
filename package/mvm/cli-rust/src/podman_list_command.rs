//! What:
//!     Runs one Podman container-listing command with today's words,
//!     environment and deadline.
//! Why:
//!     One listing is one `podman ps --all --filter label=mvm=true --format json` call with the same limit,
//!     stream capture and command variable today's program uses.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // package/mvm/cli/src/backend/podman/runner.ts, config.ts and lifecycle.ts
//! ```

/// Import the shared program runner and its command reader.
/// What:
///     `run_program` starts one configured program with its words and deadline,
///     `command_from_variable` reads the JSON array a tool variable holds,
///     and `ProgramAnswer` holds one run's streams and status.
///     Their sibling is the TypeScript `PodmanAnswer` type,
/// which also carries a signal name the listing never reads.
/// Why:
///     Podman's listing shares the process start and deadline handling with Beam's and libvirt's.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { runPodman } from './backend/podman/runner.ts';
/// ```
use crate::running_a_program_with_a_deadline::{
    ProgramAnswer,
    command_from_variable,
    run_program,
};

/// Environment variable naming the command that runs Podman,
/// as a JSON array of non-empty strings.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const PODMAN_COMMAND_ENV = 'MVM_PODMAN_COMMAND';
/// ```
const PODMAN_COMMAND_ENV: &str = "MVM_PODMAN_COMMAND";

/// Longest one Podman listing may take before mvm kills it,
/// copied from `LIST_TIMEOUT_MS` in `package/mvm/cli/src/backend/podman/lifecycle.ts:55`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const LIST_TIMEOUT_MS = 60_000;
/// ```
const LIST_TIMEOUT_MS: u64 = 60_000;

/// Run one Podman listing call,
/// or ask for a hand-over.
/// What:
///     `pub(crate) fn run_listing() -> Option<ProgramAnswer>` reads the configured Podman command,
///     starts it with today's words and deadline and answers its result.
///     Its sibling is today's `podmanList`.
/// Why:
///     The dispatcher needs either one complete answer or a hand-over before Podman starts.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function podmanList() { const command = podmanCommand(); return runPodman(command, ['ps', '--all', '--filter', 'label=mvm=true', '--format', 'json'], 60_000); }
/// ```
pub(crate) fn run_listing() -> Option<ProgramAnswer> {
    // What: the configured executable and its leading words, or nothing when the variable is malformed.
    // Why:  a malformed command variable is handed over to today's precise refusal before Podman starts.
    let (executable, leading) = command_from_variable(PODMAN_COMMAND_ENV, "podman")?;
    return run_program(
        executable.as_str(),
        leading.as_slice(),
        &[
            "ps",
            "--all",
            "--filter",
            "label=mvm=true",
            "--format",
            "json",
        ],
        &[],
        Some(LIST_TIMEOUT_MS),
    )
    .ok();
}
