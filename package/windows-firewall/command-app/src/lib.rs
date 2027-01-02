//! What:
//!     The wfwc commands a person types,
//!     with everything that decides kept apart from everything that touches Windows.
//! Why:
//!     Every command and every service reply is tested on Linux through the `Environment` trait.
//!
//! Files in this folder,
//! each using only files listed before it:
//!
//! - `iso_time.rs`:
//!   Windows event time text as Unix seconds.
//! - `setup_plan.rs`:
//!   what setup found and which steps remain.
//! - `takeover_plan.rs`:
//!   the takeover plan report read from the service program.
//! - `rule_shapes.rs`:
//!   plain rule choices and changed other-rule values.
//! - `environment.rs`:
//!   the trait every command uses to reach the machine.
//! - `other_rules.rs`:
//!   searching and blocking detection over other programs' rules.
//! - `whole_program_blocks.rs`:
//!   splitting blocking rules of an allow into policy names and removable rules.
//! - `path_case.rs`:
//!   spelling a path as Windows writes it on disk when Windows is present.
//! - `deletion_facts.rs`:
//!   facts from other rules and stored answers for change confirmations.
//! - `other_rule_decisions.rs`:
//!   finding rules of Windows or another program that still decide about a program or folder programs.
//! - `confirmed_check.rs`:
//!   the data the raised part receives and checks again.
//! - `raised_copy_answer_wait.rs`:
//!   the bound on one raised answer,
//!   its silent words and its outcome mapping.
//! - `stopped_build.rs`:
//!   grouping refused rows into the stopped list.
//! - `cli.rs`:
//!   clap's command tree and nearest-command spelling.
//! - `output.rs`:
//!   rendering screens and asking their questions.
//! - `change_flow.rs`:
//!   the shared confirmed-change path and outcome screens.
//! - `cmd_stopped.rs`:
//!   plain `wfwc`.
//! - `cmd_program_confirm.rs`:
//!   confirming and applying allow or block.
//! - `cmd_allow_block.rs`:
//!   `wfwc allow` and `wfwc block`.
//! - `cmd_open.rs`:
//!   `wfwc open`.
//! - `cmd_own_duration.rs`:
//!   choosing and confirming a new duration for an own answer.
//! - `cmd_own_rule.rs`:
//!   deleting or changing one of the person's own answers.
//! - `cmd_rules_list.rs`:
//!   `wfwc rules` with no words.
//! - `cmd_other_change.rs`:
//!   changing or deleting another program's rule.
//! - `cmd_rules_left_alone.rs`:
//!   `wfwc rules left alone`.
//! - `cmd_rules_search.rs`:
//!   `wfwc rules <words>`.
//! - `cmd_undo.rs`:
//!   `wfwc undo`.
//! - `cmd_setup.rs`:
//!   offering setup.
//! - `cmd_takeover.rs`:
//!   offering to take an older wfwc's place.
//! - `app.rs`:
//!   dispatching the parsed command line.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! export { runCommandLine } from './app.ts';
//! export type { Environment } from './environment.ts';
//! ```

/// Gives this test binary an empty home before main.
#[cfg(test)]
use monochromatic_empty_home as _;

/// What:
///     `mod cmd_doctor_older` declares the older-wfwc doctor cause and check.
/// Why:
///     The one cause and its dependent-check reason live in a sibling file under the line limit.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export * as cmd_doctor_older from './cmd_doctor_older.ts';
/// ```
mod cmd_doctor_older;

/// What:
///     `mod app` declares the command dispatcher.
/// Why:
///     The library entry point runs the same dispatcher the binary uses.
pub mod app;
/// What:
///     `mod change_flow` declares the shared confirmed-change path.
/// Why:
///     Every changing command saves undo and shows its outcome through one place.
pub mod change_flow;
/// What:
///     `mod cli` declares the clap command tree and its error handling.
/// Why:
///     Tests parse command lines directly through this module.
pub mod cli;
/// What:
///     `pub mod cli_command` declares the seven command variants in their sibling file.
/// Why:
///     `cli.rs` stays under the line limit.
pub mod cli_command;
/// What:
///     `mod cmd_allow_block` declares allow and block.
/// Why:
///     The dispatcher calls one function for both commands.
pub mod cmd_allow_block;
/// What:
///     `mod cmd_doctor` declares `wfwc doctor`.
/// Why:
///     Doctor reports every check and changes nothing.
pub mod cmd_doctor;
/// What:
///     `pub mod cmd_doctor_checks` declares doctor checks kept in a sibling file.
/// Why:
///     `cmd_doctor.rs` stays under the line limit.
pub mod cmd_doctor_checks;
/// What:
///     `mod cmd_doctor_places` declares the doctor check of decided programs and folders that are gone.
/// Why:
///     The check of the rules asks it too,
///     because an uninstalled program needs none.
mod cmd_doctor_places;
/// What:
///     `mod cmd_doctor_rules` declares doctor checks over stored answers and rules.
/// Why:
///     These checks live in a sibling file under the line limit.
pub mod cmd_doctor_rules;
/// What:
///     `mod cmd_open` declares `wfwc open`.
/// Why:
///     Opening a port has its own waiting-program and blocking-rule lookup.
pub mod cmd_open;
/// What:
///     `mod cmd_other_change` declares changing or deleting another rule.
/// Why:
///     The search hands a chosen rule to this flow.
pub mod cmd_other_change;
/// What:
///     `mod cmd_own_duration` declares changing an own answer's duration.
/// Why:
///     Duration choice and confirmation live beside the own-rule actions.
pub mod cmd_own_duration;
/// What:
///     `mod cmd_own_rule` declares deleting or changing an own answer.
/// Why:
///     The rules list hands a chosen stored answer to this flow.
pub mod cmd_own_rule;
/// What:
///     `mod cmd_program_confirm` declares program and folder confirmation.
/// Why:
///     Allow and block share the full-path confirmation and structured request.
pub mod cmd_program_confirm;
/// What:
///     `mod cmd_rules_left_alone` declares `wfwc rules left alone`.
/// Why:
///     One phrase shows every kept rule and folder grouped by reason and acts on a chosen number.
pub mod cmd_rules_left_alone;
/// What:
///     `mod cmd_rules_list` declares `wfwc rules` with no words.
/// Why:
///     Listing the person's own answers reads only the service.
pub mod cmd_rules_list;
/// What:
///     `mod cmd_rules_search` declares `wfwc rules <words>`.
/// Why:
///     Searching other rules reads and lists them as choices.
pub mod cmd_rules_search;
/// What:
///     `mod cmd_setup` declares the offer to set wfwc up or mend it.
/// Why:
///     Any command makes that offer when the background service cannot do its work.
pub mod cmd_setup;
/// What:
///     `mod cmd_stopped` declares plain `wfwc`.
/// Why:
///     Plain `wfwc` shows today's stopped list.
pub mod cmd_stopped;
/// What:
///     `mod cmd_takeover` declares the offer to take an older wfwc's place.
/// Why:
///     Every command except doctor meets an older wfwc through this one offer.
pub mod cmd_takeover;
/// What:
///     `mod cmd_undo` declares `wfwc undo`.
/// Why:
///     Undo asks the service what the last change was and confirms taking it back.
pub mod cmd_undo;
/// What:
///     `mod cmd_uninstall` declares `wfwc uninstall`.
/// Why:
///     The removal command asks once about decisions and runs the raised removal.
pub mod cmd_uninstall;
/// What:
///     `mod confirm_question` declares the hidden permission-confirmation entry.
/// Why:
///     The service starts `wfwc.exe` with it and reads its exit code.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export * as confirm_question from './confirm_question.ts';
/// ```
pub mod confirm_question;
/// What:
///     `mod confirmed_check` declares the elevated data shapes and their rechecks.
/// Why:
///     The raised part validates every confirmed change before acting.
pub mod confirmed_check;
/// What:
///     `pub mod confirmed_check_setup` declares the setup step and take-over resource checks.
/// Why:
///     The raised data file shapes stay under the line limit with one sibling file.
pub mod confirmed_check_setup;
/// What:
///     `mod deletion_facts` declares facts for deletion,
///     opening and undo confirmations.
/// Why:
///     Screens name another rule that still lets traffic through and count folder programs with own decisions.
pub mod deletion_facts;
/// What:
///     `mod environment` declares the trait every command works through.
/// Why:
///     The fake and the Windows host both implement this one trait.
pub mod environment;
/// What:
///     `mod firewall_network_text` names firewall-off network profiles in plain phrases.
/// Why:
///     Every warning names all off profiles instead of only the active one.
pub mod firewall_network_text;
/// What:
///     `mod iso_time` declares Windows event time parsing.
/// Why:
///     The stopped list speaks elapsed time from Windows' ISO text.
pub mod iso_time;
/// What:
///     `mod kept_reasons` declares matching the take-over report against current rules.
/// Why:
///     The rules list and search show reasons only for unchanged kept rules and kept folders.
pub mod kept_reasons;
/// What:
///     `mod other_rule_decisions` declares finders for rules still deciding after a deletion or undo.
/// Why:
///     Deletion and undo screens name the deciding rule from these sibling functions.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export * as other_rule_decisions from './other_rule_decisions.ts';
/// ```
pub mod other_rule_decisions;
/// What:
///     `mod other_rules` declares searching and blocking checks over other rules.
/// Why:
///     Both the rule search and the allowed-but-refused check use these filters.
pub mod other_rules;
/// What:
///     `mod output` declares screen printing and question asking.
/// Why:
///     No command repeats the non-terminal `--yes` rule.
pub mod output;
/// What:
///     `mod own_block_after_an_allow` declares the file `src/own_block_after_an_allow.rs`,
///     which finds out whether an earlier block still holds after an allow.
/// Why:
///     The outcome of a change is shown in one place,
///     and this question has enough of its own to stand beside it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // internal module `./own_block_after_an_allow`
/// ```
mod own_block_after_an_allow;
/// What:
///     `own_window` decides whether `wfwc` waits for Enter before a window of its own closes.
/// Why:
///     Somebody who starts it by a double click has to be able to read the end.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export * as own_window from './own_window.ts';
/// ```
pub mod own_window;
/// What:
///     `mod path_case` declares the command path-case wrapper.
/// Why:
///     Every command screen calls one path-case function that is plain on Linux.
mod path_case;
/// What:
///     `mod raised_copy_answer_wait` declares the raised answer bound,
///     its silent words and its outcome mapping.
/// Why:
///     These plain decisions are tested on Linux without the Windows host.
pub mod raised_copy_answer_wait;
/// What:
///     `mod rule_left_after_an_allow` declares the file `src/rule_left_after_an_allow.rs`,
///     which finds a rule of Windows or another program that still blocks an allowed program.
/// Why:
///     Whether everything or only some connections stay blocked decides what is said.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // internal module `./rule_left_after_an_allow`
/// ```
mod rule_left_after_an_allow;
/// What:
///     `mod rule_shapes` declares plain rule choice and changed-rule values.
/// Why:
///     Screens and service changes share these conversions.
pub mod rule_shapes;
/// What:
///     `mod saved` declares the per-person saved state records.
/// Why:
///     The Windows host stores and loads them as one JSON file.
pub mod saved;
/// What:
///     `mod setup_plan` declares the setup planner.
/// Why:
///     The steps setup plans are pure and tested on Linux.
pub mod setup_plan;
/// What:
///     `pub mod setup_run` declares the setup progress events and failure mappings.
/// Why:
///     The raised part and host share one mapping tested on Linux.
pub mod setup_run;
/// What:
///     `mod stopped_build` declares grouping refused rows into the stopped list.
/// Why:
///     The service counts per port and `wfwc` shows one line per program.
pub mod stopped_build;
/// What:
///     `pub mod takeover_direction` declares the started-direction choice for unknown plans.
/// Why:
///     A failed forward try that restored the old version must not read as a finished put-back.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export * as takeover_direction from './takeover_direction.ts';
/// ```
pub mod takeover_direction;
/// What:
///     `pub mod takeover_plan` declares the takeover plan report read from the service program.
/// Why:
///     Every command met by an older wfwc needs its counts and refusal reasons.
pub mod takeover_plan;
/// What:
///     `pub mod takeover_progress_view` declares how progress frames become terminal or plain lines.
/// Why:
///     What the console writes while taking over is pure and tested on Linux.
pub mod takeover_progress_view;
/// What:
///     `pub mod takeover_run_tracking` declares remembering the forward step that failed.
/// Why:
///     Rollback lines must not replace the step named on the failure screen.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export * as takeover_run_tracking from './takeover_run_tracking.ts';
/// ```
pub mod takeover_run_tracking;
/// What:
///     `mod uninstall_plan` declares the pure decisions of removing wfwc.
/// Why:
///     Which answers last and which Windows rules go are tested on Linux.
pub mod uninstall_plan;
/// What:
///     `mod uninstall_types` declares the removal inventory,
///     choice and outcome.
/// Why:
///     The command,
///     the raised copy and the fake share these plain values.
pub mod uninstall_types;
/// What:
///     `mod waiting_program` declares the mapping from service reply rows to the waiting-program value.
/// Why:
///     `wfwc open` and `wfwc rules` share one decision about named and unnamed listeners.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export * as waiting_program from './waiting_program.ts';
/// ```
pub mod waiting_program;
/// What:
///     `mod whole_program_blocks` declares splitting blocking rules of an allow.
/// Why:
///     Policy names and removable rules come from one place beside the other rule helpers.
pub mod whole_program_blocks;

/// What:
///     `mod allow_block_tests` declares the controls for `wfwc allow` and `wfwc block`,
///     their questions and every service reply.
/// Why:
///     These controls cover the lookup results,
///     folder and program confirmations and the allow/block exit codes.
#[cfg(test)]
#[path = "allow_block_tests.rs"]
mod allow_block_tests;
/// What:
///     `mod cli_tests` declares the command line parsing,
///     help,
///     mistyped command and question-answering controls.
/// Why:
///     These controls cover every parsed line kind and the nearest-command spelling.
#[cfg(test)]
#[path = "cli_tests.rs"]
mod cli_tests;
/// What:
///     `mod doctor_older_tests` declares the `wfwc doctor` controls around an older wfwc.
/// Why:
///     These controls prove one cause is first and dependent checks stay not checked with its reason.
#[cfg(test)]
#[path = "doctor_older_tests.rs"]
mod doctor_older_tests;
/// What:
///     `mod doctor_tests` declares the `wfwc doctor` controls for every check,
///     its endings and the exit codes.
/// Why:
///     These controls prove doctor reports each check result and changes nothing.
#[cfg(test)]
#[path = "doctor_tests.rs"]
mod doctor_tests;
/// What:
///     `mod fake_environment_tests` declares the scripted fake and its helpers.
/// Why:
///     Every command test runs against one fake environment.
#[cfg(test)]
#[path = "fake_environment_tests.rs"]
mod fake_environment_tests;
/// What:
///     `mod left_alone_tests` declares the left-alone reason and search controls.
/// Why:
///     These controls cover the rules list sentence,
///     the search reasons and the all-at-once list.
#[cfg(test)]
#[path = "left_alone_tests.rs"]
mod left_alone_tests;
/// What:
///     `mod open_undo_tests` declares the `wfwc open` and `wfwc undo` controls,
///     their questions and every service reply.
/// Why:
///     These controls cover the port check,
///     blocking-rule deletion and undo endings.
#[cfg(test)]
#[path = "open_undo_tests.rs"]
mod open_undo_tests;
/// What:
///     `mod output_tests` declares the tests of asking a question.
/// Why:
///     Nothing may be asked where the output goes to a file or to another program.
#[cfg(test)]
#[path = "output_tests.rs"]
mod output_tests;
/// What:
///     `mod pure_tests` declares the isolated pure-decision controls:
///     saved state,
///     Windows time text,
///     elevated data and rule filters.
/// Why:
///     These controls cover the decisions that need no Windows host.
#[cfg(test)]
#[path = "pure_tests.rs"]
mod pure_tests;
/// What:
///     `mod raised_copy_answer_wait_tests` declares the controls for the raised answer wait.
/// Why:
///     These controls prove a stalled raised answer ends as silence with its plain line.
#[cfg(test)]
#[path = "raised_copy_answer_wait_tests.rs"]
mod raised_copy_answer_wait_tests;
/// What:
///     `mod rules_setup_tests` declares the controls for `wfwc rules`,
///     rule changes and `wfwc setup`.
/// Why:
///     These controls cover the list,
///     search,
///     own-answer changes and the setup offer and steps.
#[cfg(test)]
#[path = "rules_setup_tests.rs"]
mod rules_setup_tests;
/// What:
///     `mod rules_unanswered_tests` declares the own-first rules list controls.
/// Why:
///     These controls prove grouped unanswered answers keep the shown numbers and reachable rest.
#[cfg(test)]
#[path = "rules_unanswered_tests.rs"]
mod rules_unanswered_tests;
/// What:
///     `mod stopped_tests` declares the controls for plain `wfwc` and every service state around the stopped list.
/// Why:
///     These controls cover the stopped list grouping and the service state screens.
#[cfg(test)]
#[path = "stopped_tests.rs"]
mod stopped_tests;
/// What:
///     `mod takeover_tests` declares controls for taking an older wfwc's place.
/// Why:
///     Every command except doctor offers it once with the plan's numbers.
#[cfg(test)]
#[path = "takeover_tests.rs"]
mod takeover_tests;
/// What:
///     `mod timing_tests` declares timing controls with 2000 rules.
/// Why:
///     Commands must answer within a second when nothing has to be searched.
#[cfg(test)]
#[path = "timing_tests.rs"]
mod timing_tests;
/// What:
///     `mod uninstall_tests` declares removal command and plan controls.
/// Why:
///     These controls cover the removal branches on Linux.
#[cfg(test)]
#[path = "uninstall_tests.rs"]
mod uninstall_tests;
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

/// What:
///     `pub use app::run_command_line` passes the command runner at the crate root.
/// Why:
///     The binary and tests call one function to run a command line.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export { runCommandLine } from './app.ts';
/// ```
pub use app::run_command_line;
/// What:
///     `pub use environment::Environment` passes the environment trait at the crate root.
/// Why:
///     The Windows host and Linux test fake implement this one trait.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export type { Environment } from './environment.ts';
/// ```
pub use environment::Environment;
