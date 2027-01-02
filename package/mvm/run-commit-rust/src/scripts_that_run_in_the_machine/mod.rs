//! The shell scripts one run sends to its machine:
//! the checkout of the commit,
//! the command with its status file,
//! and the lines that measure both.
//!
//! It replaces `package/mvm/cli/src/backend/run-commit/run-commit-phase-scripts.ts` and the files beside it that the plan lists.
//! Piece 4 of the plan.
//!
//! Files in this folder,
//! each using only files listed before it:
//!
//! - `shell_words_and_guest_paths.rs`:
//!   POSIX quoting and Node's path joining and parent rules.
//! - `fixed_guest_values.rs`:
//!   the fixed guest paths,
//!   limits,
//!   statuses and environment names.
//! - `script_inputs.rs`:
//!   the inputs the setup,
//!   command and one-script builders read.
//! - `command_status_file.rs`:
//!   the command status path beside the run's Git configuration and its parser.
//! - `fetch_and_ignored_files.rs`:
//!   the bounded fetch lines and the ignored-file removal line.
//! - `normal_user_lines.rs`:
//!   the normal-account lines and the refusal sentence.
//! - `file_that_starts_a_command_where_the_run_works.rs`:
//!   the file a typed `mvm exec` starts through,
//!   as the run's account and in its checkout.
//! - `preparation_exports.rs`:
//!   recording what the preparation exported and reading it back.
//! - `guest_environment_lines.rs`:
//!   the environment both two-phase scripts export.
//! - `memory_kill_count_shell.rs`:
//!   the shell function reading the memory-kill count.
//! - `guest_metrics_shell.rs`:
//!   the shared metrics shell preamble and epilogue.
//! - `guest_metrics_epilogue.rs`:
//!   the shell lines that stop the sampler and publish the metrics file.
//! - `guest_metrics_wrapper.rs`:
//!   the one-script metrics wrappers.
//! - `command_start_claim.rs`:
//!   the exclusive start claim lines and claim token export.
//! - `two_phase_metrics_wrapper.rs`:
//!   the wrapper spanning setup and command in one metrics file.
//! - `claimed_phase_scripts.rs`:
//!   the claimed and measured phase script builder.
//! - `setup_phase_script.rs`:
//!   the setup phase script.
//! - `command_phase_script.rs`:
//!   the command phase script and its status write.
//! - `checkout_and_command_script.rs`:
//!   the one-script form with checkout and command in it.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // index.ts
//! export * from './run-commit-phase-scripts.ts';
//! export * from './commit-checkout.ts';
//! ```

/// What:
///     The one-script form with checkout and command in it.
/// Why:
///     The one-script caller builds its whole guest script here.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // checkout_and_command_script.ts
/// ```
mod checkout_and_command_script;

/// What:
///     The claimed and measured phase script builder.
/// Why:
///     The guest phases ask it for both phase scripts and their claim paths.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // claimed_phase_scripts.ts
/// ```
mod claimed_phase_scripts;

/// What:
///     The command phase script and its status write.
/// Why:
///     The plan's command phase sends this script to the machine.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // command_phase_script.ts
/// ```
mod command_phase_script;

/// What:
///     The exclusive start claim lines and claim token export.
/// Why:
///     A claiming sending prepends these lines to its phase script.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // command_start_claim.ts
/// ```
mod command_start_claim;

/// What:
///     The command status path beside the run's Git configuration and its parser.
/// Why:
///     A short second connection reads the status this file holds.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // command_status_file.ts
/// ```
mod command_status_file;

/// What:
///     The bounded fetch lines and the ignored-file removal line.
/// Why:
///     The checkout lines retry the fetch and drop ignored files with them.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // fetch_and_ignored_files.ts
/// ```
mod fetch_and_ignored_files;

/// What:
///     The lines that write the file a typed `mvm exec` starts through.
/// Why:
///     A second command beside a run starts where the run works.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as startFile from './start-file.ts';
/// ```
mod file_that_starts_a_command_where_the_run_works;

/// What:
///     The fixed guest paths,
///     limits,
///     statuses and environment names.
/// Why:
///     Every script spells these fixed values the same way.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // fixed_guest_values.ts
/// ```
mod fixed_guest_values;

/// What:
///     The environment both two-phase scripts export.
/// Why:
///     Setup and the caller's command share this exported environment.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // guest_environment_lines.ts
/// ```
mod guest_environment_lines;

/// What:
///     The shell lines that stop the sampler and publish the metrics file.
/// Why:
///     Each wrapper ends its measurement with these lines.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // guest_metrics_epilogue.ts
/// ```
mod guest_metrics_epilogue;

/// What:
///     The shared metrics shell preamble.
/// Why:
///     Each wrapper starts its sampler and marks with these lines.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // guest_metrics_shell.ts
/// ```
mod guest_metrics_shell;

/// What:
///     The one-script metrics wrappers.
/// Why:
///     A one-shot run sends its measured script through these wrappers.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // guest_metrics_wrapper.ts
/// ```
mod guest_metrics_wrapper;

/// What:
///     The shell function reading the memory-kill count.
/// Why:
///     The metrics preamble includes this reader.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // memory_kill_count_shell.ts
/// ```
mod memory_kill_count_shell;

/// What:
///     The normal-account lines and the refusal sentence.
/// Why:
///     A normal-user run writes this account's lines in both phases.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // normal_user_lines.ts
/// ```
mod normal_user_lines;

/// What:
///     Recording what the preparation exported and reading it back.
/// Why:
///     The command phase reads the setup exports from this file's lines.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // preparation_exports.ts
/// ```
mod preparation_exports;

/// What:
///     The inputs the setup,
///     command and one-script builders read.
/// Why:
///     The plan hands every builder one of these input records.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // script_inputs.ts
/// ```
mod script_inputs;

/// What:
///     The setup phase script.
/// Why:
///     The setup phase sends this script to the machine first.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // setup_phase_script.ts
/// ```
mod setup_phase_script;

/// What:
///     POSIX quoting and Node's path joining and parent rules.
/// Why:
///     Every script line reaches the guest shell through these rules.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // shell_words_and_guest_paths.ts
/// ```
mod shell_words_and_guest_paths;

/// What:
///     The wrapper spanning setup and command in one metrics file.
/// Why:
///     A measured two-phase run wraps both phases with it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // two_phase_metrics_wrapper.ts
/// ```
mod two_phase_metrics_wrapper;

/// What:
///     The one-script builder re-exported at the folder's face.
/// Why:
///     The plan builds the one-script guest script with it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export {} from './checkout_and_command_script.ts';
/// ```
pub use checkout_and_command_script::run_commit_script_of;

/// What:
///     The claimed phase scripts and their builder re-exported at the folder's face.
/// Why:
///     The guest phases ask it for both phase scripts.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export {} from './claimed_phase_scripts.ts';
/// ```
pub use claimed_phase_scripts::{
    ClaimedPhaseScripts,
    ClaimedPhaseScriptsOf,
    claimed_phase_scripts_of,
};

/// What:
///     The command phase builder re-exported at the folder's face.
/// Why:
///     The plan builds the command phase script with it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export {} from './command_phase_script.ts';
/// ```
pub use command_phase_script::run_commit_command_script_of;

/// What:
///     The claim token export re-exported at the folder's face.
/// Why:
///     A claiming sending gives its phase script its token with it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export {} from './command_start_claim.ts';
/// ```
pub use command_start_claim::command_phase_with_claim_token;

/// What:
///     The command status parser re-exported at the folder's face.
/// Why:
///     A provider stream reads a command status from this text.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export {} from './command_status_file.ts';
/// ```
pub use command_status_file::command_status_from_text;

/// What:
///     The fixed guest values re-exported at the folder's face.
/// Why:
///     The provider side hands the fetch limits and paths in from here.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export {} from './fixed_guest_values.ts';
/// ```
pub use fixed_guest_values::{
    FreshTemporaryFolder,
    GUEST_EARLY_WRITEBACK_BYTES,
    GUEST_METRICS_SAMPLE_SECONDS,
    RUN_COMMIT_CHECKOUT_MARK_PATH,
    RUN_COMMIT_CLAIM_TOKEN_ENV,
    RUN_COMMIT_COMMAND_STATUS_PATH,
    RUN_COMMIT_FETCH_ATTEMPTS,
    RUN_COMMIT_FETCH_LOCAL_LOW_SPEED_LIMIT_BYTES_PER_SECOND,
    RUN_COMMIT_FETCH_LOW_SPEED_TIME_ENV,
    RUN_COMMIT_FETCH_LOW_SPEED_TIME_SECONDS,
    RUN_COMMIT_FETCH_RENTED_LOW_SPEED_LIMIT_BYTES_PER_SECOND,
    RUN_COMMIT_FRESH_TEMPORARY_FOLDER,
    RUN_COMMIT_GIT_CONFIG_PATH,
    RUN_COMMIT_MARK_PATH,
    RUN_COMMIT_METRICS_PATH,
    RUN_COMMIT_NORMAL_ACCOUNT,
    RUN_COMMIT_NORMAL_HOME,
    RUN_COMMIT_PHASE_CLAIM_TAKEN_EXIT_STATUS,
    RUN_COMMIT_PHASE_MARKER_DIRECTORY,
    RUN_COMMIT_REPOSITORY_DIR,
    RUN_COMMIT_SETUP_MARKER,
    RUN_METRICS_CHECKOUT_ENV,
    RUN_METRICS_MARK_ENV,
};

/// What:
///     The one-script metrics wrappers re-exported at the folder's face.
/// Why:
///     The run core wraps its one-shot script with them.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export {} from './guest_metrics_wrapper.ts';
/// ```
pub use guest_metrics_wrapper::{
    RunCommitGuestScriptOf,
    run_commit_guest_script,
    run_one_shot_guest_script,
};

/// What:
///     The normal-user offer,
///     verdict and filter re-exported at the folder's face.
/// Why:
///     The run core keeps only the offers that can run as the normal account.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export {} from './normal_user_lines.ts';
/// ```
pub use normal_user_lines::{
    NormalUserOffer,
    NormalUserVerdict,
    attempts_that_can_run_as_normal_user,
};

/// What:
///     The script builders' inputs re-exported at the folder's face.
/// Why:
///     The plan hands each builder its input record.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export {} from './script_inputs.ts';
/// ```
pub use script_inputs::{
    CheckoutScriptOf,
    CommandScriptOf,
    CommitSource,
    SetupScriptOf,
};

/// What:
///     The setup phase builder re-exported at the folder's face.
/// Why:
///     The plan builds the setup phase script with it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export {} from './setup_phase_script.ts';
/// ```
pub use setup_phase_script::run_commit_setup_script_of;

/// What:
///     The shell word line re-exported at the folder's face.
/// Why:
///     A caller joins its command words into one guest shell line with it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export {} from './shell_words_and_guest_paths.ts';
/// ```
pub use shell_words_and_guest_paths::shell_line_from_words;
