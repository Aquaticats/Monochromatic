//! What:
//!     Finding the decisions about a program that Windows names by its real path.
//! Why:
//!     Programs like `mise` and `scoop` put every program behind a link.
//!     A person decides on the folder with the link,
//!     and Windows reports the program under the path the link leads to.
//!     Without this step a blocked program would be listed as one nobody decided on,
//!     and the window would ask about it.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! export function decisionsAboutRunningProgram(core: ServiceCore, rules: Rule[], program: WindowsPath,
//!   now: number, bootId: number): Rule[]
//! ```

/// What:
///     `wfwc_rule_core::{ Rule, WindowsPath, answers_for_file }` are a decision,
///     a path compared without regard to the size of letters,
///     and the function that finds the decisions about one path.
/// Why:
///     The same function decides which rules Windows gets,
///     so what is said about a stopped program agrees with what stopped it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Rule, WindowsPath, answersForFile } from 'wfwc_rule_core';
/// ```
use wfwc_rule_core::{
    Rule,
    WindowsPath,
    answers_for_file,
};

/// What:
///     `crate::core::ServiceCore` is the state of the service.
/// Why:
///     It knows for every program where it was found and where it really is.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { ServiceCore } from './core.ts';
/// ```
use crate::core::ServiceCore;

/// What:
///     `decisions_about_running_program` finds the decisions in `rules` about the program at `program`,
///     and about every place from which a known link leads to it.
///     `'a` says that the returned decisions are borrowed from `rules` and live as long as that list.
/// Why:
///     `rules` is a parameter of its own because one caller asks about a single decision.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function decisionsAboutRunningProgram(core: ServiceCore, rules: Rule[], program: WindowsPath,
///   now: number, bootId: number): Rule[]
/// ```
pub(crate) fn decisions_about_running_program<'a>(
    core: &ServiceCore,
    rules: &'a [Rule],
    program: &WindowsPath,
    now_unix_seconds: i64,
    current_boot_id: u32,
) -> Vec<&'a Rule> {
    let mut places: Vec<&WindowsPath> = Vec::from([program]);
    for file in &core.data.present {
        if file.real_path == *program && file.path != *program {
            places.push(&file.path);
        }
    }
    let mut found: Vec<&'a Rule> = Vec::new();
    for place in places {
        let signer: Option<String> = core.signer_for_present(place);
        for rule in answers_for_file(
            rules,
            place,
            signer.as_deref(),
            now_unix_seconds,
            current_boot_id,
        ) {
            // One decision may be about several places of the same program.
            if !found.contains(&rule) {
                found.push(rule);
            }
        }
    }
    return found;
}

/// What:
///     `mod tests` declares the tests of this file.
/// Why:
///     Links are known from the list of programs,
///     so the tests need neither links nor Windows.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // `decisions_about_a_running_program.test.ts` beside this file.
/// ```
#[cfg(test)]
#[path = "decisions_about_a_running_program_tests.rs"]
mod tests;
