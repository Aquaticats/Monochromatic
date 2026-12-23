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
///     `screen::outcomes` builds screens after an answer:
///     permission,
///     done and failure.
/// Why:
///     Outcome wording is part of the one screen place and not of the command loop.
mod outcomes;
/// What:
///     `screen::question` holds the question at the end of a screen and what each answer means.
/// Why:
///     The command loop reads meanings instead of spelling prompt words again.
mod question;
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
///     `screen::uninstall_screens` builds the screens for removing wfwc.
/// Why:
///     The one question about decisions and the done screen live beside every other screen.
mod uninstall_screens;
/// What:
///     `screen::values` holds the plain values every screen builder receives.
/// Why:
///     Values in and text out keeps screens free of printing,
///     files,
///     clocks and Windows.
mod values;

/// What:
///     The own-answer deletion screen builder re-exported here.
/// Why:
///     Callers import every screen builder from the one `screen` module.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export { deleteOwnAnswerConfirmationScreen } from './answer_deletion.ts';
/// ```
pub use answer_deletion::delete_own_answer_confirmation_screen;
/// What:
///     The change-confirmation and conflict screen builders re-exported here.
/// Why:
///     Allow,
///     block,
///     open,
///     undo and conflict wording all come from the one screen module.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export { alreadyHoldsScreen, blockConflictScreen, folderAllowConfirmationScreen,
///   folderBlockConfirmationScreen, openPortConfirmationScreen,
///   programChangeConfirmationScreen, undoConfirmationScreen } from './changes.ts';
/// ```
pub use changes::{
    already_holds_screen,
    block_conflict_screen,
    folder_allow_confirmation_screen,
    folder_block_confirmation_screen,
    open_port_confirmation_screen,
    program_change_confirmation_screen,
};
/// What:
///     The command-state screen builders re-exported here.
/// Why:
///     Callers import every screen builder from the one `screen` module.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export { allowedButRefusedScreen, emptyWordScreen, notAsSeenScreen, otherRulesEmptyScreen, serviceNotAnsweringScreen, stillSearchingScreen, yesRequiredScreen } from './command_states.ts';
/// ```
pub use command_states::{
    allowed_but_refused_screen,
    empty_word_screen,
    firewall_off_screen,
    firewall_policy_screen,
    no_setup_command_screen,
    not_as_seen_screen,
    open_port_blocked_program_screen,
    open_port_conflict_screen,
    other_rules_empty_screen,
    service_not_answering_screen,
    still_searching_found_screen,
    still_searching_screen,
    terminal_word_missing_screen,
    yes_required_screen,
};
/// What:
///     The command screen values re-exported here.
/// Why:
///     Setup and duration screens take these plain values.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export { OwnDurationChange, SetupHolds, SetupPlan, SetupStep } from './command_values.ts';
/// ```
pub use command_values::{
    Alert,
    DoctorCheck,
    DoctorReport,
    DoctorResult,
    OlderTakeover,
    OwnDurationChange,
    SetupHolds,
    SetupPlan,
    SetupStep,
};
/// What:
///     This item carries the names and behaviour this file uses.
/// Why:
///     This file keeps its documentation beside the code.
pub use doctor_screen::doctor_screen;
/// What:
///     The duration confirmation builder re-exported here.
/// Why:
///     Callers import every screen builder from the one `screen` module.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export { ownDurationConfirmationScreen } from './duration_confirmation.ts';
/// ```
pub use duration_confirmation::own_duration_confirmation_screen;
/// What:
///     The layout types re-exported for callers that build or inspect screens.
/// Why:
///     A caller passes render options and can read which emphasis a line carries.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export { Emphasis, Line, RenderOptions, Span, SpanKind } from './layout.ts';
/// ```
pub use layout::{
    Emphasis,
    Line,
    MAX_SCREEN_WIDTH,
    MIN_SCREEN_WIDTH,
    RenderOptions,
    Span,
    SpanKind,
};
/// What:
///     The left-alone summary,
///     folder builders and full-list builder re-exported here.
/// Why:
///     Callers import every left-alone screen and its shown positions from the one screen module.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export { leftAloneNoneScreen, leftAloneScreen, leftAloneShownIndices } from './left_alone.ts';
/// ```
pub use left_alone::{
    left_alone_none_screen,
    left_alone_screen,
    left_alone_shown_indices,
};
/// What:
///     The outcome screen builders re-exported here.
/// Why:
///     Permission,
///     done,
///     failure and nothing-to-undo wording is part of the one screen module.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export { changeFailedScreen, doneAfterFolderChangeScreen, doneAfterOpenPortScreen,
///   doneAfterProgramChangeScreen, doneAfterRuleDeleteScreen, doneAfterUndoScreen,
///   nothingChangedScreen, nothingToUndoScreen, permissionDeniedScreen, permissionWindowScreen,
///   undoTooLateScreen } from './outcomes.ts';
/// ```
pub use outcomes::{
    change_failed_screen,
    done_after_folder_change_screen,
    done_after_open_port_screen,
    done_after_program_change_screen,
    done_after_rule_delete_screen,
    done_after_undo_screen,
    nothing_changed_screen,
    nothing_to_undo_screen,
    permission_denied_screen,
    permission_window_screen,
    undo_too_late_screen,
};
/// What:
///     The question types re-exported for the command loop that reads answers.
/// Why:
///     The loop needs the meaning enum and the question value without reaching into a private module.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export { AnswerMeaning, AnswerOption, FreeAnswer, Question } from './question.ts';
/// ```
pub use question::{
    AnswerMeaning,
    AnswerOption,
    FreeAnswer,
    Question,
};
/// What:
///     The rule-confirmation and refusal screen builders re-exported here.
/// Why:
///     Callers import the confirmation and managed-rule refusal from the one `screen` module.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export { managedRuleScreen, ruleChangeConfirmationScreen } from './rule_change_confirmation.ts';
/// ```
pub use rule_change_confirmation::{
    managed_rule_screen,
    rule_change_confirmation_screen,
};
/// What:
///     The rule-change screen builders re-exported here.
/// Why:
///     Callers import every screen builder from the one `screen` module.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export { changeAudienceScreen, changeExpiryScreen, changePortScreen,
///   otherRuleChangeScreen, ownRuleChangeScreen } from './rule_changes.ts';
/// ```
pub use rule_changes::{
    change_audience_screen,
    change_expiry_screen,
    change_port_screen,
    other_rule_change_screen,
    own_rule_change_screen,
};
/// What:
///     `screen::rule_order` public helpers re-exported here.
/// Why:
///     The command app uses the same shown positions and cap as the screen builder.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export { MAX_UNANSWERED_SHOWN, hiddenUnansweredCount, shownRulePositions } from './rule_order.ts';
/// ```
pub use rule_order::{
    MAX_UNANSWERED_SHOWN,
    hidden_unanswered_count,
    shown_rule_positions,
};
/// What:
///     The rules-list,
///     rule-choice and rule-deletion screen builders re-exported here.
/// Why:
///     `wfwc rules` and its follow-up screens are part of the one screen module.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export { deleteRuleConfirmationScreen, ruleActionScreen, ruleChoicesScreen, rulesEmptyScreen,
///   rulesListScreen, rulesSearchHintScreen } from './rules.ts';
/// ```
pub use rules::{
    delete_rule_confirmation_screen,
    rule_action_screen,
    rule_choices_screen,
    rules_empty_screen,
    rules_list_screen,
    rules_search_hint_screen,
};
/// What:
///     The stopped-list and lookup-problem screen builders re-exported here.
/// Why:
///     Callers import every screen builder from the one `screen` module.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export { missingPathScreen, noMatchScreen, notProgramScreen,
///   notAPortScreen, noticesScreen, numberNotInListScreen, programChoicesScreen,
///   programSuggestionsScreen, refusalsNotRecordedScreen, serviceNotRunningScreen,
///   stoppedEmptyScreen, stoppedListScreen, unknownCommandScreen } from './stopped.ts';
/// ```
/// What:
///     The setup screen builders re-exported here.
/// Why:
///     Callers import every screen builder from the one `screen` module.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export { setupHoldsScreen, setupOlderVersionScreen, setupPlanScreen } from './setup_screens.ts';
/// ```
pub use setup_screens::{
    blank_line_screen,
    firewall_kept_off_screen,
    firewall_needs_a_terminal_screen,
    setup_declined_again_screen,
    setup_failed_screen,
    setup_holds_screen,
    setup_needs_administrator_screen,
    setup_nonterminal_screen,
    setup_offer_screen,
    setup_plan_screen,
    setup_step_label,
    switch_firewall_confirmation_screen,
};
/// What:
///     This item carries the names and behaviour this file uses.
/// Why:
///     This file keeps its documentation beside the code.
pub use stopped::{
    missing_path_screen,
    no_match_screen,
    not_a_port_screen,
    not_program_screen,
    notices_screen,
    number_not_in_list_screen,
    program_choices_screen,
    program_suggestions_screen,
    refusals_not_recorded_screen,
    service_not_running_screen,
    stopped_empty_screen,
    stopped_list_screen,
    unknown_command_screen,
};
/// What:
///     The older-version takeover screen builders re-exported here.
/// Why:
///     Callers import every screen builder from the one `screen` module.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export { takeoverOfferScreen, takeoverRefusalScreen, ... } from './takeover_offer.ts';
/// ```
pub use takeover_alerts::classify_takeover_alerts;
/// What:
///     The offer and duration builders re-exported from their sibling file.
/// Why:
///     Callers import the offer screen from the one screen module.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export { takeoverDurationPhrase, takeoverOfferScreen } from './takeover_offer.ts';
/// ```
pub use takeover_offer::{
    takeover_duration_phrase,
    takeover_offer_screen,
};
/// What:
///     The outcome and doctor-word builders re-exported from their sibling file.
/// Why:
///     Callers import every takeover outcome from the one screen module.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export { takeoverDeclinedScreen, takeoverNotBuiltScreen, ... } from './takeover_outcomes.ts';
/// ```
pub use takeover_outcomes::{
    takeover_declined_screen,
    takeover_doctor_unreadable_reason,
    takeover_failed_screen,
    takeover_half_done_doctor_detail,
    takeover_half_done_doctor_reason,
    takeover_no_older_screen,
    takeover_nonterminal_screen,
    takeover_not_built_message,
    takeover_not_built_screen,
};
/// What:
///     The refusal and unreadable builders re-exported from their sibling file.
/// Why:
///     Callers import refusal wording from the one screen module.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export { takeoverRefusalScreen, takeoverUnreadableScreen } from './takeover_refusals.ts';
/// ```
pub use takeover_refusals::{
    takeover_refusal_screen,
    takeover_unreadable_screen,
};
/// What:
///     The spoken-text helpers re-exported for tests and screens.
/// Why:
///     Singular,
///     plural,
///     time speech,
///     width and sanitizing are shared by every screen.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export { countWord, displayWidth, formatAgo, formatCount, formatPlural, formatRemaining,
///   parentText, sanitizeExternal } from './text.ts';
/// ```
pub use text::{
    count_word,
    display_width,
    format_ago,
    format_count,
    format_plural,
    format_remaining,
    parent_text,
    sanitize_external,
};
/// What:
///     The undo confirmation screen builder re-exported here.
/// Why:
///     Callers import every screen builder from the one `screen` module.
pub use undo_confirmation::undo_confirmation_screen;
/// What:
///     The removal screen values re-exported here.
/// Why:
///     The command and tests read the counts and the summary through the one screen module.
pub use uninstall_screens::{
    UninstallDecisions,
    UninstallSummary,
    uninstall_choice_confirmation_screen,
    uninstall_done_screen,
    uninstall_ending_only_question_screen,
    uninstall_failed_screen,
    uninstall_lines_only,
    uninstall_nonterminal_screen,
    uninstall_nothing_screen,
    uninstall_pending_screen,
    uninstall_question_screen,
    uninstall_zero_question_screen,
};
/// What:
///     The plain screen value types re-exported for callers and tests.
/// Why:
///     Every screen is called with one of these records or enums.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export { AnswerAlreadyHolds, AudienceChoice, BlockConflict, BlockedFolder, BlockingRule,
///   ExpiryChoice, FolderAllowRequest, FolderBlockRequest, FolderSummary, OpenPortRequest,
///   OtherRuleChange, OwnRuleChange, ProgramChange, RuleChangeConfirmation, RuleChoice,
///   RuleChoiceList, RuleDeletion, RuleEntry, RulesList, StatusNotices, StoppedEntry, StoppedList,
///   UndoConfirmation, UndoneChange, UpdateFollowed } from './values.ts';
/// ```
pub use values::{
    AnswerAlreadyHolds,
    AudienceChoice,
    BlockConflict,
    BlockedFolder,
    BlockingRule,
    ExpiryChoice,
    FolderAllowRequest,
    FolderBlockRequest,
    FolderSummary,
    LeftAloneFolder,
    LeftAloneList,
    LeftAloneRuleRow,
    OpenPortRequest,
    OtherRuleChange,
    OwnAnswerDeletion,
    OwnRuleChange,
    ProgramChange,
    RuleChangeConfirmation,
    RuleChoice,
    RuleChoiceList,
    RuleDeletion,
    RuleEntry,
    RulesList,
    StatusNotices,
    StoppedEntry,
    StoppedList,
    UndoConfirmation,
    UndoneChange,
    UpdateFollowed,
};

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

/// Building and rendering one screen.
impl Screen {
    /// What:
    ///     `Screen::new` wraps lines and an optional question into one screen.
    /// Why:
    ///     A screen always has the same shape:
    ///     lines plus,
    ///     where it asks,
    ///     the question at the end.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// static new(lines: Line[], question?: Question): Screen
    /// ```
    pub fn new(
        lines: Vec<Line>,
        question: Option<Question>,
    ) -> Self {
        return Self {
            lines,
            question,
        };
    }

    /// What:
    ///     `Screen::render` lays this screen out at the options' width and colour and returns its whole text.
    /// Why:
    ///     A test compares one rendered screen with the accepted text,
    ///     and the command loop prints the same text.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// render(options: RenderOptions): string { return renderScreen(this, options); }
    /// ```
    pub fn render(
        &self,
        options: RenderOptions,
    ) -> String {
        return render_screen(self, options);
    }
}

/// What:
///     `render_screen` wraps every line and the question prompt to the width,
///     colours emphasis runs only when colour is on,
///     and joins the lines with newlines and a final newline.
/// Why:
///     This is the very end where emphasis becomes weight and colour,
///     so the same screen comes out plain without colour.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function renderScreen(screen: Screen, options: RenderOptions): string {
///   const lines = [...screen.lines, ...(screen.question ? [screen.question.prompt] : [])];
///   return lines.flatMap((line) => renderLine(line, options)).join('\n') + '\n';
/// }
/// ```
pub fn render_screen(
    screen: &Screen,
    options: RenderOptions,
) -> String {
    let mut rendered_lines: Vec<String> = Vec::new();
    for line in &screen.lines {
        for wrapped in layout::render_line(line, options) {
            rendered_lines.push(wrapped);
        }
    }
    // `Option<Question>` is either the question at the end or nothing; `Some` borrows it read-only.
    let question: Option<&Question> = screen.question.as_ref();
    if let Some(ending) = question {
        for wrapped in layout::render_line(&ending.prompt, options) {
            rendered_lines.push(wrapped);
        }
    }
    if rendered_lines.is_empty() {
        return String::new();
    }
    let mut output: String = String::new();
    for (position, rendered_line) in rendered_lines.iter().enumerate() {
        if position > 0 {
            output.push('\n');
        }
        output.push_str(rendered_line);
    }
    output.push('\n');
    return output;
}

/// Added accepted screen controls,
/// compiled only for a test run.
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
/// Extra later screen controls.
#[cfg(test)]
#[path = "screen_extra_tests.rs"]
mod extra_tests;
/// Shared helpers for the screen test files,
/// compiled only for a test run.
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
/// Removal screen controls,
/// compiled only for a test run.
#[cfg(test)]
#[path = "screen_uninstall_tests.rs"]
mod uninstall_tests;
