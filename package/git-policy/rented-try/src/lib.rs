//! Rented try program and the rented-machine modules it uses.

/// Gives this test binary an empty home before main.
#[cfg(test)]
use monochromatic_empty_home as _;

/// Unit checks of the try log reader,
/// red list,
/// refusals and verdict.
#[cfg(test)]
#[path = "remote_try_tests.rs"]
mod remote_try_tests;

/// Unit checks of the package commands a try runs for changed files.
#[cfg(test)]
#[path = "remote_try_package_checks_tests.rs"]
mod remote_try_package_checks_tests;

/// What:
///  The command outcome,
///  the answer summary and the bounded one-shot runner rented machine calls use.
/// Why:
///  A release smoke route records its status and streams through them.
pub mod bounded_command;
/// The backend kinds,
/// their records,
/// hostnames and provider records.
/// What:
///     The module holds backend kind records,
/// hostname rules,
/// push destinations and virtual provider record reads (sibling module
///     resolves the run's backend word and refuses an unsupported one).
/// Why:
///     Every guest step needs one backend's `mvm` words,
/// root words and shared folder.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as backend from './mvm-guest-backend.ts';
/// ```
pub mod guest_options_backend;
/// Backend words and folders the guest script helpers pass to `mvm`.
pub mod guest_script_backend_words;
/// Node POSIX path joining and base-name lookup for host logs.
pub mod guest_script_host_paths;
/// Typed guest script refusals with their TypeScript error class names.
pub mod guest_script_refusal;
/// Quoting,
/// guest command lines and detached script file text.
pub mod guest_script_script_text;
/// Step command text,
/// kept failed logs and failure refusals.
pub mod guest_script_step_ending;
/// Time bounds,
/// poll spacing and status constants of the guest script helpers.
pub mod guest_script_time_bounds;
/// Live log lines passed on while one guest recipe step runs.
pub mod remote_machine_live_log_lines;
/// Injected external program runner and its bounded CLI adapter.
pub mod remote_machine_program_runner;
/// The mvm dev-tools image marker and the paths of the tools it already holds.
pub mod remote_prepare_dev_tools;
/// Constants of the releases a rented machine downloads and installs.
pub mod remote_prepare_downloaded_release_constants;
/// Install lines for manual pages,
/// git-lfs,
/// pnpm,
/// Pants.
pub mod remote_prepare_downloaded_release_lines;
/// Shell lines that download,
/// verify and prepare a running kernel's source tree.
pub mod remote_prepare_kernel_source_lines;
/// Machine paths,
/// releases and packages the rented preparation and gate scripts name.
pub mod remote_prepare_machine_constants;
/// The everyday preparation script a rented machine runs before compiling this crate.
pub mod remote_prepare_prepare_script;
/// Release records and pinned tool versions the rented machine scripts install.
pub mod remote_prepare_release_types;
/// The shell lines that give a rented machine the locked Rust toolchain.
pub mod remote_prepare_rust_toolchain_lines;
/// Reading the wrapper source files one commit changed since origin/main.
pub mod remote_try_changed_source_files;
/// The questions about the commit a try tests,
/// asked before a machine is rented.
pub mod remote_try_commit_to_test;
/// What became of the controls whose first run in a try asked for a btrfs folder.
pub mod remote_try_controls_that_asked_for_btrfs;
/// The wrapper crate's declared module tree and which modules are gated on tests.
pub mod remote_try_declared_modules;
/// The guest script one try call runs on its rented machine.
pub mod remote_try_guest_script;
/// The shell lines of a try's test steps that run btrfs controls on its btrfs folder.
pub mod remote_try_guest_script_btrfs;
/// Reading a try command's guest log and its failed-test messages.
pub mod remote_try_log;
/// Masking project names,
/// addresses and account numbers in printed lines.
pub mod remote_try_mask;
/// The format and Clippy commands a try runs for changed Rust packages.
pub mod remote_try_package_checks;
/// Renting the machine of one try from the provider with room.
pub mod remote_try_providers;
/// The bare-machine red list,
/// the step a caller asked for and the try refusals.
pub mod remote_try_reds;
/// One whole try call over the real launcher,
/// runner and Git.
pub mod remote_try_run;
/// The wrapper tests a try adds for files changed since origin/main.
pub mod remote_try_tests_of_changed_sources;
/// The verdict of one try's log.
pub mod remote_try_verdict;
/// The verdict's reading of red format and Clippy package lines.
pub mod remote_try_verdict_red_checks;
/// Full commit hash recognition and anonymous remote URL derivation.
pub mod rented_commit_address;
/// Rented machine commit refusal type.
pub mod rented_commit_error;
/// Bounded promptless host Git queries and their test seam.
pub mod rented_commit_git_query;
/// Whether a worktree commit is already published at its remote.
pub mod rented_commit_published;
/// Single-quote shell word spelling used by checkout scripts.
pub mod rented_commit_shell_quote;
/// URL parsing subset used by anonymous remote address derivation.
pub mod rented_commit_url;
/// What:
///  ECMAScript whitespace,
///  number parsing and number text helpers used by the gate readers.
/// Why:
///  Captured TypeScript output follows JavaScript text and number rules.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // text.trim(); Number(word); Number.isSafeInteger(value); String(number);
/// ```
pub mod rented_options_javascript_text;
