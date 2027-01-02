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
//! - `preparation_exports.rs`:
//!   recording what the preparation exported and reading it back.
//! - `guest_environment_lines.rs`:
//!   the environment both two-phase scripts export.
//! - `memory_kill_count_shell.rs`:
//!   the shell function reading the memory-kill count.
//! - `guest_metrics_shell.rs`:
//!   the shared metrics shell preamble and epilogue.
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

mod checkout_and_command_script;
mod claimed_phase_scripts;
mod command_phase_script;
mod command_start_claim;
mod command_status_file;
mod fetch_and_ignored_files;
mod fixed_guest_values;
mod guest_environment_lines;
mod guest_metrics_shell;
mod guest_metrics_wrapper;
mod memory_kill_count_shell;
mod normal_user_lines;
mod preparation_exports;
mod script_inputs;
mod setup_phase_script;
mod shell_words_and_guest_paths;
mod two_phase_metrics_wrapper;

pub use checkout_and_command_script::run_commit_script_of;
pub use claimed_phase_scripts::{
    ClaimedPhaseScripts,
    ClaimedPhaseScriptsOf,
    claimed_phase_scripts_of,
};
pub use command_phase_script::run_commit_command_script_of;
pub use command_start_claim::command_phase_with_claim_token;
pub use command_status_file::command_status_from_text;
pub use fixed_guest_values::{
    FreshTemporaryFolder,
    GUEST_EARLY_WRITEBACK_BYTES,
    GUEST_METRICS_SAMPLE_SECONDS,
    RUN_COMMIT_CHECKOUT_MARK_PATH,
    RUN_COMMIT_CLAIM_TOKEN_ENV,
    RUN_COMMIT_COMMAND_STATUS_FILE_NAME,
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
pub use guest_metrics_wrapper::{
    RunCommitGuestScriptOf,
    run_commit_guest_script,
    run_one_shot_guest_script,
};
pub use normal_user_lines::{
    NormalUserOffer,
    NormalUserVerdict,
    attempts_that_can_run_as_normal_user,
    normal_user_refusal_sentence,
};
pub use script_inputs::{
    CheckoutScriptOf,
    CommandScriptOf,
    CommitSource,
    SetupScriptOf,
};
pub use setup_phase_script::run_commit_setup_script_of;
pub use shell_words_and_guest_paths::shell_line_from_words;
pub use two_phase_metrics_wrapper::{
    RunCommitTwoPhaseGuestScriptsOf,
    TwoPhaseGuestScripts,
    run_commit_two_phase_guest_scripts,
};
