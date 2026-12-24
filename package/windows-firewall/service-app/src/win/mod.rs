//! What:
//!     The Windows-only driver of the wfwc service:
//!     permissions and folder checks,
//!     event log failures,
//!     the two named pipes,
//!     the folder watcher,
//!     filesystem and lookup observations,
//!     request handling,
//!     the runtime loop and its service command line.
//! Why:
//!     Everything that calls Windows lives in this folder,
//!     while every decision lives in the crate's sibling modules and is tested on Linux.
//!
//! Files in this folder,
//! each using only files listed before it:
//!
//! - `acl.rs`:
//!   the data folder and state file permissions,
//!   program folder safety and elevation check.
//! - `eventlog.rs`:
//!   failure records and the event source's registry entry.
//! - `runtime_files.rs`:
//!   file stamps,
//!   folder scans,
//!   signatures,
//!   target observations and local dates.
//! - `folder_looks.rs`:
//!   what is in a watched folder,
//!   or at some places in it.
//! - `runtime_lookup.rs`:
//!   Windows sources for word resolution and match signers.
//! - `watch.rs`:
//!   the folder watcher that sends change hints.
//! - `runtime.rs`:
//!   the runtime loop,
//!   reconciliation,
//!   folder checks and refusal handling.
//! - `pipe.rs`:
//!   the two named-pipe servers and framed replies.
//! - `runtime_requests.rs`:
//!   request handling with seen checks and rollback.
//! - `service.rs`:
//!   the command line and service control manager entry.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! export * from './service.ts';
//! ```

/// What:
///     `pub mod acl` declares the Windows permission checks.
/// Why:
///     Start and install call these checks before trusting the folder or state.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export * as acl from './acl';
/// ```
pub mod acl;
/// What:
///     `mod acl_data_folder` declares the data folder creation,
///     repair and check functions.
/// Why:
///     The data folder rules live in a sibling file under the repository line limit.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as acl_data_folder from './acl_data_folder';
/// ```
mod acl_data_folder;
/// What:
///     `pub mod eventlog` declares the Windows event log failure reporter.
/// Why:
///     The runtime,
///     watcher and service report failures there.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export * as eventlog from './eventlog';
/// ```
pub mod eventlog;
/// What:
///     `mod pipe_connection` declares the timed pipe stream and per-connection helpers.
/// Why:
///     The connection code lives in a sibling file under the repository line limit.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as pipe_connection from './pipe_connection';
/// ```
/// What:
///     `mod folder_looks` looks at a watched folder on the disk.
/// Why:
///     The runtime starts it on a thread of its own and gets the findings back.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // internal module `./folder_looks.ts`
/// ```
mod folder_looks;
/// What:
///     `mod older_service_check` declares the installed service program check.
/// Why:
///     Install refuses an older service before changing anything.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as older_service_check from './older_service_check';
/// ```
mod older_service_check;
/// What:
///     `pub mod pipe` declares the two named-pipe servers.
/// Why:
///     The runtime starts both channels and handles their jobs.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export * as pipe from './pipe';
/// ```
pub mod pipe;
/// What:
///     `mod pipe_connection` declares the timed pipe stream and per-connection helpers.
/// Why:
///     The connection code lives in a sibling file under the repository line limit.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as pipe_connection from './pipe_connection';
/// ```
mod pipe_connection;
/// What:
///     `mod pipe_io` declares the overlapped time-limited pipe I/O helpers.
/// Why:
///     Connect,
///     read and write use overlapped waits bounded by deadlines.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as pipe_io from './pipe_io';
/// ```
mod pipe_io;
/// What:
///     `mod pipe_listener` declares the waiting-instance pipe accept loop.
/// Why:
///     The listener lives in a sibling file under the repository line limit.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as pipe_listener from './pipe_listener';
/// ```
mod pipe_listener;
/// What:
///     `mod pipe_user_key` declares the client user SID key reader.
/// Why:
///     It lives in a sibling file under the repository line limit.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as pipe_user_key from './pipe_user_key';
/// ```
mod pipe_user_key;
/// What:
///     `mod popup_launch` declares the process start in another session.
/// Why:
///     The window and the permission launcher both start children with an explicit handle list.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as popup_launch from './popup_launch';
/// ```
mod popup_launch;
/// What:
///     `mod popup_permission` declares the raised-rights permission launcher.
/// Why:
///     A non-hardware answer must let Windows' permission window decide first.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as popup_permission from './popup_permission';
/// ```
mod popup_permission;
/// What:
///     `mod popup_process` declares the window process and its pipe worker.
/// Why:
///     One question line goes in and one checked answer line comes out per window.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as popup_process from './popup_process';
/// ```
mod popup_process;
/// What:
///     `mod popup_session_windows` declares the Windows session and administrator queries.
/// Why:
///     The runtime needs the active console session and whether its user is an administrator.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as popup_session_windows from './popup_session_windows';
/// ```
mod popup_session_windows;
/// What:
///     `mod popup_token` declares the token and environment helpers for starting the window.
/// Why:
///     Starting as the system account in the person's session needs session tokens and a clean environment.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as popup_token from './popup_token';
/// ```
mod popup_token;
/// What:
///     `mod registry_start_failure` declares the start failure registry record.
/// Why:
///     The reason lives in the protected service key,
///     not the data folder.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as registry_start_failure from './registry_start_failure';
/// ```
mod registry_start_failure;
/// What:
///     `mod restart_manager` declares the Windows restart manager file holder lookup.
/// Why:
///     An open-file failure names the program Windows says holds the file.
pub(crate) mod restart_manager;
/// What:
///     `pub mod runtime` declares the runtime event loop.
/// Why:
///     The service and console entry both start it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export * as runtime from './runtime';
/// ```
pub mod runtime;
/// What:
///     `mod runtime_activity` declares the runtime folder-scan and refusal-activity methods.
/// Why:
///     That work lives in a sibling file under the repository line limit.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as runtime_activity from './runtime_activity';
/// ```
mod runtime_activity;
/// What:
///     `mod runtime_confirm` declares the permission confirmation observation worker.
/// Why:
///     The worker lives in a sibling file under the code-line limit.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as runtime_confirm from './runtime_confirm';
/// ```
mod runtime_confirm;
/// What:
///     `pub mod runtime_files` declares filesystem and clock observations.
/// Why:
///     The runtime and lookup turn filesystem data into plain values through this module.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export * as runtime_files from './runtime_files';
/// ```
pub mod runtime_files;
/// What:
///     `pub mod runtime_lookup` declares the word lookup sources.
/// Why:
///     A read request for a typed word fills its inputs here.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export * as runtime_lookup from './runtime_lookup';
/// ```
pub mod runtime_lookup;
/// What:
///     `mod runtime_popup` declares the runtime's pop-up lifecycle.
/// Why:
///     One file starts,
///     watches and ends the window and permission launcher.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as runtime_popup from './runtime_popup';
/// ```
mod runtime_popup;
/// What:
///     `mod runtime_popup_answers` declares the finished-answer handlers.
/// Why:
///     Applying an answer and ending a permission waiting live in a sibling file under the code-line limit.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as runtime_popup_answers from './runtime_popup_answers';
/// ```
mod runtime_popup_answers;
/// What:
///     `mod runtime_popup_apply` declares applying a pop-up answer to state and Windows rules.
/// Why:
///     The runtime's pop-up path needs one checked plan,
///     rollback and permission confirmation.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as runtime_popup_apply from './runtime_popup_apply';
/// ```
mod runtime_popup_apply;
/// What:
///     `mod runtime_popup_check` declares the worker that rechecks the pop-up file.
/// Why:
///     The worker lives in a sibling file under the code-line limit.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as runtime_popup_check from './runtime_popup_check';
/// ```
mod runtime_popup_check;
/// What:
///     `mod runtime_reads` declares the read-channel request handling.
/// Why:
///     Read replies live in a sibling file under the repository line limit.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as runtime_reads from './runtime_reads';
/// ```
mod runtime_reads;
/// What:
///     `mod runtime_refusal_rules` declares the cached Windows rules and network state refresh.
/// Why:
///     Refusal handling reads the cache instead of enumerating rules on every refusal.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as runtime_refusal_rules from './runtime_refusal_rules';
/// ```
mod runtime_refusal_rules;
/// What:
///     `pub mod runtime_requests` declares request handling on the runtime thread.
/// Why:
///     The runtime calls one entry for every decoded pipe request.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export * as runtime_requests from './runtime_requests';
/// ```
pub mod runtime_requests;
/// What:
///     `mod runtime_start` declares the runtime startup functions.
/// Why:
///     Startup lives in a sibling file under the repository line limit.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as runtime_start from './runtime_start';
/// ```
mod runtime_start;
/// What:
///     `mod runtime_types` declares the runtime event and state types.
/// Why:
///     These shared types live in a sibling file under the repository line limit.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as runtime_types from './runtime_types';
/// ```
mod runtime_types;
/// What:
///     `pub mod service` declares the command line and SCM entry.
/// Why:
///     The binary calls its one command-line entry point.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export * as service from './service';
/// ```
pub mod service;
/// What:
///     `mod service_commands` declares the install,
///     start,
///     stop,
///     remove and status commands.
/// Why:
///     The commands live in a sibling file under the repository line limit.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as service_commands from './service_commands';
/// ```
mod service_commands;
/// What:
///     `mod service_configuration` declares the shared service setup and old setting reads.
/// Why:
///     Fresh install and takeover write one configuration and rollback restores the old one.
mod service_configuration;
/// What:
///     `mod service_configuration_read` declares reading and quoting of the service configuration.
/// Why:
///     The read half stays in a sibling file under the repository line limit.
mod service_configuration_read;
/// What:
///     `mod service_process` declares the running service process path read.
/// Why:
///     The end of takeover checks that the new program is the one running.
mod service_process;
/// What:
///     `mod service_registry` declares the registry fallback for ordinary-user planning.
/// Why:
///     Reading the service program and dependencies needs no administrator rights from the registry.
mod service_registry;
/// What:
///     `mod service_wait` declares the start-wait and status commands.
/// Why:
///     These commands live in a sibling file under the repository line limit.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as service_wait from './service_wait';
/// ```
mod service_wait;
/// What:
///     `mod takeover_acl` declares the program and data folder rights calls.
/// Why:
///     New service start checks those rights and rollback restores old data rights.
mod takeover_acl;
/// What:
///     `mod takeover_apply` declares the resumable takeover step.
/// Why:
///     Plan,
///     apply and rollback run through the journal phases.
mod takeover_apply;
/// What:
///     `mod takeover_check` declares the watch file trust and read calls.
/// Why:
///     Takeover checks links and rights before trusting the old watch list.
mod takeover_check;
/// What:
///     `mod takeover_command` declares the takeover command-line actions.
/// Why:
///     A person sees plan numbers,
///     confirms with y and can roll back.
mod takeover_command;
/// What:
///     `mod takeover_entry` declares planning,
///     confirming and rolling back takeover.
/// Why:
///     The entry points live in a sibling file under the repository line limit.
mod takeover_entry;
/// What:
///     `mod takeover_failure_handling` declares what one failed forward step does next.
/// Why:
///     Shutdown keeps the saved step while every other failure rolls back.
mod takeover_failure_handling;
/// What:
///     `mod takeover_files_windows` declares the file staging and ACL calls.
/// Why:
///     Old files keep named copies and new files replace them atomically.
mod takeover_files_windows;
/// What:
///     `mod takeover_forward_progress` declares the test pause hook and phase numbers.
/// Why:
///     The forward runner uses those beside it under the repository line limit.
mod takeover_forward_progress;
/// What:
///     `mod takeover_observe` declares the folder,
///     signer and firewall observations.
/// Why:
///     Dry-run and apply plan from one observation of the PC.
mod takeover_observe;
/// What:
///     `mod takeover_plan_print` declares printing the dry-run plan numbers.
/// Why:
///     The plan printer lives beside the command under the repository line limit.
mod takeover_plan_print;
/// What:
///     `mod takeover_record` declares the trusted record loader and folder checks.
/// Why:
///     No record is parsed before its folder and file owner,
///     rights and links pass.
mod takeover_record;
/// What:
///     `mod takeover_report_reader` declares the trusted takeover report reader for the read channel.
/// Why:
///     The service hands the signed-in person the reasons only after the report passes trust.
mod takeover_report_reader;
/// What:
///     `mod takeover_roll_command` declares the rollback entry point.
/// Why:
///     Its function runs the rollback after the person confirms.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// module takeoverRollCommand {}
/// ```
mod takeover_roll_command;
/// What:
///     `mod takeover_rollback` declares the rollback steps.
/// Why:
///     A failure or command restores the older version from the journal.
mod takeover_rollback;
/// What:
///     `mod takeover_rules` declares the new-before-old rule changes.
/// Why:
///     New rules exist before covered old rules leave and rollback restores old rules.
mod takeover_rules;
/// What:
///     `mod takeover_service` declares the service folder,
///     state and dependency calls.
/// Why:
///     Takeover stops the old service only when new is ready and restores its dependencies on rollback.
mod takeover_service;
/// What:
///     `mod takeover_shutdown_windows` declares the Windows shutdown metric call.
/// Why:
///     The failure decision asks Windows whether this session is shutting down.
mod takeover_shutdown_windows;
/// What:
///     `pub mod watch` declares the folder watcher.
/// Why:
///     The runtime recreates it when rules change their watched roots.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export * as watch from './watch';
/// ```
pub mod watch;
/// What:
///     `pub use pipe::PipeJob` passes the decoded request job type at this folder's root.
/// Why:
///     The runtime event enum names the job type without reaching through the pipe module.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export { PipeJob } from './pipe';
/// ```
pub use pipe::PipeJob;
/// What:
///     `pub use service::run_command_line` passes the command-line entry point at this folder's root.
/// Why:
///     The binary calls one name for install,
///     start,
///     stop,
///     remove,
///     status and run.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export { runCommandLine } from './service';
/// ```
pub use service::run_command_line;
