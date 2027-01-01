//! What:
//!     The wfwc background service decisions and Windows driver.
//! Why:
//!     The service is the only program that changes Windows Firewall rules,
//!     and its deciding half takes plain values and events so every branch runs on Linux.
//!
//! Files in this folder,
//! each using only files listed before it:
//!
//! - `data.rs`:
//!   the persisted state records.
//! - `paths.rs`:
//!   watch roots,
//!   version roots and where a path lies.
//! - `places_of_a_program.rs`:
//!   where a program can be after an update.
//! - `other_rule.rs`:
//!   translation between message and Windows plain firewall rules.
//! - `state_store.rs`:
//!   the one versioned state file.
//! - `reconcile.rs`:
//!   desired Windows rules compared with the rules Windows holds.
//! - `core.rs`:
//!   the pure service state and read replies.
//! - `refusals.rs`:
//!   refused connection counting,
//!   hiding and the undecided queue.
//! - `folders.rs`:
//!   putting found files into the state.
//! - `folder_checks.rs`:
//!   notices,
//!   whose turn it is and what a look at a folder changes.
//! - `changes.rs`:
//!   every changing request,
//!   seen preconditions and undo.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! export * from './data.ts';
//! export * from './core.ts';
//! ```

/// Gives this test binary an empty home before main.
#[cfg(test)]
use monochromatic_empty_home as _;

/// What:
///     `mod change_reply` declares the changed reply builder.
/// Why:
///     The reply carries plan conflicts so a command can report them.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export * as change_reply from './change_reply.ts';
/// ```
pub mod change_reply;
/// What:
///     `mod changes` declares the file `src/changes.rs` with every changing request.
/// Why:
///     The pipe server sends every change through this one decision path.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export * as changes from './changes.ts';
/// ```
pub mod changes;
/// What:
///     `mod changes_answer_over_rules` declares allowing a program over blocking rules as one change.
/// Why:
///     That combined change lives in a sibling file under the repository line limit.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export * as changes_answer_over_rules from './changes_answer_over_rules.ts';
/// ```
mod changes_answer_over_rules;
/// What:
///     `mod changes_answers` declares the answer-change undo record and plan methods.
/// Why:
///     These methods live beside the changing module under the repository line limit.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export * as changes_answers from './changes_answers.ts';
/// ```
mod changes_answers;
/// What:
///     `mod changes_helpers` declares the stored-answer lookup helpers.
/// Why:
///     The changing requests share one exact-answer and replacement-index lookup.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // internal module `./changes_helpers`
/// ```
mod changes_helpers;
/// What:
///     `mod changes_open_port` declares opening a port over one blocking rule as one change.
/// Why:
///     That combined change lives in a sibling file under the repository line limit.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export * as changes_open_port from './changes_open_port.ts';
/// ```
mod changes_open_port;
/// What:
///     `mod changes_other` declares the other-rule and undo changing methods.
/// Why:
///     These methods live beside the changing module under the repository line limit.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export * as changes_other from './changes_other.ts';
/// ```
mod changes_other;
/// What:
///     `mod changes_types` declares the shared changing observation helpers and outcome values.
/// Why:
///     The changing modules share these types without putting them all in one file.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export * as changes_types from './changes_types.ts';
/// ```
mod changes_types;
/// What:
///     `mod connection_keys` declares connection keys and caps for hidden-identity clients.
/// Why:
///     Anonymous clients cannot bypass the per-user place limit.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export * as connection_keys from './connection_keys.ts';
/// ```
pub mod connection_keys;
/// What:
///     `mod connection_limits` declares the global and per-user pipe connection counters.
/// Why:
///     The listener uses one guard type so refused connections never change counts.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export * as connection_limits from './connection_limits.ts';
/// ```
pub mod connection_limits;
/// What:
///     `mod core` declares the file `src/core.rs` with the pure decision state.
/// Why:
///     Every event and request updates or reads this one state.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export * as core from './core.ts';
/// ```
pub mod core;
/// What:
///     `mod core_cache` declares the sibling file with the present-file,
///     signature-cache and recording methods.
/// Why:
///     The core module stays under the repository line limit without changing the state type.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export * as core_cache from './core_cache.ts';
/// ```
mod core_cache;
/// What:
///     `mod core_stopped_view` declares the sibling stopped-view implementation.
/// Why:
///     The core's stopped list reply lives under the repository line limit in its own file.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // internal module `./core_stopped_view`
/// ```
mod core_stopped_view;
/// What:
///     `mod data` declares the persisted state records.
/// Why:
///     Every module reads or writes those records.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export * as data from './data.ts';
/// ```
pub mod data;
/// What:
///     `mod decisions_about_a_running_program` declares the file `src/decisions_about_a_running_program.rs`,
///     which finds the decisions about a program that Windows names by its real path.
/// Why:
///     Listing,
///     asking and forgetting refusals all have to know a program behind a link.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // internal module `./decisions_about_a_running_program`
/// ```
mod decisions_about_a_running_program;
/// What:
///     `mod folder_checks` decides which look at a watched folder comes next and what its result changes.
/// Why:
///     A change is looked at where it happened,
///     and full checks rest in proportion to the time they need.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export * as folder_checks from './folder_checks.ts';
/// ```
pub mod folder_checks;
/// What:
///     `mod folders` declares the file `src/folders.rs`,
///     which puts found files into the state.
/// Why:
///     Looks after a notice and full checks update known program files.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export * as folders from './folders.ts';
/// ```
pub mod folders;
/// What:
///     `mod folders_schedule` says for which files the signature is needed.
/// Why:
///     Reading a signature reads the whole file.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export * as folders_schedule from './folders_schedule.ts';
/// ```
mod folders_schedule;
/// What:
///     `pub mod older_installation` declares the older installation detector.
/// Why:
///     Install refuses an older wfwc version before changing anything.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export * as older_installation from './older_installation.ts';
/// ```
pub mod older_installation;
/// What:
///     `mod other_rule` declares the file `src/other_rule.rs` with rule translations.
/// Why:
///     Changing another program's rule exchanges message and plain firewall rule values.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export * as other_rule from './other_rule.ts';
/// ```
pub mod other_rule;
/// What:
///     `mod path_as_written_on_disk` declares the file `src/path_as_written_on_disk.rs`,
///     which writes the path of a decision with the letters as on disk.
/// Why:
///     Storing,
///     listing and undoing a decision all show its path the same way.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // internal module `./path_as_written_on_disk`
/// ```
mod path_as_written_on_disk;
/// What:
///     `mod paths` declares the file `src/paths.rs` with watch-root and version-root helpers.
/// Why:
///     Folder scans,
///     notices and the runtime watcher share those paths.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export * as paths from './paths.ts';
/// ```
pub mod paths;
/// What:
///     `pub mod pipe_instance_order` declares the ordering helper for waiting pipe instances.
/// Why:
///     The next instance is made before the current one is handed over or closed.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export * as pipe_instance_order from './pipe_instance_order.ts';
/// ```
pub mod pipe_instance_order;
/// What:
///     `mod places_of_a_program` lists where a program can be after an update.
/// Why:
///     The service looks at these places instead of searching the folder.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export * as places_of_a_program from './places_of_a_program.ts';
/// ```
pub mod places_of_a_program;
/// What:
///     `pub mod popup_answer` declares the answer-line parser and stored-rule builder.
/// Why:
///     Everything the window hands back is checked before any change is applied.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export * as popup_answer from './popup_answer.ts';
/// ```
pub mod popup_answer;
/// What:
///     `mod popup_countdown_flow` declares the countdown answer and quiet-wait methods.
/// Why:
///     Those flow methods live in a sibling file under the repository code-line limit.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as popup_countdown_flow from './popup_countdown_flow';
/// ```
mod popup_countdown_flow;
/// What:
///     `pub mod popup_flow` declares applying pop-up answers and permission waiting.
/// Why:
///     The runtime calls these pure decision methods after the window answers.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export * as popup_flow from './popup_flow.ts';
/// ```
pub mod popup_flow;
/// What:
///     `mod popup_permission_flow` declares permission confirmation and quiet-wait methods.
/// Why:
///     Those flow methods live in a sibling file under the repository code-line limit.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as popup_permission_flow from './popup_permission_flow';
/// ```
mod popup_permission_flow;
/// What:
///     `pub mod popup_question` declares the JSON question builder for the window.
/// Why:
///     One typed value builds the line the window reads.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export * as popup_question from './popup_question.ts';
/// ```
pub mod popup_question;
/// What:
///     `pub mod popup_session` declares the signed-in session choice for the pop-up.
/// Why:
///     Only the active administrator at the screen may see a window.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export * as popup_session from './popup_session.ts';
/// ```
pub mod popup_session;
/// What:
///     `pub mod popup_types` declares the transient pop-up values.
/// Why:
///     The core and flow share these plain types without depending on each other.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export * as popup_types from './popup_types.ts';
/// ```
pub mod popup_types;
/// What:
///     `pub mod port_conflicts` declares the port-allow listener conflict check.
/// Why:
///     A blocked program listening on an opened port must be reported as a conflict.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export * as port_conflicts from './port_conflicts.ts';
/// ```
pub mod port_conflicts;
/// What:
///     `mod programs_new_today` declares the file `src/programs_new_today.rs`,
///     which counts the programs that appeared today in a folder with a decision.
/// Why:
///     The scan notes them and the answers list shows their number.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // internal module `./programs_new_today`
/// ```
mod programs_new_today;
/// What:
///     `mod reconcile` declares the file `src/reconcile.rs` with the Windows rule plan.
/// Why:
///     The core uses the plan after every change,
///     at start and now and then.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export * as reconcile from './reconcile.ts';
/// ```
pub mod reconcile;
/// What:
///     `mod refusal_cause` declares the file `src/refusal_cause.rs`,
///     which converts refusals and questions into the rule matcher's input.
/// Why:
///     The refusal recorder and the pop-up answer check share that pure conversion.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export * as refusal_cause from './refusal_cause.ts';
/// ```
mod refusal_cause;
/// What:
///     `mod refusals` declares the file `src/refusals.rs` with refusal recording and expiry.
/// Why:
///     New refusals and time passing both change the stopped and answer state.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export * as refusals from './refusals.ts';
/// ```
pub mod refusals;
/// What:
///     `mod refusals_before_an_allow` takes refusals off the list that an allow has overtaken.
/// Why:
///     Recording a refusal and changing a decision both need it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export * from './refusals_before_an_allow.ts';
/// ```
mod refusals_before_an_allow;
/// What:
///     `mod refusals_questions` declares the hiding and question rules.
/// Why:
///     These rules live in a sibling file under the repository line limit.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export * as refusals_questions from './refusals_questions.ts';
/// ```
mod refusals_questions;
/// What:
///     `mod schedule` declares the runtime wake schedule.
/// Why:
///     The idle wait rule is pure and tested on Linux.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export * as schedule from './schedule.ts';
/// ```
pub mod schedule;
/// What:
///     `pub mod start_failure` declares the stopped-start message builder.
/// Why:
///     Commands name the recorded reason instead of Event Viewer.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export * as start_failure from './start_failure.ts';
/// ```
pub mod start_failure;
/// What:
///     `mod state_store` declares the file `src/state_store.rs` with the service state file.
/// Why:
///     The runtime loads and saves the one state file through these functions.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export * as state_store from './state_store.ts';
/// ```
pub mod state_store;
/// What:
///     `pub mod takeover_command_failure` declares the service command failure and its ending name.
/// Why:
///     The command writes a structured ending line and keeps readable error text for people.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export * as takeover_command_failure from './takeover_command_failure.ts';
/// ```
pub mod takeover_command_failure;
/// What:
///     `mod takeover_coverage` declares the old-rule coverage decisions.
/// Why:
///     Each older wfwc rule is covered and removed or kept with its reason.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export * as takeover_coverage from './takeover_coverage.ts';
/// ```
mod takeover_coverage;
/// What:
///     `pub mod takeover_files` declares the shared older and new file names.
/// Why:
///     Takeover keeps old files under one fixed suffix.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export * as takeover_files from './takeover_files.ts';
/// ```
pub mod takeover_files;
/// What:
///     `pub mod takeover_fingerprint` declares the staged program file fingerprint.
/// Why:
///     The end of takeover checks that the active service program is the staged one.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export * as takeover_fingerprint from './takeover_fingerprint.ts';
/// ```
pub mod takeover_fingerprint;
/// What:
///     `pub mod takeover_journal` declares the resumable takeover journal.
/// Why:
///     A killed takeover continues from its recorded phase and rollback restores removed rules.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export * as takeover_journal from './takeover_journal.ts';
/// ```
pub mod takeover_journal;
/// What:
///     `pub mod takeover_kept` declares the trusted report reader and reason mapping.
/// Why:
///     The service hands the signed-in person the reasons the private report holds.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export * as takeover_kept from './takeover_kept.ts';
/// ```
pub mod takeover_kept;
/// What:
///     `pub mod takeover_old` declares the older watch list and metadata readers.
/// Why:
///     Takeover reads the exact version 1 formats the older version wrote.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export * as takeover_old from './takeover_old.ts';
/// ```
pub mod takeover_old;
/// What:
///     `mod takeover_origin` declares the older rule origin reader.
/// Why:
///     Every older wfwc rule is tied to a folder,
///     a program or unreadable identity.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export * as takeover_origin from './takeover_origin.ts';
/// ```
mod takeover_origin;
/// What:
///     `pub mod takeover_plan` declares the pure takeover planner.
/// Why:
///     One planner gives both dry-run numbers and apply values.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export * as takeover_plan from './takeover_plan.ts';
/// ```
pub mod takeover_plan;
/// What:
///     `mod takeover_plan_folders` declares the older folder checks and reasons.
/// Why:
///     The planner and coverage share them under the repository line limit.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export * as takeover_plan_folders from './takeover_plan_folders.ts';
/// ```
mod takeover_plan_folders;
/// What:
///     `pub mod takeover_prepared` declares the prepared state and report writer.
/// Why:
///     New state and report are written whole before the old service stops.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export * as takeover_prepared from './takeover_prepared.ts';
/// ```
pub mod takeover_prepared;
/// What:
///     `mod takeover_programs` declares single-program answer building.
/// Why:
///     Single programs become one answer each with signer looked up.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export * as takeover_programs from './takeover_programs.ts';
/// ```
mod takeover_programs;
/// What:
///     `pub mod takeover_report` declares the plan report types.
/// Why:
///     The dry-run prints these counts and kept items before confirmation.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export * as takeover_report from './takeover_report.ts';
/// ```
pub mod takeover_report;
/// What:
///     `pub mod takeover_rollback_files` declares restoring old files and deleting leftovers.
/// Why:
///     Going back from every state twice is pure filesystem work tested on Linux.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export * as takeover_rollback_files from './takeover_rollback_files.ts';
/// ```
pub mod takeover_rollback_files;
/// What:
///     `pub mod takeover_service_settings` declares the shared service configuration and old settings.
/// Why:
///     Fresh install and takeover write one setup and rollback restores the old settings.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export * as takeover_service_settings from './takeover_service_settings.ts';
/// ```
pub mod takeover_service_settings;
/// What:
///     `pub mod takeover_shutdown` declares the decision that keeps the saved step while Windows shuts down.
/// Why:
///     Starting a service fails during shutdown and must not put the older version back halfway.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export * as takeover_shutdown from './takeover_shutdown.ts';
/// ```
pub mod takeover_shutdown;
/// What:
///     `pub mod takeover_start_wait` declares when a starting service is waited for or timed out.
/// Why:
///     After a restart the older service may take longer than twenty seconds to start.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export * as takeover_start_wait from './takeover_start_wait.ts';
/// ```
pub mod takeover_start_wait;
/// What:
///     `pub mod takeover_step_error` declares the step failure value with its structured reason.
/// Why:
///     The console shows why a step failed and names the file or service it is about.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export * as takeover_step_error from './takeover_step_error.ts';
/// ```
pub mod takeover_step_error;
/// What:
///     `pub mod takeover_stored_rule` declares the journal's serializable firewall rule.
/// Why:
///     Rollback restores removed older rules exactly from the journal.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export * as takeover_stored_rule from './takeover_stored_rule.ts';
/// ```
pub mod takeover_stored_rule;
/// What:
///     `pub mod takeover_trust` declares the watch-file rights decision.
/// Why:
///     Untrusted older watch files are refused before any takeover.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export * as takeover_trust from './takeover_trust.ts';
/// ```
pub mod takeover_trust;
/// What:
///     `pub mod trouble` declares the once-at-start and once-at-end trouble log state.
/// Why:
///     Runtime troubles are logged only when they change.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export * as trouble from './trouble.ts';
/// ```
pub mod trouble;
/// What:
///     `mod undo_earlier` declares the helper that records what an answer edit brings back.
/// Why:
///     The undo record stores the earlier decision or that nobody had decided before the change.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // internal module `./undo_earlier`
/// ```
mod undo_earlier;
/// What:
///     `mod undo_view` declares the last-change view built from the undo record.
/// Why:
///     Commands read the one service undo truth through this pure builder.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export * as undo_view from './undo_view.ts';
/// ```
pub mod undo_view;
/// What:
///     `pub mod waiting_program_views` declares the mapping from listening rows to reply rows.
/// Why:
///     The read channel answers waiting programs from these plain rows.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export * as waiting_program_views from './waiting_program_views.ts';
/// ```
pub mod waiting_program_views;

/// What:
///     `pub use core::ServiceCore` passes the pure decision core at the crate root.
/// Why:
///     Tests and the Windows runtime share the same type.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export { ServiceCore } from './core.ts';
/// ```
pub use core::ServiceCore;
/// What:
///     `pub use data::ServiceData` passes the persisted state record at the crate root.
/// Why:
///     The state store and runtime name this one type.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export { ServiceData } from './data.ts';
/// ```
pub use data::ServiceData;

/// What:
///     `pub mod win` declares the Windows-only driver folder.
/// Why:
///     The crate root compiles on Linux while every Windows call lives behind this module.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export * as win from './win';
/// ```
#[cfg(windows)]
pub mod win;
