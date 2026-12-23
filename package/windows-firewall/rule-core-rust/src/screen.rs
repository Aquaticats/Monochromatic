//! What:
//!     One place that writes every word a person reads in `wfwc`:
//!     a screen is logical lines with emphasis plus,
//!     where it asks,
//!     the question at the end.
//! Why:
//!     No other part of `wfwc` writes words of its own;
//!     values come in and plain or coloured text comes out.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! export class Screen { lines: Line[]; question?: Question; render(options: RenderOptions): string; }
//! export function renderScreen(screen: Screen, options: RenderOptions): string;
//! ```

/// What:
///     `mod allow_over_rules_lines` declares the file with the lines naming blocking rules an allow deletes.
/// Why:
///     It holds the note builders beside the screens while each file stays under the line limit.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // internal module `./allow_over_rules_lines`
/// ```
mod allow_over_rules_lines;
/// What:
///     `screen::answer_deletion` builds screens for forgetting one of the person's own answers.
/// Why:
///     Program,
///     folder and port answer deletion wording lives beside the other change screens.
mod answer_deletion;
/// What:
///     `screen::changes` builds confirmation screens for allowing,
///     blocking,
///     opening a port and undoing.
/// Why:
///     Every question about a change uses one place for its wording and answers.
mod changes;
/// What:
///     `screen::command_states` builds the command-state screens the recording does not show.
/// Why:
///     Long searches,
///     changed facts and unanswered services need one shared voice too.
mod command_states;
/// What:
///     `screen::command_values` holds the plain setup and duration-change screen values.
/// Why:
///     Setup and duration screens take plain records like every other screen.
mod command_values;
/// What:
///     `screen::doctor_screen` builds the doctor report screen.
/// Why:
///     Doctor's words come from the one screen place like every other word.
mod doctor_screen;
/// What:
///     `screen::duration_confirmation` builds the screen that confirms a new rule duration.
/// Why:
///     Changing how long an answer lasts asks once with both durations named.
mod duration_confirmation;
/// What:
///     `screen::exports` re-exports every screen builder and layout value for callers.
/// Why:
///     This file stays under the line limit while the public names remain on `screen`.
mod exports;
/// What:
///     `mod folder_allow_values` declares the file with the folder allow screen value.
/// Why:
///     Its definition sits apart from the main values file so both stay under the line limit.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // internal module `./folder_allow_values`
/// ```
mod folder_allow_values;
/// What:
///     `screen::folder_row_counts` puts the numbers behind a folder into words.
/// Why:
///     The rows stay about their layout.
mod folder_row_counts;
/// What:
///     `screen::layout` holds spans,
///     lines,
///     wrapping and colouring.
/// Why:
///     Emphasis and width layout happen here before any screen words are joined.
mod layout;
/// What:
///     `screen::left_alone` builds the summary,
///     folder and full-list screens for rules the take-over left alone.
/// Why:
///     The person finds those rules in the rules list and search screens in one voice.
mod left_alone;
/// What:
///     `screen::open_port_confirmation` builds the question before a port is opened to visitors.
/// Why:
///     It speaks about programs,
///     rules and networks at once,
///     which is enough for a file of its own.
mod open_port_confirmation;
/// What:
///     `open_port_values` holds the blocking rule and waiting-program values for opening a port.
/// Why:
///     The main values file stays under the repository line limit with these types in a sibling.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export * as open_port_values from './open_port_values.ts';
/// ```
mod open_port_values;
/// What:
///     `screen::other_rule_decisions` holds the values naming a rule of Windows or another program that decides.
/// Why:
///     The main values file stays under the repository line limit with these types in a sibling.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export * as other_rule_decisions from './other_rule_decisions.ts';
/// ```
mod other_rule_decisions;
/// What:
///     `screen::outcomes` builds screens after an answer:
///     permission,
///     done and failure.
/// Why:
///     Outcome wording is part of the one screen place and not of the command loop.
mod outcomes;
/// What:
///     `screen::own_block_wins` says after an allow that an earlier block still holds.
/// Why:
///     Two folders can lead to one program,
///     and then "Done."
///     alone would be untrue.
mod own_block_wins;
/// What:
///     `screen::program_command` writes a program path and its arguments as a person can type them.
/// Why:
///     After going back the screen must name the new program with its full path and quotes around spaces.
mod program_command;
/// What:
///     `screen::program_policy_refusal` builds the refusal when a policy rule keeps a program off the internet.
/// Why:
///     `wfwc allow` names that rule and asks nothing when whoever manages this PC set it.
mod program_policy_refusal;
/// What:
///     `screen::question` holds the question at the end of a screen and what each answer means.
/// Why:
///     The command loop reads meanings instead of spelling prompt words again.
mod question;
/// What:
///     `screen::render` builds and renders one screen into its final text.
/// Why:
///     Rendering lives in its own file under the repository code-line limit.
mod render;
/// What:
///     `screen::rows` lays out numbered rows and their aligned columns.
/// Why:
///     Stopped lists,
///     choice lists and rules lists share one column alignment that measures non-ASCII width.
mod rows;
/// What:
///     `screen::rule_change_confirmation` builds the question before a rule change
///     and the refusal for a managed rule.
/// Why:
///     Confirmation and refusal wording lives beside the rule-change choices.
mod rule_change_confirmation;
/// What:
///     `screen::rule_changes` builds the screens for changing an existing rule,
///     including its duration,
///     port and audience choices.
/// Why:
///     What follows `c` for the person's rules and other rules lives in one screen place.
mod rule_changes;
/// What:
///     `screen::rule_choices` describes and lays out one existing firewall rule choice.
/// Why:
///     Two same-named rules need their own descriptions and port details before either changes.
mod rule_choices;
/// What:
///     `rule_deletion_text` writes what remains after one rule is deleted.
/// Why:
///     The rule deletion confirmation needs the sentence in a sibling module for the line limit.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { deletionConsequenceText } from './rule_deletion_text.ts';
/// ```
mod rule_deletion_text;
/// What:
///     `screen::rule_order` chooses which stored answers the rules list shows and in what order.
/// Why:
///     Own answers come first and the cap on unanswered answers keeps the screen usable.
mod rule_order;
/// What:
///     `screen::rule_rows` lays out one stored rule row and its details.
/// Why:
///     The rules list and the accepted duration rows share this row wording and alignment.
mod rule_rows;
/// What:
///     `screen::rules` builds the rules list,
///     rule choices and deletion confirmation screens.
/// Why:
///     `wfwc rules` and deleting one of Windows' rules live together.
mod rules;
/// What:
///     `screen::run_values` holds the plain failure and result values the run screens read.
/// Why:
///     The run outcome values cross to the raised part as JSON and keep one home.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export * as run_values from './run_values.ts';
/// ```
mod run_values;
/// What:
///     `screen::setup_mend_screens` builds the end screens of a repair after setup already ran.
/// Why:
///     A mend reports only what it did instead of printing the first-setup end.
mod setup_mend_screens;
/// What:
///     `screen::setup_screens` builds the setup plan and outcome screens.
/// Why:
///     `wfwc setup` says what it will do and what holds at the end.
mod setup_screens;
/// What:
///     `screen::stopped` builds the stopped list and the first notices and errors around a word.
/// Why:
///     Plain `wfwc` and typing a missing name share the stopped and lookup wording.
mod stopped;
/// What:
///     `screen::takeover_alerts` maps raw planner messages to plain problem kinds.
/// Why:
///     Every takeover screen needs plain alerts without internal service words.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export * as takeover_alerts from './takeover_alerts.ts';
/// ```
mod takeover_alerts;
/// What:
///     `screen::takeover_ending_screens` builds failure,
///     put-back and interrupted screens that name the started program.
/// Why:
///     Those screens live beside the progress screens under the file line limit.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export * as takeover_ending_screens from './takeover_ending_screens.ts';
/// ```
mod takeover_ending_screens;
/// What:
///     `screen::takeover_failure_phrase` names the take-over step whose progress line came last.
/// Why:
///     Failure screens name the forward step in plain words without showing machine words.
mod takeover_failure_phrase;
/// What:
///     `screen::takeover_offer` builds the offer screen and its measured duration phrase.
/// Why:
///     The one-question offer lives in its own file under the line limit.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export * as takeover_offer from './takeover_offer.ts';
/// ```
mod takeover_offer;
/// What:
///     `screen::takeover_outcomes` builds the other takeover outcome screens and doctor words.
/// Why:
///     Decline,
///     non-terminal,
///     not-built and failure wording live in one sibling file.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export * as takeover_outcomes from './takeover_outcomes.ts';
/// ```
mod takeover_outcomes;
/// What:
///     `screen::takeover_refusals` builds the refusal and unreadable screens.
/// Why:
///     Refused plans and unreadable parts share plain wording and advice.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export * as takeover_refusals from './takeover_refusals.ts';
/// ```
mod takeover_refusals;
/// What:
///     `screen::takeover_run_screens` builds the progress,
///     done and failure screens.
/// Why:
///     Running the take-over needs its one place for words like every other screen.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export * as takeover_run_screens from './takeover_run_screens.ts';
/// ```
mod takeover_run_screens;
/// What:
///     `screen::takeover_service_start_text` writes the counting line while the service starts.
/// Why:
///     Starting can outlast twenty seconds after a restart and must still say what is waited for.
mod takeover_service_start_text;
/// What:
///     `screen::text` turns counts,
///     times and external names into safe spoken text.
/// Why:
///     Every screen needs the same singular,
///     plural and sanitizing rules.
mod text;
/// What:
///     `screen::unanswered_group` writes the compact group of answers nobody gave.
/// Why:
///     `wfwc rules` keeps its restart wording once and shows each full path in one row.
mod unanswered_group;
/// What:
///     `screen::undo_confirmation` builds the confirmation screen before undo.
/// Why:
///     Undo names the earlier change and says what returns.
mod undo_confirmation;
/// What:
///     `screen::undo_rule_outcome` builds restored-rule sentences and their durations.
/// Why:
///     The undo screen stays under the line limit with these sentence builders in a sibling.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export * as undo_rule_outcome from './undo_rule_outcome.ts';
/// ```
mod undo_rule_outcome;
/// What:
///     `screen::uninstall_effects` counts decisions by kind and writes what removing each kind does.
/// Why:
///     The removal screens name only effects that hold for the decision kinds present.
mod uninstall_effects;
/// What:
///     `screen::uninstall_screens` builds the screens for removing wfwc.
/// Why:
///     The one question about decisions and the done screen live beside every other screen.
mod uninstall_screens;
/// What:
///     `screen::uninstall_wording` holds the ending-decision sentences and indentation helper.
/// Why:
///     The removal screens share those sentences and stay within the file budget.
mod uninstall_wording;
/// What:
///     `screen::values` holds the plain values every screen builder receives.
/// Why:
///     Values in and text out keeps screens free of printing,
///     files,
///     clocks and Windows.
mod values;
/// What:
///     `screen::what_a_folder_is` says before a decision that a folder is a link,
///     or that Windows itself is in it.
/// Why:
///     The number of programs alone does not tell either.
mod what_a_folder_is;
/// What:
///     `pub use exports::*` re-exports every screen builder,
///     screen value and layout value that `screen/exports.rs` names.
/// Why:
///     Callers import `screen::doctor_screen`,
///     `screen::rules_list_screen` and the rest from this one `screen` module,
///     while the re-exports stay in a sibling file that keeps this file under the line limit.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export * from './exports.ts';
/// ```
pub use exports::*;

/// What:
///     `Screen` is one screen's logical lines plus,
///     where it asks,
///     the question at the end.
/// Why:
///     Every screen is a plain value a test can compare as a whole and the command loop can print and ask.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class Screen {
///   constructor(readonly lines: Line[], readonly question?: Question) {}
///   render(options: RenderOptions): string;
/// }
/// ```
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Screen {
    /// The lines printed before the question,
    /// including blank lines.
    pub lines: Vec<Line>,
    /// The question at the end of the screen,
    /// or `None` when the screen only reports.
    pub question: Option<Question>,
}

/// What:
///     `mod added_tests` declares the sidecar controls for the added rule-change,
///     deletion and confirmation screens in `screen_added_tests.rs`.
/// Why:
///     `#[cfg(test)]` compiles these controls only in a test run,
///     so the shipped library carries no test data.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // import './screen_added_tests.ts';
/// ```
#[cfg(test)]
#[path = "screen_added_tests.rs"]
mod added_tests;
/// Own-answer deletion screen controls,
/// compiled only for a test run.
#[cfg(test)]
#[path = "screen_answer_deletion_tests.rs"]
mod answer_deletion_tests;
/// Approved recording screen controls,
/// compiled only for a test run.
#[cfg(test)]
#[path = "screen_approved_tests.rs"]
mod approved_tests;
/// Command and setup screen controls,
/// compiled only for a test run.
#[cfg(test)]
#[path = "screen_command_states_tests.rs"]
mod command_states_tests;
/// What:
///     `mod extra_tests` declares the sidecar controls for the doctor,
///     offered-setup and firewall screens that no recording shows.
/// Why:
///     `#[cfg(test)]` compiles these controls only in a test run,
///     so the shipped library carries no test data.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // import './screen_extra_tests.ts';
/// ```
#[cfg(test)]
#[path = "screen_extra_tests.rs"]
mod extra_tests;
/// What:
///     `mod fixture_support` declares the sidecar test module in `screen_fixture_support_tests.rs`:
///     shared builders and the parsers for the two testdata fixture files.
/// Why:
///     Every screen control file uses these helpers,
///     and `#[cfg(test)]` keeps them out of the shipped library.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // import './screen_fixture_support_tests.ts';
/// ```
#[cfg(test)]
#[path = "screen_fixture_support_tests.rs"]
mod fixture_support;
/// Screen format and width controls,
/// compiled only for a test run.
#[cfg(test)]
#[path = "screen_format_tests.rs"]
mod format_tests;
/// Further accepted screen controls,
/// compiled only for a test run.
#[cfg(test)]
#[path = "screen_further_tests.rs"]
mod further_tests;
/// Left-alone screen controls,
/// compiled only for a test run.
#[cfg(test)]
#[path = "screen_left_alone_tests.rs"]
mod left_alone_tests;
/// Controls for quoting a program path as a typed command.
#[cfg(test)]
#[path = "screen/program_command_tests.rs"]
mod program_command_tests;
/// Screen question controls,
/// compiled only for a test run.
#[cfg(test)]
#[path = "screen_question_tests.rs"]
mod question_tests;
/// First row width controls,
/// compiled only for a test run.
#[cfg(test)]
#[path = "screen_row_width_tests.rs"]
mod row_width_tests;
/// Running the take-over progress and outcome screen controls,
/// compiled only for a test run.
#[cfg(test)]
#[path = "screen_takeover_run_tests.rs"]
mod takeover_run_tests;
/// Taking over an older wfwc screen controls,
/// compiled only for a test run.
#[cfg(test)]
#[path = "screen_takeover_tests.rs"]
mod takeover_tests;
/// Own-first rules list controls,
/// compiled only for a test run.
#[cfg(test)]
#[path = "screen_unanswered_tests.rs"]
mod unanswered_tests;
/// Undo confirmation wording controls,
/// compiled only for a test run.
#[cfg(test)]
#[path = "screen_undo_wording_tests.rs"]
mod undo_wording_tests;
/// What:
///     `mod uninstall_effects_tests` declares controls for the kind effects and the waiting copy.
/// Why:
///     Each true and absent effect of a removal screen is checked without the old generic warning.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // import './screen_uninstall_effects_tests.ts';
/// ```
#[cfg(test)]
#[path = "screen_uninstall_effects_tests.rs"]
mod uninstall_effects_tests;
/// Removal screen controls,
/// compiled only for a test run.
#[cfg(test)]
#[path = "screen_uninstall_tests.rs"]
mod uninstall_tests;
