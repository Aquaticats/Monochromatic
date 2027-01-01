//! What:
//!  Declares the remote machine preparation and verdict and branch records.
//! Why:
//!  Every rented machine and verdict module is declared here with its path beside this file.
//!  Every module keeps its own file in this folder and its path attribute names it.
//!
//! Unapproved and non-final:
//!  an agent round moved these declarations out of `lib.rs` to stay inside the code-line budget.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // export * from "./module_list_of_the_remote_machines_and_verdicts";
//! ```

/// Release records and pinned tool versions the rented machine scripts install.
#[path = "remote_prepare_release_types.rs"]
pub mod remote_prepare_release_types;

/// The shell functions that run a rented machine script's steps one after another or beside each other,
/// and the reader of their timeline marks.
#[path = "remote_prepare_steps_beside_each_other.rs"]
pub mod remote_prepare_steps_beside_each_other;

/// The shell lines that give a rented machine the locked Rust toolchain.
#[path = "remote_prepare_rust_toolchain_lines.rs"]
pub mod remote_prepare_rust_toolchain_lines;

/// The preparation script of a gate or checks call,
/// whose steps run beside each other.
#[path = "remote_prepare_gate_call_script.rs"]
pub mod remote_prepare_gate_call_script;

/// Constants of the releases a rented machine downloads and installs.
#[path = "remote_prepare_downloaded_release_constants.rs"]
pub mod remote_prepare_downloaded_release_constants;

/// Install lines for manual pages,
/// git-lfs,
/// pnpm,
/// Pants and OpenSSH.
#[path = "remote_prepare_downloaded_release_lines.rs"]
pub mod remote_prepare_downloaded_release_lines;

/// Machine paths,
/// releases and packages the rented preparation and gate scripts name.
#[path = "remote_prepare_machine_constants.rs"]
pub mod remote_prepare_machine_constants;

/// Shell lines that download,
/// verify and prepare a running kernel's source tree.
#[path = "remote_prepare_kernel_source_lines.rs"]
pub mod remote_prepare_kernel_source_lines;

/// The everyday preparation script a rented machine runs before compiling this crate.
#[path = "remote_prepare_prepare_script.rs"]
pub mod remote_prepare_prepare_script;

/// The preparation script of a GitHub runner that runs the release check.
#[path = "remote_prepare_runner_prepare_script.rs"]
pub mod remote_prepare_runner_prepare_script;

/// The gate and checks scripts a GitHub runner runs on its checked-out tree.
#[path = "remote_prepare_gate_runner_scripts.rs"]
pub mod remote_prepare_gate_runner_scripts;

/// The verdict helpers of the release check on GitHub runners.
#[path = "github_release_check_verdict.rs"]
pub mod github_release_check_verdict;

/// The last check over the GitHub release check's gate shares and the one gate log it makes.
#[path = "github_release_check_shares.rs"]
pub mod github_release_check_shares;

/// The split checks parts and the one checks log their merge makes.
#[path = "github_release_check_checks.rs"]
pub mod github_release_check_checks;

/// The nextest row reader and de-duplicating line appender of the share check.
#[path = "github_release_check_log_lines.rs"]
pub mod github_release_check_log_lines;

/// The work of the GitHub release check's runner command line.
#[path = "github_release_check_commands.rs"]
pub mod github_release_check_commands;

/// The list of tests a gate suite runs,
/// read from nextest JSON and kept in a file.
#[path = "suite_test_list.rs"]
pub mod suite_test_list;

/// The locked tool releases read from chromapm.lock.json.
#[path = "remote_prepare_machine_pins.rs"]
pub mod remote_prepare_machine_pins;

/// The extra gate preparation script a rented machine runs for a whole gate.
#[path = "remote_prepare_gate_prepare_script.rs"]
pub mod remote_prepare_gate_prepare_script;

/// A bounded shell-free host command and its gate-style refusal sentences.
#[path = "remote_prepare_gate_command.rs"]
pub mod remote_prepare_gate_command;

/// The package checks that run on a machine of their own beside the gate machine.
#[path = "remote_verdict_checks_machine.rs"]
pub mod remote_verdict_checks_machine;

/// The child process that runs those checks,
/// and how a gate ends it.
#[path = "remote_verdict_checks_process.rs"]
pub mod remote_verdict_checks_process;

/// The steps of a gate call after its machine.
#[path = "remote_verdict_gate_call.rs"]
pub mod remote_verdict_gate_call;

/// The end of one machine and the times of a gate's end.
#[path = "remote_verdict_machine_end.rs"]
pub mod remote_verdict_machine_end;

/// What an interrupt ends.
#[path = "remote_verification_machine_interrupt_end.rs"]
pub mod remote_verification_machine_interrupt_end;

/// What the gate does with the checks call beside it.
#[path = "remote_verdict_gate_beside.rs"]
pub mod remote_verdict_gate_beside;

/// Account,
/// check and path words the rented gate scripts repeat.
#[path = "remote_prepare_gate_script_words.rs"]
pub mod remote_prepare_gate_script_words;

/// The tree-laying lines of the gate scripts,
/// archive or fetched commit.
#[path = "remote_prepare_gate_tree_lines.rs"]
pub mod remote_prepare_gate_tree_lines;

/// Sampler,
/// timeline mark and detached check-start lines of the gate scripts.
#[path = "remote_prepare_gate_check_lines.rs"]
pub mod remote_prepare_gate_check_lines;

/// The gate's program built where the gate is started.
#[path = "remote_ready_program_build.rs"]
pub mod remote_ready_program_build;

/// The bounds of that build's containers,
/// and how a container ended for memory shows.
#[path = "remote_ready_program_build_bounds.rs"]
pub mod remote_ready_program_build_bounds;

/// That build running beside the making of the machine.
#[path = "remote_ready_program_thread.rs"]
pub mod remote_ready_program_thread;

/// Waiting for it,
/// copying it and reporting where the time went.
#[path = "remote_ready_program_delivery.rs"]
pub mod remote_ready_program_delivery;

/// The production operations' start of that build.
#[path = "remote_ready_program_starter.rs"]
mod remote_ready_program_starter;

/// The gate script's lines that get its program.
#[path = "remote_prepare_gate_program_lines.rs"]
pub mod remote_prepare_gate_program_lines;

/// The whole-gate and checks-only scripts a rented machine runs.
#[path = "remote_prepare_gate_scripts.rs"]
pub mod remote_prepare_gate_scripts;

/// Snapshot entries and worktree-relative names for the worktree archive.
#[path = "remote_prepare_snapshot_entries.rs"]
pub mod remote_prepare_snapshot_entries;

/// Host command seam and typed refusals for pushing snapshots.
#[path = "remote_prepare_snapshot_host.rs"]
pub mod remote_prepare_snapshot_host;

/// The worktree archive a rented machine receives when its remote cannot be fetched.
#[path = "remote_prepare_worktree_snapshot.rs"]
pub mod remote_prepare_worktree_snapshot;

/// The tracked-worktree archive a rented gate receives when its remote cannot be fetched.
#[path = "remote_prepare_gate_snapshot.rs"]
pub mod remote_prepare_gate_snapshot;

/// The four PID-namespace controls,
/// marks and control program words.
#[path = "remote_prepare_pid_control_words.rs"]
pub mod remote_prepare_pid_control_words;

/// Reading one nextest call's answer for a PID-namespace control and running all four.
#[path = "remote_prepare_pid_controls.rs"]
pub mod remote_prepare_pid_controls;

/// The NativeVerificationError refusal type of the image helpers.
#[path = "remote_prepare_verification_error.rs"]
pub mod remote_prepare_verification_error;

/// Running one verification command and turning failures into a typed refusal.
#[path = "remote_prepare_verification_command.rs"]
pub mod remote_prepare_verification_command;

/// One rented gate step's report line and timing.
#[path = "remote_prepare_gate_step.rs"]
pub mod remote_prepare_gate_step;

/// The line naming the Git release a gate's test image holds,
/// shared by both gates.
#[path = "gate_git_release_line.rs"]
pub mod gate_git_release_line;

/// The gate record's proof that our podman shadow stood in front,
/// and the verdict over it.
#[path = "gate_podman_shadow_record.rs"]
pub mod gate_podman_shadow_record;

/// The gate record's list of the shells it asked with their versions,
/// and the verdict over it.
#[path = "gate_shells_record.rs"]
pub mod gate_shells_record;

/// The shell lines that fetch the newest podman-shadow release and record its proof.
#[path = "remote_prepare_podman_shadow_lines.rs"]
pub mod remote_prepare_podman_shadow_lines;

/// Container limits and podman argument arrays for the rented gate's containers.
#[path = "remote_prepare_gate_images_bounds.rs"]
pub mod remote_prepare_gate_images_bounds;

/// Pulling the CachyOS base image and reading the local copy the host holds.
#[path = "remote_prepare_gate_images_pull.rs"]
pub mod remote_prepare_gate_images_pull;

/// Ensuring the derived gate base image exists for the pulled CachyOS base.
#[path = "remote_prepare_gate_images_base.rs"]
pub mod remote_prepare_gate_images_base;

/// What a failed image build says and where everything it printed is kept.
#[path = "remote_prepare_gate_images_failed_build.rs"]
pub mod remote_prepare_gate_images_failed_build;

/// Building the derived gate base image and reporting its stage.
#[path = "remote_prepare_gate_images_derived.rs"]
pub mod remote_prepare_gate_images_derived;

/// Writing the Cargo dependency stand-in tree for the test image build context.
#[path = "remote_prepare_gate_images_stubs.rs"]
pub mod remote_prepare_gate_images_stubs;

/// Vendoring locked Cargo dependencies into the test image build context.
#[path = "remote_prepare_gate_images_vendor.rs"]
pub mod remote_prepare_gate_images_vendor;

/// Filling the test image's build context and writing its Containerfile.
#[path = "remote_prepare_gate_images_context.rs"]
pub mod remote_prepare_gate_images_context;

/// The mvm dev-tools image marker and the paths of the tools it already holds.
#[path = "remote_prepare_dev_tools.rs"]
pub mod remote_prepare_dev_tools;

/// Building the rented gate's test image and its public image helpers.
#[path = "remote_prepare_gate_images.rs"]
pub mod remote_prepare_gate_images;

/// The fuzz sidecar compile lines the check action runs.
#[path = "remote_prepare_sidecar_check.rs"]
pub mod remote_prepare_sidecar_check;

/// The rented gate refusal type with its stable class name.
#[path = "remote_verdict_error.rs"]
pub mod remote_verdict_error;

/// Constant names from the gate script module this group reads.
#[path = "remote_verdict_script_constants.rs"]
pub mod remote_verdict_script_constants;

/// The terminal and clock seam of a rented gate call.
#[path = "remote_verdict_console.rs"]
pub mod remote_verdict_console;

/// Step reports and stage lines of a rented gate run.
#[path = "remote_verdict_step.rs"]
pub mod remote_verdict_step;

/// The two kinds of stage the gate program runs on threads of their own.
#[path = "remote_verification_program_stage_jobs.rs"]
pub mod remote_verification_program_stage_jobs;

/// What a rented gate does before its first container.
#[path = "remote_verdict_preparation.rs"]
pub mod remote_verdict_preparation;

/// Whether two of the gate's containers fit the machine at once.
#[path = "remote_verdict_memory.rs"]
pub mod remote_verdict_memory;

/// The rented gate's stages that run on threads of their own.
#[path = "remote_verdict_stages.rs"]
pub mod remote_verdict_stages;

/// Gate evidence paths and file-size lines.
#[path = "remote_verdict_evidence.rs"]
pub mod remote_verdict_evidence;

/// Check answer lines and whole-gate verdict.
#[path = "remote_verdict_verdict.rs"]
pub mod remote_verdict_verdict;

/// Typed machine and preparation operations for the gate run module.
#[path = "remote_verdict_machine_operations.rs"]
pub mod remote_verdict_machine_operations;

/// Typed podman,
/// image and toolchain operations for the gate program.
#[path = "remote_verdict_program_operations.rs"]
pub mod remote_verdict_program_operations;

/// Gate preparation,
/// script run and machine file reads.
#[path = "remote_verdict_run.rs"]
pub mod remote_verdict_run;

/// Container bounds and argument helpers of the gate program.
#[path = "remote_verdict_program_bounds.rs"]
pub mod remote_verdict_program_bounds;

/// The gate program lifecycle on a rented machine.
#[path = "remote_verdict_program.rs"]
pub mod remote_verdict_program;

/// Copying a rented gate's logs off its machine,
/// a failed build's whole output among them.
#[path = "remote_verdict_failed_build_logs.rs"]
pub mod remote_verdict_failed_build_logs;

/// Reading a gate call's files,
/// printing its report and verdict.
#[path = "remote_verdict_gate_report.rs"]
pub mod remote_verdict_gate_report;

/// One whole rented gate call and its verdict.
#[path = "remote_verdict_gate.rs"]
pub mod remote_verdict_gate;

/// Process and random-token helpers of the production integrations.
#[path = "remote_verdict_production_process.rs"]
pub mod remote_verdict_production_process;

/// Production machine operations of the rented gate command.
#[path = "remote_verdict_production_machine.rs"]
pub mod remote_verdict_production_machine;

/// Whole-second conversion and refusal mappings of the production machine binding.
#[path = "remote_verification_machine_binding_helpers.rs"]
pub mod remote_verification_machine_binding_helpers;

/// Production interrupt watch of the rented gate command.
#[path = "remote_verification_machine_interrupt_watch.rs"]
pub mod remote_verification_machine_interrupt_watch;

/// Production gate program operations.
#[path = "remote_verdict_production_program.rs"]
pub mod remote_verdict_production_program;

/// Shell-free host command execution for the gate program.
#[path = "remote_verification_program_command.rs"]
pub mod remote_verification_program_command;

/// Production layer adapters behind the gate program operations.
#[path = "remote_verification_program_layers.rs"]
pub mod remote_verification_program_layers;

/// Error types shared by the rented machine controls.
#[path = "remote_machine_error.rs"]
pub mod remote_machine_error;

/// Host and machine path layout used by rented machine action scripts.
#[path = "remote_machine_layout.rs"]
pub mod remote_machine_layout;

/// Action words,
/// fail modes and shell word lines.
#[path = "remote_machine_action_words.rs"]
pub mod remote_machine_action_words;

/// Guest action script,
/// tree manifests and memory sampler lines.
#[path = "remote_machine_script.rs"]
pub mod remote_machine_script;

/// Log page lines,
/// memory sample lines and peak memory.
#[path = "remote_machine_log_pages.rs"]
pub mod remote_machine_log_pages;

/// Per-call log names inside a machine's shared folder.
#[path = "remote_machine_log_names.rs"]
pub mod remote_machine_log_names;

/// Deletion request lines and the interrupt notice watch.
#[path = "remote_machine_interrupt_notice.rs"]
pub mod remote_machine_interrupt_notice;

/// Rented machine options and account wrapping.
#[path = "remote_machine_options.rs"]
pub mod remote_machine_options;

/// Machine prefix checks and printed round sentences.
#[path = "remote_machine_machines_of_a_round.rs"]
pub mod remote_machine_machines_of_a_round;

/// Injected external program runner and its bounded CLI adapter.
#[path = "remote_machine_program_runner.rs"]
pub mod remote_machine_program_runner;

/// Backend listing reads and listing refusal sentences.
#[path = "remote_machine_listing.rs"]
pub mod remote_machine_listing;

/// One guest recipe step through the injected runner.
#[path = "remote_machine_recipe_step.rs"]
pub mod remote_machine_recipe_step;

/// Live log lines passed on while one guest recipe step runs.
#[path = "remote_machine_live_log_lines.rs"]
pub mod remote_machine_live_log_lines;

/// Masking of provider-sensitive words in one recipe step's reported line.
#[path = "remote_machine_step_text_masking.rs"]
pub mod remote_machine_step_text_masking;

/// The check and Clippy actions in one rented container.
#[path = "remote_machine_container_action.rs"]
pub mod remote_machine_container_action;

/// One round's create over the injected runner.
#[path = "remote_machine_create.rs"]
pub mod remote_machine_create;

/// One round's destroy over the injected runner.
#[path = "remote_machine_destroy.rs"]
pub mod remote_machine_destroy;

/// Destroy the one machine a gate call drove and prove it gone.
#[path = "remote_machine_destroy_one_machine.rs"]
pub mod remote_machine_destroy_one_machine;

/// Pinned tool releases read from the repository lockfile.
#[path = "remote_machine_pins.rs"]
pub mod remote_machine_pins;

/// Log page reading and the bounded follow wait.
#[path = "remote_machine_log_follow.rs"]
pub mod remote_machine_log_follow;

/// Detached script start through the injected runner.
#[path = "remote_machine_detached.rs"]
pub mod remote_machine_detached;

/// Per-step orchestration of one rented machine call.
#[path = "remote_machine_steps.rs"]
pub mod remote_machine_steps;

/// Peak memory reading from the machine samples.
#[path = "remote_machine_peak_memory.rs"]
pub mod remote_machine_peak_memory;

/// One complete rented machine call and its integration hooks.
#[path = "remote_machine_main.rs"]
pub mod remote_machine_main;

/// Refusal hooks of a process without preparation bindings.
#[path = "remote_machine_unbound_preparation_hooks.rs"]
pub mod remote_machine_unbound_preparation_hooks;

/// Snapshot host commands over the injected rented machine runner.
#[path = "remote_machine_hooks_snapshot_hosts.rs"]
pub mod remote_machine_hooks_snapshot_hosts;

/// Production preparation and worktree snapshot hooks of a rented machine call.
#[path = "remote_machine_hooks_production.rs"]
pub mod remote_machine_hooks_production;

/// The typed refusal of a rented branch check with its class name and sentence.
#[path = "remote_branch_error.rs"]
pub mod remote_branch_error;

/// The supported known-failure pattern forms of a branch settings file.
#[path = "remote_branch_pattern.rs"]
pub mod remote_branch_pattern;

/// The printed lines of a rented branch check.
#[path = "remote_branch_lines.rs"]
pub mod remote_branch_lines;

/// Machine text masking of one rented step's output.
#[path = "remote_branch_mask_text.rs"]
pub mod remote_branch_mask_text;

/// Masking and judging one rented step's output.
#[path = "remote_branch_mask.rs"]
pub mod remote_branch_mask;

/// The settings file one rented branch check reads.
#[path = "remote_branch_settings.rs"]
pub mod remote_branch_settings;

/// Task words,
/// log names and the account-full test of a branch step.
#[path = "remote_branch_task.rs"]
pub mod remote_branch_task;

/// The typed command seam for Git,
/// rented tasks,
/// prefix listings and landing.
#[path = "remote_branch_commands.rs"]
pub mod remote_branch_commands;

/// The branch worktree lookup,
/// creation,
/// removal and file checks.
#[path = "remote_branch_worktree.rs"]
pub mod remote_branch_worktree;

/// Worktree cleanliness,
/// main merge,
/// head reading and branch publication.
#[path = "remote_branch_branching.rs"]
pub mod remote_branch_branching;

/// Landing command selection,
/// log writing and summary printing.
#[path = "remote_branch_landing.rs"]
pub mod remote_branch_landing;

/// Machine prefix destroy and listing proof at the end of a branch check.
#[path = "remote_branch_cleanup.rs"]
pub mod remote_branch_cleanup;

/// One rented branch step with account-full wait,
/// log and printed line.
#[path = "remote_branch_step.rs"]
pub mod remote_branch_step;

/// The caller options,
/// clock,
/// sleep and default root of one branch check.
#[path = "remote_branch_options.rs"]
pub mod remote_branch_options;

/// The branch check orchestration equivalent to `native:rented:branch`.
#[path = "remote_branch.rs"]
pub mod remote_branch;

/// Reading a try command's guest log and its failed-test messages.
#[path = "remote_try_log.rs"]
pub mod remote_try_log;

/// The bare-machine red list,
/// the step a caller asked for and the try refusals.
#[path = "remote_try_reds.rs"]
pub mod remote_try_reds;

/// The verdict of one try's log.
#[path = "remote_try_verdict.rs"]
pub mod remote_try_verdict;

/// The verdict's reading of red format and Clippy package lines.
#[path = "remote_try_verdict_red_checks.rs"]
pub mod remote_try_verdict_red_checks;

/// Renting the machine of one try from the provider with room.
#[path = "remote_try_providers.rs"]
pub mod remote_try_providers;

/// Masking project names,
/// addresses and account numbers in printed lines.
#[path = "remote_try_mask.rs"]
pub mod remote_try_mask;

/// The guest script one try call runs on its rented machine.
#[path = "remote_try_guest_script.rs"]
pub mod remote_try_guest_script;

/// The shell lines of a try's test steps that run btrfs controls on its btrfs folder.
#[path = "remote_try_guest_script_btrfs.rs"]
pub mod remote_try_guest_script_btrfs;

/// What became of the controls whose first run in a try asked for a btrfs folder.
#[path = "remote_try_controls_that_asked_for_btrfs.rs"]
pub mod remote_try_controls_that_asked_for_btrfs;

/// The questions about the commit a try tests,
/// asked before a machine is rented.
#[path = "remote_try_commit_to_test.rs"]
pub mod remote_try_commit_to_test;

/// One whole try call over the real launcher,
/// runner and Git.
#[path = "remote_try_run.rs"]
pub mod remote_try_run;

/// Reading the wrapper source files one commit changed since origin/main.
#[path = "remote_try_changed_source_files.rs"]
pub mod remote_try_changed_source_files;

/// The format and Clippy commands a try runs for changed Rust packages.
#[path = "remote_try_package_checks.rs"]
pub mod remote_try_package_checks;

/// The wrapper crate's declared module tree and which modules are gated on tests.
#[path = "remote_try_declared_modules.rs"]
pub mod remote_try_declared_modules;

/// The wrapper tests a try adds for files changed since origin/main.
#[path = "remote_try_tests_of_changed_sources.rs"]
pub mod remote_try_tests_of_changed_sources;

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
