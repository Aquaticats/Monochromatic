//! What:
//!     Choosing how long one of the person's own answers lasts and applying it.
//! Why:
//!     The duration choice and its confirmation are one change of the stored answer.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! export function changeDuration(env: Environment, rule: Rule, yes: boolean): number
//! ```

/// What:
///     `crate::change_flow::{ ChangeKind, perform_confirmed_change }` apply one confirmed change
///     and pick the outcome screen for it.
/// Why:
///     Changing an answer's duration uses the shared permission-window and outcome path.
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
///     `crate::environment::{ ConfirmedChange, Environment }` are the changed-answer request and
///     the machine boundary that reads the clock and boot id.
/// Why:
///     The new duration is computed from the environment's clock and boot id
///     and sent as one confirmed answer change.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { ConfirmedChange, Environment } from './environment.ts';
/// ```
use crate::environment::{
    ConfirmedChange,
    Environment,
};
/// What:
///     `crate::output::{ ask_question, confirm_screen, show_screen }` print screens and read answers
///     through the environment.
/// Why:
///     The duration list is asked with any valid answer,
///     the confirmation asks `y` and leaving prints the nothing-changed screen.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { askQuestion, confirmScreen, showScreen } from './output.ts';
/// ```
use crate::output::{
    ask_question,
    confirm_screen,
    show_screen,
};
/// What:
///     `wfwc_rule_core::screen::{ AnswerMeaning, ExpiryChoice, OwnDurationChange, Screen, change_expiry_screen,
///     nothing_changed_screen, own_duration_confirmation_screen }` are the duration list,
///     the chosen duration,
///     the confirmation data,
///     the screen type and the screens for choosing and confirming.
/// Why:
///     Every duration word and the old and new effect come from the shared screen module.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { AnswerMeaning, ExpiryChoice, OwnDurationChange, Screen, changeExpiryScreen, nothingChangedScreen, ownDurationConfirmationScreen } from 'wfwc_rule_core';
/// ```
use wfwc_rule_core::screen::{
    AnswerMeaning,
    ExpiryChoice,
    OwnDurationChange,
    Screen,
    change_expiry_screen,
    nothing_changed_screen,
    own_duration_confirmation_screen,
};
/// What:
///     `wfwc_rule_core::{ Expiry, Rule }` are one stored answer and how long it lasts
///     (a fixed time,
///     until restart,
///     or forever).
/// Why:
///     The command clones the stored answer and gives the copy the newly chosen expiry.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Expiry, Rule } from 'wfwc_rule_core';
/// ```
use wfwc_rule_core::{
    Expiry,
    Rule,
};

/// What:
///     `expiry_for_choice` turns one fixed duration choice into the expiry a stored answer gets now.
/// Why:
///     The duration choice list holds no clock or boot id and the command supplies both.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function expiryForChoice(choice: ExpiryChoice, now: number, bootId: number): Expiry
/// ```
fn expiry_for_choice(
    choice: ExpiryChoice,
    now_unix_seconds: i64,
    boot_id: u32,
) -> Expiry {
    // What:     `match` over `ExpiryChoice` maps every offered duration to one `Expiry`
    //           enum value: a fixed Unix time with `unix_seconds`,
    //           a `boot_id` for until-restart,
    //           or `Forever`.
    //           `now_unix_seconds` is `i64` (a signed 64-bit number, not `i32` or `u32`)
    //           because Unix seconds fit there on every target.
    // Why:      The duration list only carries fixed choices,
    //           so the command turns the chosen one into the real expiry the answer stores.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // switch (choice) {
    //   case ExpiryChoice.FiveMinutes: return { kind: 'at', unixSeconds: now + 300 };
    //   ...
    //   case ExpiryChoice.Forever: return { kind: 'forever' };
    // }
    // ```
    match choice {
        ExpiryChoice::FiveMinutes => {
            return Expiry::At {
                unix_seconds: now_unix_seconds + 300,
            };
        }
        ExpiryChoice::OneHour => {
            return Expiry::At {
                unix_seconds: now_unix_seconds + 3_600,
            };
        }
        ExpiryChoice::TwelveHours => {
            return Expiry::At {
                unix_seconds: now_unix_seconds + 43_200,
            };
        }
        ExpiryChoice::UntilRestart => {
            return Expiry::UntilRestart {
                boot_id,
            };
        }
        ExpiryChoice::Forever => return Expiry::Forever,
    }
}

/// What:
///     `change_duration` shows the fixed durations and applies the chosen one.
/// Why:
///     Changing how long an answer lasts needs the named rule and both durations before `y`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function changeDuration(env: Environment, rule: Rule, yes: boolean): number
/// ```
pub(crate) fn change_duration(
    env: &mut dyn Environment,
    rule: &Rule,
    yes: bool,
) -> i32 {
    let screen: Screen = change_expiry_screen();
    let meaning: AnswerMeaning = ask_question(env, &screen);
    // What:     `let AnswerMeaning::Choose { index } = meaning else { ... }` reads the chosen
    //           number or runs the `else` branch when the person left without choosing.
    // Why:      Leaving or any other answer means nothing changes and the command exits 1.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (meaning.kind !== 'choose') { showScreen(env, nothingChangedScreen()); return 1; }
    // const index = meaning.index;
    // ```
    let AnswerMeaning::Choose {
        index,
    } = meaning
    else {
        let left: Screen = nothing_changed_screen();
        show_screen(env, &left);
        return 1;
    };
    // What:     `ExpiryChoice::ALL` is a fixed slice of the offered durations;
    //           `.get(index - 1)` returns an `Option` with the chosen one or `None` when out of range.
    // Why:      A typed number that names no duration must not panic; the person gets the
    //           nothing-changed screen instead.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const choice: ExpiryChoice | undefined = ExpiryChoice.ALL[typedIndex - 1];
    // if (choice === undefined) { showScreen(env, nothingChangedScreen()); return 1; }
    // ```
    let Some(choice) = ExpiryChoice::ALL.get(index - 1) else {
        let left: Screen = nothing_changed_screen();
        show_screen(env, &left);
        return 1;
    };
    let now: i64 = env.now_unix_seconds();
    // `u32` is an unsigned 32-bit integer, the boot id's size in the service messages.
    let boot_id: u32 = env.current_boot_id();
    // `*choice` copies the borrowed choice out of the slice element before passing it by value.
    let new_expiry: Expiry = expiry_for_choice(*choice, now, boot_id);
    // `.clone()` duplicates the stored answer so the replacement can get a new expiry
    // while the seen rule keeps the old one.
    let mut replacement: Rule = rule.clone();
    replacement.expiry = new_expiry;
    let duration_change: OwnDurationChange = OwnDurationChange {
        rule: rule.clone(),
        new_expiry,
    };
    let confirm: Screen = own_duration_confirmation_screen(&duration_change, now);
    if !confirm_screen(env, &confirm, yes) {
        return 1;
    }
    let change: ConfirmedChange = ConfirmedChange::ChangeAnswer {
        seen: rule.clone(),
        replacement: replacement.clone(),
    };
    // `Some(&replacement)` passes the optional borrowed replacement as the undo record.
    return perform_confirmed_change(env, &change, ChangeKind::RuleChange, Some(&replacement));
}
