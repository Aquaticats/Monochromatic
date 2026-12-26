//! What:
//!  Declares the guest and rented machine options and scripts and the source group rules.
//! Why:
//!  Every guest machine and source group module is declared here with its path beside this file.
//!  Every module keeps its own file in this folder and its path attribute names it.
//!
//! Unapproved and non-final:
//!  an agent round moved these declarations out of `lib.rs` to stay inside the code-line budget.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // export * from "./module_list_of_guest_machine_scripts_and_source_groups";
//! ```

/// Bounds and file modes every guest driver shares.
/// What:
///     The module holds the host-command timeout,
/// guest timeout margin,
///     poll interval,
/// swap size,
/// recipe step bound and private modes
///     (sibling modules build command text and backend records).
/// Why:
///     One bounds module lets the eventual Rust guest runner share the same values as the old drivers.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as bounds from './mvm-guest-bounds.ts';
/// ```
#[path = "guest_options_bounds.rs"]
pub mod guest_options_bounds;

/// The one typed refusal of a guest driver's steps.
/// What:
///     The module holds `GuestDriverError`,
/// its refusal constructor and `CaughtGuestValue` wrapping (sibling modules build reboot refusals
///     and backend refusals).
/// Why:
///     Every guest step reports a sentence about one throwaway guest.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as error from './mvm-guest-error.ts';
/// ```
#[path = "guest_options_error.rs"]
pub mod guest_options_error;

/// The host-side facts one guest run names.
/// What:
///     The module holds `GuestLogFolder` and `GuestFacts` (sibling modules carry driver options and recipe requests).
/// Why:
///     A command that needs only the guest name or log folder can take the smaller typed record.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as guestFacts from './mvm-guest-guest-facts.ts';
/// ```
#[path = "guest_options_guest_facts.rs"]
pub mod guest_options_guest_facts;

/// The command line every guest driver reads.
/// What:
///     The module holds `RunArguments`,
/// `GuestDriverOptions`,
/// the flag scan
///     and shared flag lookup (sibling modules build other guest text).
/// Why:
///     Every driver's step word and shared flags use one first-occurrence rule.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as options from './mvm-guest-options.ts';
/// ```
#[path = "guest_options_options.rs"]
pub mod guest_options_options;

/// Reading a machine name and a round's machine names from `mvm list`.
/// What:
///     The module holds `holds_guest_name` and `names_of_the_prefix_in_a_listing` (sibling modules build guest
///     commands and backend records).
/// Why:
///     A driver refuses a guest name another run holds and finds its own round's machines by prefix.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as listing from './mvm-guest-listing.ts';
/// ```
#[path = "guest_options_listing.rs"]
pub mod guest_options_listing;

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
#[path = "guest_options_backend.rs"]
pub mod guest_options_backend;

/// Resolving the run's backend word and environment to a typed backend.
/// What:
///     The module holds `resolve_guest_backend`,
/// `guest_backend_word_of` and the typed backend choice refusal (sibling module owns the backend records).
/// Why:
///     A guest starts only when its backend is named by the run's word or the environment.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { resolveGuestBackend, guestBackendWordOf } from './mvm-guest-backend.ts';
/// ```
#[path = "guest_options_backend_resolution.rs"]
pub mod guest_options_backend_resolution;

/// Guest command lines,
/// detached script files and status lines.
/// What:
///     The module holds timeout arithmetic,
/// shell quoting,
/// guest command lines,
/// detached script builders and `DONE=` status parsing (sibling module builds reboot lines from guest command lines).
/// Why:
///     Every piece of text a guest driver hands a shell or reads back out of a log lives where tests can hold it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as commandLine from './mvm-guest-command-line.ts';
/// ```
#[path = "guest_options_command_line.rs"]
pub mod guest_options_command_line;

/// Reboot and boot-id guest lines and their checks.
/// What:
///     The module holds reboot and boot-id command lines,
/// boot-id shape reading,
/// shown boot prefixes and same-boot refusals (sibling module builds ordinary guest command lines).
/// Why:
///     The words a reboot is asked with and the boot id that proves it stay testable without a machine.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as reboot from './mvm-guest-reboot-request.ts';
/// ```
#[path = "guest_options_reboot_request.rs"]
pub mod guest_options_reboot_request;

/// The ZFS binding's guest recipe path and step argument words.
/// What:
///     The module holds the recipe driver path,
/// the typed step request and the argument words and failure sentence (sibling modules supply
///     backend records and guest facts).
/// Why:
///     A driver's recipe steps need the guest name,
/// log folder and backend words in one exact order.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as recipeStep from './mvm-guest-recipe-step.ts';
/// ```
#[path = "guest_options_recipe_step.rs"]
pub mod guest_options_recipe_step;

/// The eventual runner's typed command line parsed with `clap`.
/// What:
///     The module holds the `GuestDriverCommand` parser and conversion to
///     the shared driver options (sibling module holds the legacy word scan used by captured fixtures).
/// Why:
///     A Rust runner gets typed flags and clap's own help and errors for mistyped words.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as clapCommand from './guest-options-clap.ts';
/// ```
#[path = "guest_options_clap.rs"]
pub mod guest_options_clap;

/// What:
///  The one error a refused gate command line carries.
/// Why:
///  Every option refusal throws this class name and sentence.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // import { RentedMachineError } from './native-rented-machine-error.ts';
/// ```
#[path = "rented_options_rented_machine_error.rs"]
pub mod rented_options_rented_machine_error;

/// What:
///  The gate end mark shared by the timeline and summary readers.
/// Why:
///  Both readers locate the gate's own end line by this prefix.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // import { GATE_END_MARK } from './native-rented-gate-script.ts';
/// ```
#[path = "rented_options_shared_constants.rs"]
pub mod rented_options_shared_constants;

/// What:
///  The five backend kinds the sizing and image functions branch on.
/// Why:
///  Their behavior depends on the kind and on nothing else of a guest backend record.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // import type { GuestBackendKind } from './mvm-guest-backend.ts';
/// ```
#[path = "rented_options_guest_backend_kind.rs"]
pub mod rented_options_guest_backend_kind;

/// What:
///  The hundredth-second rounding shared by the timeline and summary.
/// Why:
///  Printed stage lengths follow JavaScript rounding of millisecond spans.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // import { secondsRounded } from './native-rented-gate-step.ts';
/// ```
#[path = "rented_options_step_seconds.rs"]
pub mod rented_options_step_seconds;

/// What:
///  The readers for timestamped gate log lines and machine samples.
/// Why:
///  Timeline and summary consumers work on these parsed records.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // import { timedLinesOf, machineSamplesOf } from './native-rented-gate-log-lines.ts';
/// ```
#[path = "rented_options_log_lines.rs"]
pub mod rented_options_log_lines;

/// What:
///  The gate's image-build,
///  compile,
///  suite and Clippy spans and highest memory reading.
/// Why:
///  The summary prints each stage or says it is not shown.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // import { gateStagesOf, highestMemoryMibOf } from './native-rented-gate-timeline.ts';
/// ```
#[path = "rented_options_timeline.rs"]
pub mod rented_options_timeline;

/// What:
///  The machine size,
///  flavor verdict and size line of a rented gate call.
/// Why:
///  Sizing floors and backend flavor refusals are pure configuration decisions.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // import { gateMachineVcpusOf, gateMachineSizeWords, ovhFlavorInEffect, gateFlavorVerdict, gateMachineSizeLineOf } from './native-rented-gate-machine-size.ts';
/// ```
#[path = "rented_options_machine_size.rs"]
pub mod rented_options_machine_size;

/// What:
///  When Google Cloud deletes a rented machine,
///  and the create words that say so.
/// Why:
///  The gate and the other rented actions share the words and the provider's cap.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // import { deleteAfterWordsOf } from './rented_machine_delete_after.ts';
/// ```
#[path = "rented_machine_delete_after.rs"]
pub mod rented_machine_delete_after;

/// What:
///  The catalogue image and kernel lines of a rented gate machine.
/// Why:
///  Image choice and printed reason depend only on the backend kind and machine name.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // import { gateMachineCreateWords, gateMachineImageLineOf, gateMachineKernelLineOf } from './native-rented-gate-machine-image.ts';
/// ```
#[path = "rented_options_machine_image.rs"]
pub mod rented_options_machine_image;

/// What:
///  The rented gate option parser,
///  prefix validation and machine name verdict.
/// Why:
///  Every refusal is decided before a provider or machine is reached.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // import { rentedGateOptionsOf, gatePrefixVerdict, gateNameVerdict } from './native-rented-gate-options.ts';
/// ```
#[path = "rented_options_command_line.rs"]
pub mod rented_options_command_line;

/// What:
///  The rented gate prefix and machine name verdicts,
///  kept beside the parser that calls them.
/// Why:
///  The parser splits its verdict helpers into a sibling file under the linter's line limit.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // import { gateNameVerdict, gatePrefixVerdict } from './native-rented-gate-options.ts';
/// ```
#[path = "rented_options_gate_verdicts.rs"]
pub mod rented_options_gate_verdicts;

/// What:
///  The reader for controls a gate log names as not run.
/// Why:
///  The summary reports them without counting any as passed.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // notRunControlLinesFromLinesOf and notRunControlLinesOf in './native-rented-gate-summary.ts';
/// ```
#[path = "rented_options_not_run_controls.rs"]
pub mod rented_options_not_run_controls;

/// What:
///  The gate report lines for stages,
///  wall time,
///  status,
///  controls and log tail.
/// Why:
///  A reader compares these lines across runs and fixtures record their exact text.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // import { gateStatusLineOf, stageLinesOf, pidNamespaceControlLinesOf, pidNamespaceControlsRan, notRunControlLinesFromLinesOf, notRunControlLinesOf, gateTailOf } from './native-rented-gate-summary.ts';
/// ```
#[path = "rented_options_summary.rs"]
pub mod rented_options_summary;

/// Rented machine commit refusal type.
#[path = "rented_commit_error.rs"]
pub mod rented_commit_error;

/// Bounded promptless host Git queries and their test seam.
#[path = "rented_commit_git_query.rs"]
pub mod rented_commit_git_query;

/// URL parsing subset used by anonymous remote address derivation.
#[path = "rented_commit_url.rs"]
pub mod rented_commit_url;

/// Full commit hash recognition and anonymous remote URL derivation.
#[path = "rented_commit_address.rs"]
pub mod rented_commit_address;

/// Single-quote shell word spelling used by checkout scripts.
#[path = "rented_commit_shell_quote.rs"]
pub mod rented_commit_shell_quote;

/// Whether a worktree commit is already published at its remote.
#[path = "rented_commit_published.rs"]
pub mod rented_commit_published;

/// Remote name lookup,
/// branch holding lookup and the plain push command.
#[path = "rented_commit_remote.rs"]
pub mod rented_commit_remote;

/// Checkout lines,
/// fetch script text and anonymous Git environment lines.
#[path = "rented_commit_checkout.rs"]
pub mod rented_commit_checkout;

/// Fetch-or-archive commit source planning before a machine is made.
#[path = "rented_commit_source.rs"]
pub mod rented_commit_source;

/// Typed guest script refusals with their TypeScript error class names.
#[path = "guest_script_refusal.rs"]
pub mod guest_script_refusal;

/// Backend words and folders the guest script helpers pass to `mvm`.
#[path = "guest_script_backend_words.rs"]
pub mod guest_script_backend_words;

/// The chosen guest name and host log folder one run uses.
#[path = "guest_script_chosen_run.rs"]
pub mod guest_script_chosen_run;

/// Node POSIX path joining and base-name lookup for host logs.
#[path = "guest_script_host_paths.rs"]
pub mod guest_script_host_paths;

/// Time bounds,
/// poll spacing and status constants of the guest script helpers.
#[path = "guest_script_time_bounds.rs"]
pub mod guest_script_time_bounds;

/// Quoting,
/// guest command lines and detached script file text.
#[path = "guest_script_script_text.rs"]
pub mod guest_script_script_text;

/// Pulled guest arm log line,
/// marker and text questions.
#[path = "guest_script_arm_log.rs"]
pub mod guest_script_arm_log;

/// Guest shared-folder preparation,
/// once per guest name and process.
#[path = "guest_script_shared_folder.rs"]
pub mod guest_script_shared_folder;

/// Step command text,
/// kept failed logs and failure refusals.
#[path = "guest_script_step_ending.rs"]
pub mod guest_script_step_ending;

/// One guest script command through `mvm exec`.
#[path = "guest_script_single_command.rs"]
pub mod guest_script_single_command;

/// Detached guest log arguments,
/// last line,
/// pull,
/// probe and discard.
#[path = "guest_script_detached_log_files.rs"]
pub mod guest_script_detached_log_files;

/// Recognizing `mvm`'s missing-machine answer,
/// asking a second time and writing the one sentence a wait ends with.
#[path = "guest_script_machine_gone.rs"]
pub mod guest_script_machine_gone;

/// Writing,
/// pushing and starting a detached guest script.
#[path = "guest_script_detached_start.rs"]
pub mod guest_script_detached_start;

/// Waiting for a detached guest script and judging its pulled log.
#[path = "guest_script_detached_await.rs"]
pub mod guest_script_detached_await;

/// Paths,
/// names and bounds shared by the service-manager proofs.
#[path = "service_manager_proof_constants.rs"]
pub mod service_manager_proof_constants;

/// The refusal type of the service-manager proof commands.
#[path = "service_manager_proof_error.rs"]
pub mod service_manager_proof_error;

/// Typed machine records and the injected container identity.
#[path = "service_manager_proof_machine_types.rs"]
pub mod service_manager_proof_machine_types;

/// The command execution seam and shared bounded runner.
#[path = "service_manager_proof_command_runner.rs"]
pub mod service_manager_proof_command_runner;

/// What:
///  Where a proof run prints and how it waits.
/// Why:
///  Tests record both instead of using the terminal and the clock.
#[path = "service_manager_proof_printer_and_sleeper.rs"]
pub mod service_manager_proof_printer_and_sleeper;

/// The explicit proof context holding effects and accepted machines.
#[path = "service_manager_proof_context.rs"]
pub mod service_manager_proof_context;

/// Starting and provisioning the disposable proof container.
#[path = "service_manager_proof_machine.rs"]
pub mod service_manager_proof_machine;

/// The earlier release's service unit text.
#[path = "service_manager_proof_unit_text.rs"]
pub mod service_manager_proof_unit_text;

/// The worktree script and background caller lines.
#[path = "service_manager_proof_worktrees.rs"]
pub mod service_manager_proof_worktrees;

/// The desktop stand-in,
/// its state and the manager reload records.
#[path = "service_manager_proof_desktop.rs"]
pub mod service_manager_proof_desktop;

/// The pair readers of both proof command lines.
#[path = "service_manager_proof_options.rs"]
pub mod service_manager_proof_options;

/// Clap-backed raw argument collection for the proof entries.
#[path = "service_manager_proof_cli.rs"]
pub mod service_manager_proof_cli;

/// The install proof's status,
/// failed-unit and journal readers.
#[path = "service_manager_proof_install_answers.rs"]
pub mod service_manager_proof_install_answers;

/// The reload scenario's commit,
/// desktop-reading and caller steps.
#[path = "service_manager_proof_scenario_steps.rs"]
pub mod service_manager_proof_scenario_steps;

/// The fixture's planted manager-wide reload.
#[path = "service_manager_proof_planted_reload.rs"]
pub mod service_manager_proof_planted_reload;

/// One arm of the reload proof's scenario.
#[path = "service_manager_proof_scenario.rs"]
pub mod service_manager_proof_scenario;

/// The install proof's commit,
/// worktree and wrapper steps.
#[path = "service_manager_proof_install_parts.rs"]
pub mod service_manager_proof_install_parts;

/// The install proof's steps and judgement.
#[path = "service_manager_proof_install_proof.rs"]
pub mod service_manager_proof_install_proof;

/// The reload proof's arm runner and verdict.
#[path = "service_manager_proof_run.rs"]
pub mod service_manager_proof_run;

/// The sentence rules one target-folder row's `what_it_holds` meets.
#[path = "source_groups_group_sentence_rules.rs"]
pub mod source_groups_group_sentence_rules;

/// The group record read in document order,
/// reusing the shared shelf validation.
#[path = "source_groups_group_record.rs"]
pub mod source_groups_group_record;

/// The JSON-with-comments linter configuration reader.
#[path = "source_groups_layout_jsonc.rs"]
pub mod source_groups_layout_jsonc;

/// The constants,
/// shapes and field readers of one lifted package's layout block.
#[path = "source_groups_layout_block_record.rs"]
pub mod source_groups_layout_block_record;

/// Every fault one layout block of a lifted package draws.
#[path = "source_groups_layout_block_faults.rs"]
pub mod source_groups_layout_block_faults;

/// What one linter configuration says about lifted packages' layout blocks.
#[path = "source_groups_layout_configuration.rs"]
pub mod source_groups_layout_configuration;

/// What one line of the folder rule's allow list means.
#[path = "source_groups_folder_rule_line.rs"]
pub mod source_groups_folder_rule_line;

/// What the tree holds at an allow-list line's paths,
/// which folders are groups and the link plan.
#[path = "source_groups_folder_rule_standing.rs"]
pub mod source_groups_folder_rule_standing;

/// The loops of tolerated uses and the lines inside them.
#[path = "source_groups_folder_rule_loops.rs"]
pub mod source_groups_folder_rule_loops;

/// The answer one allow-list line gets:
/// a written link,
/// a refusal or a tree fault.
#[path = "source_groups_link_answers.rs"]
pub mod source_groups_link_answers;

/// Writing the allow-list links and deleting their lines.
#[path = "source_groups_write_uses_links.rs"]
pub mod source_groups_write_uses_links;

/// The folded and lifted crate lists read from the lifts file.
#[path = "source_groups_group_libraries.rs"]
pub mod source_groups_group_libraries;

/// The target folders the placement data,
/// the decided rows and the lifts file name,
#[path = "source_groups_group_row_sources.rs"]
pub mod source_groups_group_row_sources;

/// Every disagreement between the group record and its placement lists.
#[path = "source_groups_group_check.rs"]
pub mod source_groups_group_check;

/// The live steps one guest driver holds and the watch a signal ends.
#[path = "guest_execution_live_steps.rs"]
pub mod guest_execution_live_steps;

/// The production signal backend and process-wide live-step holds.
#[path = "guest_execution_live_steps_process.rs"]
pub mod guest_execution_live_steps_process;

/// Bounded waits for a grouped child through the shared supervisor.
#[path = "guest_execution_program_runner_wait.rs"]
pub mod guest_execution_program_runner_wait;

/// The create,
/// prepare,
/// work and destroy lifecycle of a whole guest run.
#[path = "guest_execution_whole_run.rs"]
pub mod guest_execution_whole_run;

/// The injectable program runner and its shared-supervisor implementation.
#[path = "guest_execution_program_runner.rs"]
pub mod guest_execution_program_runner;

/// The step and host command helpers over the injectable runner.
#[path = "guest_execution_step_commands.rs"]
pub mod guest_execution_step_commands;

/// Host commands,
/// recipe steps and the checkout snapshot push.
#[path = "guest_execution_host_command.rs"]
pub mod guest_execution_host_command;

/// The hooks connecting guest CLI options,
/// backend words,
/// script arguments,
/// shared folders and detached completion.
#[path = "guest_execution_guest_cli_hooks.rs"]
pub mod guest_execution_guest_cli_hooks;

/// Detached script completion through the run's real `mvm` readers.
#[path = "guest_execution_guest_cli_completion.rs"]
pub mod guest_execution_guest_cli_completion;
