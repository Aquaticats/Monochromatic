//! What:
//!     The doctor check about programs and folders somebody decided on
//!     that are not on this PC any more.
//! Why:
//!     Programs are uninstalled and folders renamed long after the decision.
//!     The answer has no effect then,
//!     and no rule of Windows is missing for it.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! export function checkPlaces(env: Environment, olderState: DoctorOlderState): DoctorCheck
//! export function hasARule(rules: OtherRule[], id: string): boolean
//! export function programIsGone(env: Environment, target: Target): boolean
//! ```

/// What:
///     `crate::cmd_doctor::{ answers_or_unknown, fine, trouble, unknown }` read the answers with the rules of Windows
///     and build the three kinds of result.
/// Why:
///     Every check of doctor speaks through the same few functions.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { answersOrUnknown, fine, trouble, unknown } from './cmd_doctor.ts';
/// ```
use crate::cmd_doctor::{
    answers_or_unknown,
    fine,
    trouble,
    unknown,
};
/// What:
///     `crate::cmd_doctor_older::{ DoctorOlderState, older_blocks_check }` name the one cause
///     that an older `wfwc` is still there.
/// Why:
///     This check then reports `not checked` in place of a false trouble.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { DoctorOlderState, olderBlocksCheck } from './cmd_doctor_older.ts';
/// ```
use crate::cmd_doctor_older::{
    DoctorOlderState,
    older_blocks_check,
};
/// What:
///     `crate::environment::{ Environment, PlacePresence }` are everything a command asks of the PC,
///     and the three answers about one place:
///     present,
///     missing,
///     or on a drive that is not plugged in.
/// Why:
///     Only the PC knows what is still there.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Environment, PlacePresence } from './environment.ts';
/// ```
use crate::environment::{
    Environment,
    PlacePresence,
};
/// What:
///     `wfwc_rule_core::screen::{ DoctorCheck, format_plural }` are one result of doctor,
///     and a number with its word.
/// Why:
///     The reason counts folders and programs.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { DoctorCheck, formatPlural } from 'wfwc_rule_core';
/// ```
use wfwc_rule_core::screen::{
    DoctorCheck,
    format_plural,
};
/// What:
///     `wfwc_rule_core::{ Target, WindowsPath, is_windows_itself }` are what an answer is about,
///     its path,
///     and the test for `System`,
///     the core of Windows.
/// Why:
///     `System` is no file,
///     so looking for it would always find it gone.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Target, WindowsPath, isWindowsItself } from 'wfwc_rule_core';
/// ```
use wfwc_rule_core::{
    Target,
    WindowsPath,
    is_windows_itself,
};
/// What:
///     `wfwc_service_messages::OtherRule` is one rule as Windows has it.
/// Why:
///     The name of a rule holds the id of the answer it belongs to.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { OtherRule } from 'wfwc_service_messages';
/// ```
use wfwc_service_messages::OtherRule;

/// What:
///     `CHECK_NAME` is the name of this check in the list of doctor.
/// Why:
///     Every result of it carries the same one.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const CHECK_NAME = 'What you decided on';
/// ```
const CHECK_NAME: &str = "What you decided on";

/// What:
///     `has_a_rule` says whether Windows has a rule for the answer with this id.
/// Why:
///     A signed program that moved with an update has its rule under the new path,
///     so the id is looked for and not the path.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function hasARule(rules: OtherRule[], id: string): boolean
/// ```
pub(crate) fn has_a_rule(
    rules: &[OtherRule],
    id: &str,
) -> bool {
    // `.any()` stops at the first rule for which the closure says yes.
    return rules.iter().any(|rule| return rule.name.contains(id));
}

/// What:
///     `program_is_gone` says whether an answer is about one program and that program is not there.
/// Why:
///     Nothing has to be repaired for a program that was uninstalled.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function programIsGone(env: Environment, target: Target): boolean
/// ```
pub(crate) fn program_is_gone(
    env: &mut dyn Environment,
    target: &Target,
) -> bool {
    return match target {
        Target::Program {
            path,
            ..
        } => !is_windows_itself(path) && env.place_presence(path) != PlacePresence::Present,
        _ => false,
    };
}

/// What:
///     `check_places` reports decided programs and folders that are not there now.
/// Why:
///     Such an answer has no effect,
///     and somebody who renamed a folder has to decide about the new name.
///     One on an unplugged drive is harmless,
///     because its rules are kept.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function checkPlaces(env: Environment, olderState: DoctorOlderState): DoctorCheck
/// ```
pub(super) fn check_places(
    env: &mut dyn Environment,
    older_state: DoctorOlderState,
) -> DoctorCheck {
    if let Some(reason) = older_blocks_check(older_state) {
        return unknown(CHECK_NAME, reason.as_str());
    }
    let (answers, rules) = match answers_or_unknown(env) {
        Ok(value) => value,
        Err(message) if message.contains("service") => {
            return unknown(CHECK_NAME, "needs the service");
        }
        Err(message) => return unknown(CHECK_NAME, message.as_str()),
    };
    // `Vec::new()` starts each list empty; the gone folders are named before the gone programs.
    let mut folders: Vec<String> = Vec::new();
    let mut programs: Vec<String> = Vec::new();
    let mut unplugged: Vec<String> = Vec::new();
    for view in &answers.answers {
        // Nobody decided this one and it ends when the PC restarts, so nobody has to look after it.
        if view.decided_by == wfwc_service_messages::DecidedBy::Countdown {
            continue;
        }
        // The second value is the list this answer belongs to when its place is gone.
        let (path, gone): (&WindowsPath, &mut Vec<String>) = match &view.rule.target {
            Target::Folder {
                path,
            } => (path, &mut folders),
            Target::Program {
                path,
                ..
            } if !is_windows_itself(path)
                && !has_a_rule(rules.as_slice(), view.rule.id.as_str()) =>
            {
                (path, &mut programs)
            }
            _ => continue,
        };
        match env.place_presence(path) {
            PlacePresence::Present => {}
            PlacePresence::Missing => gone.push(path.as_str().to_string()),
            PlacePresence::DriveNotThere => unplugged.push(path.as_str().to_string()),
        }
    }
    let how_many: String = match (folders.len(), programs.len()) {
        (0, count) => format_plural(count, "program", "programs"),
        (count, 0) => format_plural(count, "folder", "folders"),
        (some, others) => format!(
            "{} and {}",
            format_plural(some, "folder", "folders"),
            format_plural(others, "program", "programs")
        ),
    };
    // `.append` moves everything out of the second list to the end of the first.
    folders.append(&mut programs);
    // The first one gets a sentence that says what it means, the others follow by name.
    if let Some((first, others)) = folders.split_first() {
        let verb: &str = if others.is_empty() { "is" } else { "are" };
        let mut details: Vec<String> = Vec::from([format!(
            "{first} is not there, so its answer has no effect."
        )]);
        details.extend_from_slice(others);
        let mut check: DoctorCheck = trouble(
            CHECK_NAME,
            &format!("{how_many} {verb} not there now"),
            details,
        );
        // `Some(...)` means the check has a command that mends it.
        check.mend_command = Some("wfwc rules".to_string());
        return check;
    }
    if let Some(first) = unplugged.first() {
        return fine(
            CHECK_NAME,
            &format!(
                "{first} is on a drive that is not plugged in; its rules are kept, which is harmless"
            ),
        );
    }
    return fine(CHECK_NAME, "every program and folder is there");
}
