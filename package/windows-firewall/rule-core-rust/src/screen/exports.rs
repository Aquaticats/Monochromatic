//! What:
//!     The screen builders and public layout values re-exported by the screen module.
//! Why:
//!     Keeping these re-exports in a sibling file leaves screen.rs under the line limit.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! export * from './changes.ts';
//! ```

/// What:
///     `super::allow_over_rules_lines` with the note about a rule that still blocks some connections.
/// Why:
///     The command adds it to "Done."
///     after an allow.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export { withARuleThatBlocksSome } from './allow_over_rules_lines.ts';
/// ```
pub use super::allow_over_rules_lines::with_a_rule_that_blocks_some;
/// What:
///     `super::answer_deletion::delete_own_answer_confirmation_screen` builds the screen
///     before forgetting one of the person's own program,
///     folder or port answers.
/// Why:
///     The command that forgets an own answer renders its confirmation through the `screen` module,
///     so every command shares one set of words.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export { deleteOwnAnswerConfirmationScreen } from './answer_deletion.ts';
/// ```
pub use super::answer_deletion::delete_own_answer_confirmation_screen;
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
///   folderBlockConfirmationScreen, programChangeConfirmationScreen } from './changes.ts';
/// ```
pub use super::changes::{
    already_holds_screen,
    block_conflict_screen,
    folder_allow_confirmation_screen,
    folder_block_confirmation_screen,
    program_change_confirmation_screen,
};
/// What:
///     `super::command_states` builders for a long search,
///     a changed fact and an unanswered service re-exported here.
/// Why:
///     The commands report these states through the `screen` module,
///     so the command code never writes a sentence itself.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export { allowedButRefusedScreen, changeOutcomeUnknownScreen, changeStillWorkingScreen,
///   emptyWordScreen, firewallOffScreen, firewallPolicyScreen, noSetupCommandScreen,
///   notAsSeenScreen, openPortBlockedProgramScreen, openPortConflictScreen, otherRulesEmptyScreen,
///   serviceNotAnsweringScreen, serviceStillWorkingScreen, stillSearchingFoundScreen,
///   stillSearchingScreen, terminalWordMissingScreen, yesRequiredScreen } from './command_states.ts';
/// ```
pub use super::command_states::{
    allowed_but_refused_screen,
    change_outcome_unknown_screen,
    change_still_working_screen,
    empty_word_screen,
    firewall_off_screen,
    firewall_policy_screen,
    no_setup_command_screen,
    not_as_seen_screen,
    open_port_blocked_program_screen,
    open_port_conflict_screen,
    other_rules_empty_screen,
    service_not_answering_screen,
    service_still_working_screen,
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
pub use super::command_values::{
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
///     `super::doctor_screen::doctor_screen` renders every doctor check
///     in one column with its result word and mend command.
/// Why:
///     `wfwc doctor` reaches the doctor screen through the `screen` module
///     and never builds its own lines.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export { doctorScreen } from './doctor_screen.ts';
/// ```
pub use super::doctor_screen::doctor_screen;
/// What:
///     `super::duration_confirmation::own_duration_confirmation_screen` asks before changing
///     how long one of the person's own answers lasts.
/// Why:
///     The duration-change command confirms through the `screen` module
///     so the rule name and both durations use the shared wording.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export { ownDurationConfirmationScreen } from './duration_confirmation.ts';
/// ```
pub use super::duration_confirmation::own_duration_confirmation_screen;
/// What:
///     The layout types re-exported for callers that build or inspect screens.
/// Why:
///     A caller passes render options and can read which emphasis a line carries.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export { Emphasis, Line, RenderOptions, Span, SpanKind } from './layout.ts';
/// ```
pub use super::layout::{
    Emphasis,
    Line,
    MAX_SCREEN_WIDTH,
    MIN_SCREEN_WIDTH,
    RenderOptions,
    Span,
    SpanKind,
};
/// What:
///     `super::left_alone` builders for the rules and folders left untouched after take-over re-exported here.
/// Why:
///     The rules list and `wfwc rules` show the left-alone group and its hidden count through the `screen` module.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export { leftAloneNoneScreen, leftAloneScreen, leftAloneShownIndices } from './left_alone.ts';
/// ```
pub use super::left_alone::{
    left_alone_none_screen,
    left_alone_screen,
    left_alone_shown_indices,
};
/// What:
///     `super::open_port_confirmation` with the question before a port is opened.
/// Why:
///     `wfwc open` asks it like the other commands ask theirs,
///     through the `screen` module.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export { openPortConfirmationScreen } from './open_port_confirmation.ts';
/// ```
pub use super::open_port_confirmation::open_port_confirmation_screen;
/// What:
///     `super::outcomes` builders for permission,
///     done,
///     failure and nothing-to-undo screens re-exported here.
/// Why:
///     The commands that change or undo rules finish their work through these screens
///     reached from the `screen` module.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export { changeFailedScreen, doneAfterFolderChangeScreen, doneAfterOpenPortScreen,
///   doneAfterProgramChangeScreen, doneAfterRuleDeleteScreen, doneAfterUndoScreen,
///   nothingChangedScreen, nothingToUndoScreen, permissionDeniedScreen, permissionWindowScreen,
///   undoTooLateScreen } from './outcomes.ts';
/// ```
pub use super::outcomes::{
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
///     `super::own_block_wins` with what is said when an earlier block still holds after an allow.
/// Why:
///     The command shows it in place of "Done."
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export { ownBlockWinsScreen } from './own_block_wins.ts';
/// ```
pub use super::own_block_wins::own_block_wins_screen;
/// What:
///     `super::takeover_run_screens` builders for progress lines,
///     the start and end screens and failure phrases re-exported here.
/// Why:
///     The raised part that runs a take-over reports every phase
///     through the `screen` module and never composes its own lines.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export { setupStepProgressScreen, takeoverDoneScreen, takeoverFailurePhrase,
///   takeoverInterruptedScreen, takeoverPlanChangedScreen, takeoverProgressScreen,
///   takeoverReadingPlanPhrase, takeoverReadingServiceProgramPhrase, takeoverRolledBackDetail,
///   takeoverRunFailedScreen, takeoverSafelyPhrase, takeoverServiceChangedScreen,
///   takeoverStartingScreen, takeoverStillWorkingScreen, takeoverUnfinishedPhrase,
///   takeoverUnknownEndingScreen } from './takeover_run_screens.ts';
/// ```
pub use super::program_command::program_invocation;
/// What:
///     `super::program_policy_refusal::program_blocked_by_policy_screen` names the policy rule
///     that keeps a program off the internet and says allowing changes nothing.
/// Why:
///     `wfwc allow` shows this refusal through the one `screen` module.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export { programBlockedByPolicyScreen } from './program_policy_refusal.ts';
/// ```
pub use super::program_policy_refusal::program_blocked_by_policy_screen;
/// What:
///     The question types re-exported for the command loop that reads answers.
/// Why:
///     The loop needs the meaning enum and the question value without reaching into a private module.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export { AnswerMeaning, AnswerOption, FreeAnswer, Question } from './question.ts';
/// ```
pub use super::question::{
    AnswerMeaning,
    AnswerOption,
    FreeAnswer,
    Question,
};
/// What:
///     The screen renderer re-exported here.
/// Why:
///     Callers render a screen through the one screen module path.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export { renderScreen } from './render.ts';
/// ```
pub use super::render::render_screen;
/// What:
///     `unnamed_waiting_program_text` and `waiting_program_display_name` write the name
///     a screen shows for a program waiting for visitors.
/// Why:
///     The rules list and the open-port screen reach both helpers through the `screen` module,
///     so a waiting program has one name in every list.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export { unnamedWaitingProgramText, waitingProgramDisplayName } from './rows.ts';
/// ```
pub use super::rows::{
    unnamed_waiting_program_text,
    waiting_program_display_name,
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
pub use super::rule_change_confirmation::{
    managed_rule_screen,
    rule_change_confirmation_screen,
};
/// What:
///     `super::rule_changes` builders for the change-port,
///     expiry and audience questions re-exported here.
/// Why:
///     The rules command offers these changes through the `screen` module
///     so each question reads like the rest of the rules list.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export { changeAudienceScreen, changeExpiryScreen, changePortScreen,
///   otherRuleChangeScreen, ownRuleChangeScreen } from './rule_changes.ts';
/// ```
pub use super::rule_changes::{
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
pub use super::rule_order::{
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
///   rulesListScreen, rulesListScreenWithLeftAlone, rulesSearchHintScreen } from './rules.ts';
/// ```
pub use super::rules::{
    delete_rule_confirmation_screen,
    rule_action_screen,
    rule_choices_screen,
    rules_empty_screen,
    rules_list_screen,
    rules_list_screen_with_left_alone,
    rules_search_hint_screen,
};
/// What:
///     `super::run_values` values for an older version's state,
///     a take-over failure and a take-over result re-exported here.
/// Why:
///     The take-over command reads these plain outcomes through the `screen` module
///     before it picks the screen that reports them.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export { OlderVersionState, TakeoverFailureReport, TakeoverResult } from './run_values.ts';
/// ```
pub use super::run_values::{
    OlderVersionState,
    TakeoverFailureReport,
    TakeoverResult,
};
/// What:
///     `super::setup_mend_screens::setup_mend_screen` reports only what a repair after setup did.
/// Why:
///     The setup command shows the short repair end through the `screen` module.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export { setupMendScreen } from './setup_mend_screens.ts';
/// ```
pub use super::setup_mend_screens::setup_mend_screen;
/// What:
///     `super::setup_screens` builders for the setup plan,
///     its one question and what holds at the end re-exported here.
/// Why:
///     The setup command renders every setup screen through the `screen` module,
///     and `screen::blank_line_screen` is its empty separator.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export { blankLineScreen, firewallKeptOffScreen, firewallNeedsATerminalScreen,
///   setupDeclinedAgainScreen, setupFailedScreen, setupHoldsScreen, setupMendScreen,
///   setupNeedsAdministratorScreen, setupNonterminalScreen, setupOfferScreen,
///   setupPlanScreen, setupStepLabel, switchFirewallConfirmationScreen } from './setup_screens.ts';
/// ```
pub use super::setup_screens::{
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
    switch_firewall_confirmation_screen_for,
};
/// What:
///     `super::stopped` builders for stopped programs,
///     lookup problems and the number the person typed re-exported here.
/// Why:
///     The stopped list and every lookup refusal reach the `screen` module instead of naming files that hold lines.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export { missingPathScreen, noMatchScreen, notAPortScreen, notProgramScreen,
///   noticesScreen, numberNotInListScreen, programChoicesScreen, programSuggestionsScreen,
///   refusalsNotRecordedScreen, serviceNotRunningScreen, stoppedEmptyScreen,
///   stoppedListScreen, unknownCommandScreen } from './stopped.ts';
/// ```
pub use super::stopped::{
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
///     `super::takeover_alerts::classify_takeover_alerts` groups raw planner messages
///     into the plain problem kinds a take-over screen shows.
/// Why:
///     The take-over command classifies its problems through the `screen` module
///     so no raw planner word reaches the person.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export { classifyTakeoverAlerts } from './takeover_alerts.ts';
/// ```
pub use super::takeover_alerts::classify_takeover_alerts;
/// What:
///     `super::takeover_ending_screens` builds the failure,
///     put-back and interrupted screens.
/// Why:
///     Their full-path retry lines and reasons stay in one screen module.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export { takeoverInterruptedScreen, takeoverPlanChangedScreen, takeoverPutBackDoneScreen,
///   takeoverPutBackFailedScreen, takeoverRunFailedScreen, takeoverServiceChangedScreen,
///   takeoverUnknownEndingScreen } from './takeover_ending_screens.ts';
/// ```
pub use super::takeover_ending_screens::{
    takeover_interrupted_screen,
    takeover_plan_changed_screen,
    takeover_put_back_done_screen,
    takeover_put_back_failed_screen,
    takeover_run_failed_screen,
    takeover_service_changed_screen,
    takeover_unknown_ending_screen,
};
/// What:
///     `super::takeover_failure_phrase::takeover_failure_phrase` names the step word from one progress line.
/// Why:
///     Failure screens and tests share the same words for a failed forward step.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export { takeoverFailurePhrase } from './takeover_failure_phrase.ts';
/// ```
pub use super::takeover_failure_phrase::{
    takeover_failure_phrase,
    takeover_failure_phrase_with_direction,
    takeover_other_build_phrase,
};
/// What:
///     `super::takeover_offer::takeover_duration_phrase` and `takeover_offer_screen`
///     say how long a take-over takes and ask the one offer question.
/// Why:
///     Setup shows the take-over offer and its duration through the `screen` module
///     as part of the plan screen.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export { takeoverDurationPhrase, takeoverOfferScreen } from './takeover_offer.ts';
/// ```
pub use super::takeover_offer::{
    takeover_duration_phrase,
    takeover_offer_screen,
};
/// What:
///     `super::takeover_outcomes` builders for a declined,
///     unfinished or not-built take-over and its doctor words re-exported here.
/// Why:
///     The take-over command says why it stopped through the `screen` module
///     and passes the same reasons to `wfwc doctor`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export { takeoverDeclinedScreen, takeoverDoctorUnreadableReason, takeoverFailedScreen,
///   takeoverHalfDoneDoctorDetail, takeoverHalfDoneDoctorReason, takeoverNoOlderScreen,
///   takeoverNonterminalScreen } from './takeover_outcomes.ts';
/// ```
pub use super::takeover_outcomes::{
    setup_still_working_screen,
    takeover_declined_screen,
    takeover_doctor_unreadable_reason,
    takeover_failed_screen,
    takeover_half_done_doctor_detail,
    takeover_half_done_doctor_reason,
    takeover_no_older_screen,
    takeover_nonterminal_screen,
    takeover_put_back_declined_screen,
    takeover_put_back_doctor_detail,
    takeover_put_back_doctor_reason,
    takeover_put_back_nonterminal_screen,
    takeover_put_back_screen,
    takeover_untouched_doctor_detail,
    takeover_untouched_doctor_reason,
    takeover_waiting_doctor_reason,
};
/// What:
///     `super::takeover_refusals::takeover_refusal_screen` and `takeover_unreadable_screen`
///     explain refused plans and unreadable parts in plain words.
/// Why:
///     The take-over command rejects a bad plan through the `screen` module
///     so each refusal says what to do next.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export { takeoverRefusalScreen, takeoverUnreadableScreen } from './takeover_refusals.ts';
/// ```
pub use super::takeover_refusals::{
    takeover_refusal_screen,
    takeover_unreadable_screen,
};
/// What:
///     `super::takeover_run_screens` builds the progress and done screens.
/// Why:
///     Running the take-over needs its one place for progress words.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export { setupStepProgressScreen, takeoverDoneScreen, takeoverProgressScreen,
///   takeoverPutBackStartingScreen, takeoverReadingPlanPhrase,
///   takeoverReadingServiceProgramPhrase, takeoverRolledBackDetail, takeoverSafelyPhrase,
///   takeoverStartingScreen, takeoverStillWorkingScreen, takeoverUnfinishedPhrase } from './takeover_run_screens.ts';
/// ```
pub use super::takeover_run_screens::{
    setup_step_progress_screen,
    takeover_done_screen,
    takeover_progress_screen,
    takeover_put_back_starting_screen,
    takeover_reading_plan_phrase,
    takeover_reading_service_program_phrase,
    takeover_rolled_back_detail,
    takeover_safely_phrase,
    takeover_starting_screen,
    takeover_still_working_screen,
    takeover_unfinished_phrase,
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
pub use super::text::{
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
///     `super::undo_confirmation::undo_confirmation_screen` says how long ago the last change
///     happened and what undo takes back.
/// Why:
///     `wfwc undo` confirms through the `screen` module so the sentence names the rule
///     and the change in the one accepted wording.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export { undoConfirmationScreen } from './undo_confirmation.ts';
/// ```
pub use super::undo_confirmation::undo_confirmation_screen;
/// What:
///     `super::uninstall_effects::DecisionKinds` counts the decisions of each kind that removing wfwc meets.
/// Why:
///     Removing names only the kinds that are there,
///     and the command counts them before it asks.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export { DecisionKinds } from './uninstall_effects.ts';
/// ```
pub use super::uninstall_effects::DecisionKinds;
/// What:
///     `super::uninstall_screens` removal screen builders and their count values re-exported here.
/// Why:
///     The uninstall command reads the counts and the screen builders through the `screen` module.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export { UninstallDecisions, UninstallSummary, uninstallChoiceConfirmationScreen,
///   uninstallDoneScreen, uninstallEndingOnlyQuestionScreen, uninstallFailedScreen,
///   uninstallLinesOnly, uninstallNonterminalScreen, uninstallNothingScreen,
///   uninstallPendingScreen, uninstallQuestionScreen, uninstallZeroQuestionScreen } from './uninstall_screens.ts';
/// ```
pub use super::uninstall_screens::{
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
///     `super::values` plain screen input and undo records re-exported here,
///     from `StatusNotices` and a stopped list to `UndoConfirmation` and `OwnAnswerDeletion`.
/// Why:
///     Every screen builder is called with one of these values,
///     and callers and tests reach them through the `screen` module.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export { AnswerAlreadyHolds, AudienceChoice, BlockConflict, BlockedFolder, BlockingRule,
///   ExpiryChoice, FolderAllowRequest, FolderBlockRequest, FolderSummary, LeftAloneFolder,
///   LeftAloneList, LeftAloneRuleRow, OpenPortRequest, OtherRuleChange, OtherRuleDecision,
///   OtherRuleProgramDecision, OwnAnswerDeletion,
///   OwnRuleChange, ProgramChange, RuleChangeConfirmation, RuleChoice, RuleChoiceList,
///   RuleDeletion, RuleEntry, RulesList, StatusNotices, StoppedEntry, StoppedList, UndoAfter,
///   UndoConfirmation, UndoneChange, UpdateFollowed, WaitingProgram } from './values.ts';
/// ```
pub use super::values::{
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
    OtherRuleDecision,
    OtherRuleProgramDecision,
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
    ThisNetwork,
    UndoAfter,
    UndoConfirmation,
    UndoneChange,
    UpdateFollowed,
    WaitingProgram,
};
/// What:
///     `super::what_a_folder_is` with the two facts about a folder and how they are added to a question.
/// Why:
///     `wfwc allow` and `wfwc block` add them to the question about a folder,
///     through the `screen` module.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export { WhatAFolderIs, whatAFolderIs, withWhatTheFolderIs } from './what_a_folder_is.ts';
/// ```
pub use super::what_a_folder_is::{
    WhatAFolderIs,
    what_a_folder_is,
    with_what_the_folder_is,
};
