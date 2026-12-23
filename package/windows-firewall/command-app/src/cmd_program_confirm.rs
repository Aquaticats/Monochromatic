//! What:
//!     Confirming and applying allow or block for one program or folder.
//! Why:
//!     Both commands show the full path and send the confirmed answer as data.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! export function confirmProgramChange(...): number
//! export function confirmFolderChange(...): number
//! ```

/// What:
///     `crate::change_flow::{ ChangeKind, perform_confirmed_change }` run a confirmed change
///     through the raised part and tell the outcome screen which change finished.
/// Why:
///     After confirming,
///     both program and folder answers go through the shared permission-window and outcome path.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { ChangeKind, performConfirmedChange } from './change_flow.ts';
/// ```
use crate::change_flow::{
    ChangeKind,
    perform_confirmed_change,
};
/// What:
///     `crate::deletion_facts::{ programs_with_own_allow_decision, program_in_own_allow_decision,
///     programs_with_own_decision }` count folder programs with a closer decision of their own.
/// Why:
///     A folder confirmation says how many programs keep what the person decided about them,
///     and allowing one program in a blocked folder leaves closer allowed programs allowed.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { programsWithOwnAllowDecision, programInOwnAllowDecision, programsWithOwnDecision } from './deletion_facts.ts';
/// ```
use crate::deletion_facts::{
    program_in_own_allow_decision,
    programs_with_own_allow_decision,
    programs_with_own_decision,
};
/// What:
///     `crate::environment::{ ConfirmedChange, Environment, FolderProgram, ReadAnswer }` are the change request,
///     the machine boundary,
///     one program found in a folder and the service's three-way reply.
/// Why:
///     Both confirmations ask the service for stored answers and send one confirmed change as data.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { ConfirmedChange, Environment, ReadAnswer } from './environment.ts';
/// ```
use crate::environment::{
    ConfirmedChange,
    Environment,
    FolderProgram,
    ReadAnswer,
};
/// What:
///     `crate::other_rules::{ FolderBlockingSummary, folder_blocking_summary }`
///     find the rules that keep a folder's programs off the internet,
///     and `crate::whole_program_blocks::whole_program_blocks_for_allow` splits a program's blocking rules.
/// Why:
///     Allowing a program deletes whole-program block rules,
///     and allowing a folder counts programs such rules keep off the internet.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { FolderBlockingSummary, folderBlockingSummary } from './other_rules.ts';
/// import { wholeProgramBlocksForAllow } from './whole_program_blocks.ts';
/// ```
use crate::other_rules::{
    FolderBlockingSummary,
    folder_blocking_summary,
};
/// What:
///     `crate::output::{ confirm_screen, show_screen }` print a screen and ask its yes-or-leave question.
/// Why:
///     Both confirmations show their screen,
///     ask `y` with the one confirmation rule and print failure screens through the environment.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { confirmScreen, showScreen } from './output.ts';
/// ```
use crate::output::{
    confirm_screen,
    show_screen,
};
/// What:
///     `crate::rule_shapes::is_windows_builtin_other` says whether Windows shipped a rule.
/// Why:
///     The allow question says an update of Windows may bring that rule back.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { isWindowsBuiltinOther } from './rule_shapes.ts';
/// ```
use crate::rule_shapes::is_windows_builtin_other;
/// What:
///     `crate::whole_program_blocks::whole_program_blocks_for_allow` splits an allow's blocking rules.
/// Why:
///     Policy rules refuse the change and other rules are deleted with the allow.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { wholeProgramBlocksForAllow } from './whole_program_blocks.ts';
/// ```
use crate::whole_program_blocks::whole_program_blocks_for_allow;
/// What:
///     `wfwc_rule_core::screen::{ BlockedFolder, FolderAllowRequest, FolderBlockRequest, ProgramChange,
///     Screen, already_holds_screen, change_failed_screen, folder_allow_confirmation_screen,
///     folder_block_confirmation_screen, program_change_confirmation_screen, service_not_answering_screen,
///     with_what_the_folder_is }`
///     are the confirmation data and every screen these changes can print.
/// Why:
///     The confirmation wording and the blocked-folder note come from the shared screen module,
///     so this file only fills the request values and prints the screen.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { BlockedFolder, FolderAllowRequest, FolderBlockRequest, ProgramChange, Screen, alreadyHoldsScreen, changeFailedScreen, folderAllowConfirmationScreen, folderBlockConfirmationScreen, programChangeConfirmationScreen, serviceNotAnsweringScreen, withWhatTheFolderIs } from 'wfwc_rule_core';
/// ```
use wfwc_rule_core::screen::{
    BlockedFolder,
    BlockingRule,
    FolderAllowRequest,
    FolderBlockRequest,
    ProgramChange,
    Screen,
    WhatAFolderIs,
    already_holds_screen,
    change_failed_screen,
    folder_allow_confirmation_screen,
    folder_block_confirmation_screen,
    program_blocked_by_policy_screen,
    program_change_confirmation_screen,
    service_not_answering_screen,
    with_what_the_folder_is,
};
/// What:
///     `wfwc_rule_core::{ Action, Expiry, ProgramMatch, Rule, Target, WindowsPath }` are the allow or block
///     action,
///     how long an answer lasts,
///     the matched program,
///     one stored rule,
///     what it targets and the path text.
/// Why:
///     The confirmations build one `Rule` with a forever expiry and compare its target with saved answers.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Action, Expiry, ProgramMatch, Rule, Target, WindowsPath } from 'wfwc_rule_core';
/// ```
use wfwc_rule_core::{
    Action,
    Expiry,
    ProgramMatch,
    Rule,
    Target,
    WindowsPath,
};
/// What:
///     `wfwc_service_messages::{ AnswerView, AnswersView, SeenTarget }` are one stored answer,
///     the whole list of answers and the program or folder a change was shown as.
/// Why:
///     Both confirmations read the current answers and send the seen target in the confirmed change.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { AnswerView, AnswersView, SeenTarget } from 'wfwc_service_messages';
/// ```
use wfwc_service_messages::{
    AnswerView,
    AnswersView,
    OtherRule,
    SeenTarget,
};

/// What:
///     `answer_for_target` checks whether the stored answers already hold the asked action for a path.
/// Why:
///     Repeating an answer that already holds changes nothing and says who set it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function answerAlreadyHolds(answers: AnswerView[], action: Action, target: Target): boolean
/// ```
fn answer_already_holds(
    answers: &[AnswerView],
    action: Action,
    target: &Target,
) -> bool {
    // What:     `answers` is a borrowed slice;
    //           `&view.rule` lends the rule stored inside the answer instead of copying it.
    //           `let rule: &Rule` names that borrowed rule.
    // Why:      The check only reads the action and target,
    //           so it never clones a whole stored answer.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // for (const view of answers) { const rule: Rule = view.rule; if (rule.action !== action) continue; ... }
    // ```
    for view in answers {
        let rule: &Rule = &view.rule;
        if rule.action != action {
            continue;
        }
        // What:     `match` compares a pair of targets; the `if left == right` after each arm
        //           is a match guard and `..` ignores the remaining fields.
        // Why:      A stored program answer with no time limit or folder answer on the same
        //           path means the asked action already holds.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (rule.target.kind === 'program' && rule.target.limit === undefined && target.kind === 'program' && rule.target.path === target.path) return true;
        // ```
        match (&rule.target, target) {
            (
                Target::Program {
                    path: left,
                    limit: None,
                    ..
                },
                Target::Program {
                    path: right,
                    ..
                },
            ) if left == right => return true,
            (
                Target::Folder {
                    path: left,
                },
                Target::Folder {
                    path: right,
                },
            ) if left == right => return true,
            _ => {}
        }
    }
    return false;
}

/// What:
///     `blocked_folder_for` finds the deepest stored folder block around one program.
/// Why:
///     Allowing a program inside a blocked folder says which folder it sits in and how many stay blocked.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function blockedFolderFor(answers: AnswerView[], program: ProgramMatch): BlockedFolder | undefined
/// ```
fn blocked_folder_for(
    answers: &[AnswerView],
    program: &ProgramMatch,
) -> Option<BlockedFolder> {
    let mut best_path: Option<WindowsPath> = None;
    let mut best_count: usize = 0;
    for view in answers {
        if view.rule.action != Action::Block {
            continue;
        }
        let folder_path: &WindowsPath = match &view.rule.target {
            Target::Folder {
                path,
            } => path,
            _ => continue,
        };
        if !program.path.is_in_folder(folder_path) {
            continue;
        }
        let longer: bool = match &best_path {
            Some(current) => folder_path.as_str().len() > current.as_str().len(),
            None => true,
        };
        if longer {
            best_path = Some(folder_path.clone());
            // `unwrap_or(0)` takes the optional count or falls back to zero.
            let count: u32 = view.folder_program_count.unwrap_or(0);
            // `usize::try_from(count)` converts `u32` to `usize` and returns a `Result`
            // that fails only when the number does not fit; `unwrap_or(0)` turns that
            // impossible case into zero.
            best_count = usize::try_from(count).unwrap_or(0);
        }
    }
    // What:     The `?` after `best_path` returns `None` from this function early when no folder
    //           matched, and otherwise unwraps the winning owned path.
    // Why:      A program with no blocking folder above it needs no note.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const path: WindowsPath = bestPath!; // after checking bestPath !== undefined
    // ```
    let path: WindowsPath = best_path?;
    // Programs under a closer allow decision do not stay blocked,
    // and closer block decisions still do.
    let allowed: usize = programs_with_own_allow_decision(answers, &path);
    // `program_in_own_allow_decision` says whether the allowed program was already out of the blocked count.
    let already_allowed: bool = program_in_own_allow_decision(answers, &path, &program.path);
    // `.saturating_sub` subtracts without going below zero, so the count
    // of other blocked programs never wraps around.
    let mut other: usize = best_count.saturating_sub(allowed);
    if !already_allowed {
        other = other.saturating_sub(1);
    }
    // `Some(...)` wraps the blocked folder note before the confirmation screen.
    return Some(wfwc_rule_core::screen::BlockedFolder {
        path,
        other_programs_blocked: other,
    });
}

/// What:
///     `confirm_program_change` shows the program with its full path and applies the confirmed answer.
/// Why:
///     Every program change shows the full path before asking `y` and sends the seen fact as data.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function confirmProgramChange(env: Environment, action: Action, program: ProgramMatch, yes: boolean): number
/// ```
pub(crate) fn confirm_program_change(
    env: &mut dyn Environment,
    action: Action,
    program: ProgramMatch,
    yes: bool,
) -> i32 {
    let target: Target = Target::Program {
        path: program.path.clone(),
        signer: program.signer.clone(),
        limit: None,
    };
    let answers_answer: ReadAnswer<AnswersView> = env.service_answers();
    // The service reply is matched: a value goes on, a refusal names its reason on a failure screen,
    // and silence gets the not-answering screen; both failures end the command with code 1.
    let answers: AnswersView = match answers_answer {
        ReadAnswer::Value(value) => value,
        ReadAnswer::Refused(reason) => {
            let screen: Screen = change_failed_screen(reason.as_str());
            show_screen(env, &screen);
            return 1;
        }
        ReadAnswer::NoAnswer => {
            let screen: Screen = service_not_answering_screen();
            show_screen(env, &screen);
            return 1;
        }
    };
    let (managed_names, removable): (Vec<String>, Vec<OtherRule>) =
        whole_program_blocks_for_allow(env, action, &program);
    if !managed_names.is_empty() {
        let screen: Screen = program_blocked_by_policy_screen(&program, managed_names.as_slice());
        show_screen(env, &screen);
        return 1;
    }
    // `.as_slice()` borrows the list of answers without copying it.
    if removable.is_empty() && answer_already_holds(answers.answers.as_slice(), action, &target) {
        let value: wfwc_rule_core::screen::AnswerAlreadyHolds =
            wfwc_rule_core::screen::AnswerAlreadyHolds {
                action,
                program: program.clone(),
            };
        let screen: Screen = already_holds_screen(&value);
        show_screen(env, &screen);
        return 0;
    }
    let blocked_folder: Option<BlockedFolder> = if action == Action::Allow {
        blocked_folder_for(answers.answers.as_slice(), &program)
    } else {
        None
    };
    // `Vec::new()` starts the owned screen list of blocking rules to delete.
    let mut blocking_rules: Vec<BlockingRule> = Vec::new();
    for rule in &removable {
        blocking_rules.push(BlockingRule {
            name: rule.name.clone(),
            came_with_windows: is_windows_builtin_other(rule),
        });
    }
    let change: ProgramChange = ProgramChange {
        action,
        program: program.clone(),
        blocked_folder,
        blocking_rules,
    };
    let screen: Screen = program_change_confirmation_screen(&change);
    if !confirm_screen(env, &screen, yes) {
        return 1;
    }
    let id: String = env.new_rule_id();
    let rule: Rule = Rule::new(id.as_str(), action, target, Expiry::Forever);
    let seen: SeenTarget = SeenTarget::Program {
        path: program.path.clone(),
        signer: program.signer.clone(),
    };
    // What: `confirmed` sends the allow answer alone,
    // or together with every blocking rule it deletes when there are such rules.
    // Why: One yes must store the answer and remove every named rule as one change.
    let confirmed: ConfirmedChange = if removable.is_empty() {
        ConfirmedChange::PutAnswer {
            seen,
            // `.clone()` duplicates the rule so the change owns one copy while `rule` stays here
            // for the optional undo record passed below.
            answer: rule.clone(),
        }
    } else {
        ConfirmedChange::PutAnswerOverRules {
            seen,
            answer: rule.clone(),
            blocking_rules: removable,
        }
    };
    let kind: ChangeKind = ChangeKind::Program {
        action,
        program,
    };
    // `Some(&rule)` passes the optional borrowed undo rule; `&confirmed` lends the request.
    return perform_confirmed_change(env, &confirmed, kind, Some(&rule));
}

/// What:
///     `confirm_folder_change` counts the folder's programs,
///     shows the full folder path and applies the confirmed folder answer.
/// Why:
///     A folder change shows how many programs it covers and covers later ones by themselves.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function confirmFolderChange(env: Environment, action: Action, path: WindowsPath, yes: boolean): number
/// ```
pub(crate) fn confirm_folder_change(
    env: &mut dyn Environment,
    action: Action,
    path: WindowsPath,
    yes: bool,
) -> i32 {
    let programs_result: Result<Vec<FolderProgram>, String> = env.folder_programs(&path);
    // What:     `Result<Vec<FolderProgram>, String>` is either `Ok(programs)` or `Err(message)`;
    //           this `match` reads the programs or prints why the folder could not be listed.
    // Why:      A folder that cannot be listed must not be confirmed as if it held no programs,
    //           and the allow question needs the programs that are there now.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // let programs: FolderProgram[];
    // try { programs = env.folderPrograms(path); } catch (message) { showScreen(env, changeFailedScreen(message)); return 1; }
    // ```
    let programs: Vec<FolderProgram> = match programs_result {
        Ok(value) => value,
        Err(message) => {
            let screen: Screen = change_failed_screen(message.as_str());
            show_screen(env, &screen);
            return 1;
        }
    };
    let program_count: usize = programs.len();
    let answers_answer: ReadAnswer<AnswersView> = env.service_answers();
    let answers: AnswersView = match answers_answer {
        ReadAnswer::Value(value) => value,
        ReadAnswer::Refused(reason) => {
            let screen: Screen = change_failed_screen(reason.as_str());
            show_screen(env, &screen);
            return 1;
        }
        ReadAnswer::NoAnswer => {
            let screen: Screen = service_not_answering_screen();
            show_screen(env, &screen);
            return 1;
        }
    };
    let folder: WhatAFolderIs = env.what_a_folder_is(&path);
    // Windows names programs by their real path,
    // so a decision about one behind a link lies in the folder the link leads to.
    let mut own: usize = programs_with_own_decision(answers.answers.as_slice(), &path);
    if let Some(real_folder) = &folder.leads_to {
        own = own.saturating_add(programs_with_own_decision(
            answers.answers.as_slice(),
            real_folder,
        ));
    }
    // The allow and block confirmations take different request shapes,
    // so the screen is built in the branch matching the action.
    let screen: Screen = if action == Action::Allow {
        // What: `summary` counts programs in the folder that whole-program rules keep off
        // and collects up to three rules with their Windows origin and one example program path.
        // Why: Allowing the folder deletes none of those rules,
        // so the question says how many stay blocked and how to go on for one.
        let summary: FolderBlockingSummary = match env.all_other_rules() {
            Ok(rules) => folder_blocking_summary(rules.as_slice(), programs.as_slice()),
            Err(_) => FolderBlockingSummary::default(),
        };
        let request: FolderAllowRequest = FolderAllowRequest {
            path: path.clone(),
            program_count,
            programs_with_own_decision: own,
            programs_blocked_by_other_rules: summary.programs,
            blocking_rules: summary.rules,
            more_blocking_rules: summary.more_rules,
            all_blocking_rules_came_with_windows: summary.all_came_with_windows,
            blocked_program_path: summary.example_program,
        };
        folder_allow_confirmation_screen(&request)
    } else {
        let request: FolderBlockRequest = FolderBlockRequest {
            path: path.clone(),
            program_count,
            programs_with_own_decision: own,
        };
        folder_block_confirmation_screen(&request)
    };
    let question: Screen = with_what_the_folder_is(screen, action, &folder);
    if !confirm_screen(env, &question, yes) {
        return 1;
    }
    let id: String = env.new_rule_id();
    let target: Target = Target::Folder {
        path: path.clone(),
    };
    let rule: Rule = Rule::new(id.as_str(), action, target, Expiry::Forever);
    let seen: SeenTarget = SeenTarget::Folder {
        path,
    };
    let confirmed: ConfirmedChange = ConfirmedChange::PutAnswer {
        seen,
        answer: rule.clone(),
    };
    return perform_confirmed_change(env, &confirmed, ChangeKind::Folder, Some(&rule));
}
