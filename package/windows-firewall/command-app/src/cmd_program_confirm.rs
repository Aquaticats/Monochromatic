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
///     `crate::change_flow` supplies the names this file uses.
/// Why:
///     This file keeps its decisions in one place and imports what it needs.
use crate::change_flow::{
    ChangeKind,
    perform_confirmed_change,
};
/// What:
///     `crate::deletion_facts::programs_with_own_decision` counts folder programs with their own decision.
/// Why:
///     A folder confirmation says how many programs keep what the person decided about them.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { programsWithOwnDecision } from './deletion_facts.ts';
/// ```
use crate::deletion_facts::programs_with_own_decision;
/// What:
///     `crate::environment` supplies the names this file uses.
/// Why:
///     This file keeps its decisions in one place and imports what it needs.
use crate::environment::{
    ConfirmedChange,
    Environment,
    ReadAnswer,
};
/// What:
///     `crate::output` supplies the names this file uses.
/// Why:
///     This file keeps its decisions in one place and imports what it needs.
use crate::output::{
    confirm_screen,
    show_screen,
};
/// What:
///     `wfwc_rule_core::screen` supplies the names this file uses.
/// Why:
///     This file keeps its decisions in one place and imports what it needs.
use wfwc_rule_core::screen::{
    BlockedFolder,
    FolderAllowRequest,
    FolderBlockRequest,
    ProgramChange,
    Screen,
    already_holds_screen,
    change_failed_screen,
    folder_allow_confirmation_screen,
    folder_block_confirmation_screen,
    program_change_confirmation_screen,
    service_not_answering_screen,
};
/// What:
///     `wfwc_rule_core` supplies the names this file uses.
/// Why:
///     This file keeps its decisions in one place and imports what it needs.
use wfwc_rule_core::{
    Action,
    Expiry,
    ProgramMatch,
    Rule,
    Target,
    WindowsPath,
};
/// What:
///     `wfwc_service_messages` supplies the names this file uses.
/// Why:
///     This file keeps its decisions in one place and imports what it needs.
use wfwc_service_messages::{
    AnswerView,
    AnswersView,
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
    for view in answers {
        let rule: &Rule = &view.rule;
        if rule.action != action {
            continue;
        }
        // `match` compares only the same target kind.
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
            let count: u32 = view.folder_program_count.unwrap_or(0);
            best_count = usize::try_from(count).unwrap_or(0);
        }
    }
    let path: WindowsPath = best_path?;
    let other: usize = best_count.saturating_sub(1);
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
    if answer_already_holds(answers.answers.as_slice(), action, &target) {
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
    let change: ProgramChange = ProgramChange {
        action,
        program: program.clone(),
        blocked_folder,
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
    let confirmed: ConfirmedChange = ConfirmedChange::PutAnswer {
        seen,
        answer: rule.clone(),
    };
    let kind: ChangeKind = ChangeKind::Program {
        action,
        program,
    };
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
    let count_result: Result<usize, String> = env.folder_program_count(&path);
    let program_count: usize = match count_result {
        Ok(value) => value,
        Err(message) => {
            let screen: Screen = change_failed_screen(message.as_str());
            show_screen(env, &screen);
            return 1;
        }
    };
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
    let own: usize = programs_with_own_decision(answers.answers.as_slice(), &path);
    let screen: Screen = if action == Action::Allow {
        let request: FolderAllowRequest = FolderAllowRequest {
            path: path.clone(),
            program_count,
            programs_with_own_decision: own,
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
    if !confirm_screen(env, &screen, yes) {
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
