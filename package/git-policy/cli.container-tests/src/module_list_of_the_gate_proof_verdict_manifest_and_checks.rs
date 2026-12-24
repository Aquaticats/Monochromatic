//! What:
//!  Declares the gate proof records and the gate verdict and manifest checks.
//! Why:
//!  Every gate proof and gate run module is declared here with its path beside this file.
//!  Every module keeps its own file in this folder and its path attribute names it.
//!
//! Unapproved and non-final:
//!  an agent round moved these declarations out of `lib.rs` to stay inside the code-line budget.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // export * from "./module_list_of_the_gate_proof_verdict_manifest_and_checks";
//! ```

/// The accepted gate proof record validation,
/// evidence decision and limit comparison.
#[path = "gate_proof.rs"]
pub mod gate_proof;

/// The records one gate's Rust checks leave beside its log.
#[path = "gate_verdict_check_answer_types.rs"]
pub mod gate_verdict_check_answer_types;

/// Exported constants and bounds of the gate verdict readers.
#[path = "gate_verdict_constants.rs"]
pub mod gate_verdict_constants;

/// The one refusal type the gate verdict readers and command answer with.
#[path = "gate_verdict_error.rs"]
pub mod gate_verdict_error;

/// Gate log lines reduced to the verdict lines a person reads.
#[path = "gate_verdict_lines.rs"]
pub mod gate_verdict_lines;

/// Reading a gate's log file,
/// where an absent file is empty text.
#[path = "gate_verdict_log.rs"]
pub mod gate_verdict_log;

/// Bounded polling for a gate log's verdict.
#[path = "gate_verdict_wait.rs"]
pub mod gate_verdict_wait;

/// Command-line splitting and whole-number reading for the gate verdict command.
#[path = "gate_verdict_arguments.rs"]
pub mod gate_verdict_arguments;

/// Naming rules for one gate's answer folder,
/// unit,
/// file names and check labels.
#[path = "gate_verdict_check_answer_names.rs"]
pub mod gate_verdict_check_answer_names;

/// Reading one gate's answer records back from the folder its log path names.
#[path = "gate_verdict_check_answer_read.rs"]
pub mod gate_verdict_check_answer_read;

/// Writing one gate's answer records atomically beside its log.
#[path = "gate_verdict_check_answer_write.rs"]
pub mod gate_verdict_check_answer_write;

/// The status lines one gate's verdict prints about the checks beside it.
#[path = "gate_verdict_check_lines.rs"]
pub mod gate_verdict_check_lines;

/// Asking systemd whether one user unit still runs.
#[path = "gate_verdict_unit_running.rs"]
pub mod gate_verdict_unit_running;

/// The exported constants of the gate syscall profile module.
#[path = "gate_profile_constants.rs"]
pub mod gate_profile_constants;

/// Ordered JSON reading and writing that keeps host profile field order and JavaScript spelling.
#[path = "gate_profile_ordered_json.rs"]
pub mod gate_profile_ordered_json;

/// Writing the ordered value with tab indentation and `JSON.stringify` escaping.
#[path = "gate_profile_ordered_json_writing.rs"]
pub mod gate_profile_ordered_json_writing;

/// The typed records the gate syscall profile readers and writers exchange.
#[path = "gate_profile_records.rs"]
pub mod gate_profile_records;

/// The Linux signal names a signaled podman query prints.
#[path = "gate_profile_signal_name.rs"]
pub mod gate_profile_signal_name;

/// The typed refusals of the gate syscall profile readers and writer.
#[path = "gate_profile_error.rs"]
pub mod gate_profile_error;

/// JSON parsing and the profile and podman report shape checks.
#[path = "gate_profile_rule_shapes.rs"]
pub mod gate_profile_rule_shapes;

/// Profile parsing,
/// mount rule selection and selected-rule name editing.
#[path = "gate_profile_rule_editing.rs"]
pub mod gate_profile_rule_editing;

/// Deriving the gate's profile from the host's own seccomp profile.
#[path = "gate_profile_derivation.rs"]
pub mod gate_profile_derivation;

/// Running one bounded podman security query through the shared program supervisor.
#[path = "gate_profile_podman_command.rs"]
pub mod gate_profile_podman_command;

/// Reading podman's reported security settings and the injectable query seam.
#[path = "gate_profile_podman_report.rs"]
pub mod gate_profile_podman_report;

/// Choosing the container seccomp profile,
/// arguments and printed lines.
#[path = "gate_profile_syscall_profile.rs"]
pub mod gate_profile_syscall_profile;

/// Gate container roles,
/// ordered counters and memory reading records.
#[path = "gate_measurements_types.rs"]
pub mod gate_measurements_types;

/// Where one gate container's control group lives in this host's hierarchy.
#[path = "gate_measurements_cgroup_path.rs"]
pub mod gate_measurements_cgroup_path;

/// Counter parsing and one container's own memory accounting.
#[path = "gate_measurements_cgroup_memory.rs"]
pub mod gate_measurements_cgroup_memory;

/// The gate container memory watch and its memory kill line.
#[path = "gate_measurements_memory.rs"]
pub mod gate_measurements_memory;

/// Process naming,
/// status reading and heaviest-first container processes.
#[path = "gate_measurements_processes.rs"]
pub mod gate_measurements_processes;

/// Gate evidence directory discovery,
/// appended log reads and container ID files.
#[path = "gate_measurements_evidence.rs"]
pub mod gate_measurements_evidence;

/// Records one gate peak recording keeps and writes.
#[path = "gate_measurements_peaks_types.rs"]
pub mod gate_measurements_peaks_types;

/// Log reading,
/// role sampling and JSON peak lines for one poll.
#[path = "gate_measurements_peaks_reading.rs"]
pub mod gate_measurements_peaks_reading;

/// Recording gate container peaks until every role ends or the deadline comes.
#[path = "gate_measurements_peaks_recording.rs"]
pub mod gate_measurements_peaks_recording;

/// The `native-gate-container-peaks` command line and closing line.
#[path = "gate_measurements_peaks_cli.rs"]
pub mod gate_measurements_peaks_cli;

/// The operating-system error wrapper and Node error code names shared by the gate manifest and evidence readers.
#[path = "gate_manifest_io_error.rs"]
pub mod gate_manifest_io_error;

/// The gate manifest record shape and its atomic partial-file writer.
#[path = "gate_manifest.rs"]
pub mod gate_manifest;

/// Gate path constants,
/// path kind checks,
/// checkout search and path selection.
#[path = "gate_manifest_paths.rs"]
pub mod gate_manifest_paths;

/// Evidence directory extraction,
/// appended log reads and container ID readers.
#[path = "gate_manifest_evidence_directory.rs"]
pub mod gate_manifest_evidence_directory;

/// Serialized gate manifest writer ordering.
#[path = "gate_manifest_writer.rs"]
pub mod gate_manifest_writer;

/// Gate run container identities,
/// CID files and records.
#[path = "gate_manifest_run_containers.rs"]
pub mod gate_manifest_run_containers;

/// The gate run manifest built from fixed fields and recorded container IDs.
#[path = "gate_manifest_run_manifest.rs"]
pub mod gate_manifest_run_manifest;

/// Fixture root constants and tmpfs mount arguments.
#[path = "gate_manifest_fixture_root.rs"]
pub mod gate_manifest_fixture_root;

/// Gate image repository,
/// tag lookup and launcher arguments.
#[path = "gate_manifest_image_tag.rs"]
pub mod gate_manifest_image_tag;

/// Gate refusal types and the verification refusal helpers return.
#[path = "gate_arguments_error.rs"]
pub mod gate_arguments_error;

/// Gate and scope caps,
/// defaults and every refusal check.
#[path = "gate_arguments_caps.rs"]
pub mod gate_arguments_caps;

/// Gate command-line splitting,
/// whole-number and deadline readers,
/// and caps resolution.
#[path = "gate_arguments.rs"]
pub mod gate_arguments;

/// The gate test filter,
/// unknown option refusal and suite container command words.
#[path = "gate_arguments_test_filter.rs"]
pub mod gate_arguments_test_filter;

/// Gate labels,
/// local timestamp stamps and unit names.
#[path = "gate_arguments_unit_name.rs"]
pub mod gate_arguments_unit_name;

/// The locked Rust toolchain and Clippy component the gate mounts.
#[path = "gate_arguments_clippy_toolchain.rs"]
pub mod gate_arguments_clippy_toolchain;

/// Typed clap arguments for the new gate and check-scope command lines.
#[path = "gate_arguments_clap.rs"]
pub mod gate_arguments_clap;

/// Gate unit and container caps and their refusal sentences.
#[path = "gate_scope_caps.rs"]
pub mod gate_scope_caps;

/// Gate worktree,
/// log folder,
/// checkout search and environment answers.
#[path = "gate_scope_paths.rs"]
pub mod gate_scope_paths;

/// Gate option names,
/// deadlines and caps read from a parsed command line.
#[path = "gate_scope_arguments.rs"]
pub mod gate_scope_arguments;

/// Gate labels,
/// local stamps and systemd unit names.
#[path = "gate_scope_unit_name.rs"]
pub mod gate_scope_unit_name;

/// The one gate unit's task,
/// shell command and start arguments.
#[path = "gate_scope_unit.rs"]
pub mod gate_scope_unit;

/// Bounded shell-free command starts and refusal sentences for gate commands.
#[path = "gate_scope_run.rs"]
pub mod gate_scope_run;

/// The injected unit-launch operation over the shared runner.
#[path = "gate_scope_unit_launcher.rs"]
pub mod gate_scope_unit_launcher;

/// The package checks started beside one gate.
#[path = "gate_scope_checks_start.rs"]
pub mod gate_scope_checks_start;

/// Image listing parsing and retention decisions for one gate build.
#[path = "gate_scope_image_retention.rs"]
pub mod gate_scope_image_retention;

/// Removal of the gate image one build replaced.
#[path = "gate_scope_replaced_image.rs"]
pub mod gate_scope_replaced_image;

/// Starting one release gate as a transient systemd unit.
#[path = "gate_scope_start.rs"]
pub mod gate_scope_start;

/// Shared clap refusal wording for gate launch command lines.
#[path = "gate_scope_cli_options.rs"]
pub mod gate_scope_cli_options;

/// The shared exit path of the gate commands.
#[path = "gate_scope_gate_main.rs"]
pub mod gate_scope_gate_main;

/// The `native:gate` launch command.
#[path = "gate_scope_launch.rs"]
pub mod gate_scope_launch;

/// Clap option table and refusal mapping for the main tip command.
#[path = "gate_scope_main_tip_options.rs"]
pub mod gate_scope_main_tip_options;

/// The `native:gate:main-tip` command.
#[path = "gate_scope_main_tip.rs"]
pub mod gate_scope_main_tip;

/// What:
///  The shared typed records of the gate container runner,
///  ID file,
///  process reader and gate command runner.
/// Why:
///  One role,
///  identity and outcome shape is passed between the runner,
///  hooks and records.
#[path = "gate_child_types.rs"]
pub mod gate_child_types;

/// What:
///  The typed naming integration point for the gate container runner and ID file.
/// Why:
///  Naming is a concurrent module,
///  and this group consumes its values through this hook.
#[path = "gate_child_naming_hook.rs"]
pub mod gate_child_naming_hook;

/// What:
///  The typed memory measurement integration point for a running gate container.
/// Why:
///  Measurement is a concurrent module,
///  and this group starts,
///  stops and reports its watch through this hook.
#[path = "gate_child_memory_hook.rs"]
pub mod gate_child_memory_hook;

/// What:
///  The verification refusal type of the gate container client and ID file.
/// Why:
///  Callers distinguish an ordinary verification failure from a deadline stop by its TypeScript class name.
#[path = "gate_child_error.rs"]
pub mod gate_child_error;

/// What:
///  One shell-free program run with a deadline,
///  process group,
///  bounded capture and cleanup.
/// Why:
///  The command runner and container client share one bounded start and stop.
#[path = "gate_child_bounded_process.rs"]
pub mod gate_child_bounded_process;

/// What:
///  The bounded gate command runner and its refusal sentence.
/// Why:
///  Gate steps ask programs one bounded question and quote a failure's last lines.
#[path = "gate_child_command_runner.rs"]
pub mod gate_child_command_runner;

/// What:
///  The container ID file wait,
///  unreadable-file refusal and printed lines.
/// Why:
///  A container's ID must appear before its output so a person can stop it.
#[path = "gate_child_container_id_file.rs"]
pub mod gate_child_container_id_file;

/// What:
///  The processes of one running gate container,
///  named and charged heaviest first.
/// Why:
///  A memory sample names the holders through this process reader.
#[path = "gate_child_container_processes.rs"]
pub mod gate_child_container_processes;

/// What:
///  The two containers of one gate run and the IDs each client reported.
/// Why:
///  The run records each container's role,
///  identity and ID file in suite-then-clippy order.
#[path = "gate_child_run_containers.rs"]
pub mod gate_child_run_containers;

/// What:
///  One gate container's run,
///  ID announcement,
///  memory kill line and forced removal.
/// Why:
///  A stopped client leaves its container running unless the runner removes it.
#[path = "gate_child_container.rs"]
pub mod gate_child_container;

/// The verification refusal type shared by the ported gate checks modules.
#[path = "gate_checks_error.rs"]
pub mod gate_checks_error;

/// Bounded gate command runs,
/// outcomes and refusal sentences.
#[path = "gate_checks_command.rs"]
pub mod gate_checks_command;

/// The gate's two checks started and judged together.
#[path = "gate_checks_pair.rs"]
pub mod gate_checks_pair;

/// The shared gate command exit path and line printer.
#[path = "gate_checks_main.rs"]
pub mod gate_checks_main;

/// Scope caps validation for a gate's checks unit.
#[path = "gate_checks_caps.rs"]
pub mod gate_checks_caps;

/// Starting a gate's checks unit beside a gate.
#[path = "gate_checks_start.rs"]
pub mod gate_checks_start;

/// Pass one test selection for a two-pass mutation campaign.
#[path = "gate_checks_pass_one.rs"]
pub mod gate_checks_pass_one;

/// Injected layers,
/// build context and path layout for the test base images.
#[path = "gate_checks_test_base_layers.rs"]
pub mod gate_checks_test_base_layers;

/// Test base image pull,
/// inspect,
/// build and reuse decisions.
#[path = "gate_checks_test_base_image.rs"]
pub mod gate_checks_test_base_image;

/// The gate and end-to-end base image entry points and lock lookup.
#[path = "gate_checks_test_base.rs"]
pub mod gate_checks_test_base;

/// The gate base image download-step control runner.
#[path = "gate_checks_test_base_download_control.rs"]
pub mod gate_checks_test_base_download_control;

/// Clap command line types of the gate checks wrapper.
#[path = "gate_checks_wrapper_cli.rs"]
pub mod gate_checks_wrapper_cli;

/// The unbound wrapper layers that refuse every operation.
#[path = "gate_checks_wrapper_unbound.rs"]
pub mod gate_checks_wrapper_unbound;

/// What:
///  What one gate checks wrapper invocation may fail with.
/// Why:
///  The command prints each failure through one type.
#[path = "gate_checks_wrapper_error.rs"]
pub mod gate_checks_wrapper_error;

/// Parse and dispatch adapter for the ported gate checks operations.
#[path = "gate_checks_wrapper.rs"]
pub mod gate_checks_wrapper;

/// Live execution layers for the test base,
/// pass one test selection and gate commands.
#[path = "gate_live_base.rs"]
pub mod gate_live_base;

/// What:
///  The live implementation of the wrapper's layer record.
/// Why:
///  The standalone check_wrapper binary binds these layers for its operations.
#[path = "gate_live_wrapper.rs"]
pub mod gate_live_wrapper;

/// What:
///  The paths,
///  environment and programs one live gate run uses.
/// Why:
///  The binary derives them from its working directory while controls choose a disposable repository.
#[path = "gate_live_wrapper_configuration.rs"]
pub mod gate_live_wrapper_configuration;

/// What:
///  The typed refusals of the assembled live gate entry point.
/// Why:
///  Each refusal carries the TypeScript error class name and exact sentence.
#[path = "gate_live_wrapper_error.rs"]
pub mod gate_live_wrapper_error;

/// What:
///  The top-level live gate checks pair call and public input contract.
/// Why:
///  One call binds the check pair runner to the actual gate container runner.
#[path = "gate_live_pair.rs"]
pub mod gate_live_pair;

/// What:
///  Typed refusals of the gate live test image build path.
/// Why:
///  The recorded corpus compares captured error class names and sentences.
#[path = "gate_live_build_error.rs"]
pub mod gate_live_build_error;

/// What:
///  Caller inputs and observed results of the gate live test image build path.
/// Why:
///  The assembled operation takes typed paths,
///  limits,
///  base identity and programs.
#[path = "gate_live_build_types.rs"]
pub mod gate_live_build_types;

/// What:
///  Bounded listing and cleanup of the gate image a build replaced.
/// Why:
///  Only the untagged image this build replaced is removed,
///  with its printed line.
#[path = "gate_live_build_image_cleanup.rs"]
pub mod gate_live_build_image_cleanup;

/// What:
///  Disposable build context preparation for the gate live test image.
/// Why:
///  It copies the source snapshot,
///  writes stand-ins,
///  vendors and writes the Containerfile.
#[path = "gate_live_build_context_preparation.rs"]
pub mod gate_live_build_context_preparation;

/// What:
///  Assembled gate live test image build,
///  inspection and cleanup operation.
/// Why:
///  This is the callable Rust path for test-native-container.ts's image build.
#[path = "gate_live_build_test_image.rs"]
pub mod gate_live_build_test_image;
