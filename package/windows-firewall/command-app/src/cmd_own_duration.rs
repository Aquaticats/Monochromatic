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
///     `crate::change_flow` supplies the names this file uses.
/// Why:
///     This file keeps its decisions in one place and imports what it needs.
use crate::change_flow::{
    ChangeKind,
    perform_confirmed_change,
};
/// What:
///     `crate::environment` supplies the names this file uses.
/// Why:
///     This file keeps its decisions in one place and imports what it needs.
use crate::environment::{
    ConfirmedChange,
    Environment,
};
/// What:
///     `crate::output` supplies the names this file uses.
/// Why:
///     This file keeps its decisions in one place and imports what it needs.
use crate::output::{
    ask_question,
    confirm_screen,
    show_screen,
};
/// What:
///     `crate::rule_shapes` supplies the names this file uses.
/// Why:
///     This file keeps its decisions in one place and imports what it needs.
use crate::rule_shapes::rule_choice_from_rule;
/// What:
///     `wfwc_rule_core::screen` supplies the names this file uses.
/// Why:
///     This file keeps its decisions in one place and imports what it needs.
use wfwc_rule_core::screen::{
    AnswerMeaning,
    ExpiryChoice,
    OwnDurationChange,
    Screen,
    UndoneChange,
    change_expiry_screen,
    nothing_changed_screen,
    own_duration_confirmation_screen,
};
/// What:
///     `wfwc_rule_core` supplies the names this file uses.
/// Why:
///     This file keeps its decisions in one place and imports what it needs.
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
    // `match` maps every offered duration to its expiry shape.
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
    let AnswerMeaning::Choose {
        index,
    } = meaning
    else {
        let left: Screen = nothing_changed_screen();
        show_screen(env, &left);
        return 1;
    };
    let Some(choice) = ExpiryChoice::ALL.get(index - 1) else {
        let left: Screen = nothing_changed_screen();
        show_screen(env, &left);
        return 1;
    };
    let now: i64 = env.now_unix_seconds();
    let boot_id: u32 = env.current_boot_id();
    let new_expiry: Expiry = expiry_for_choice(*choice, now, boot_id);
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
    let undo: UndoneChange = UndoneChange::RuleChanged {
        name: None,
        rule: rule_choice_from_rule(rule),
    };
    return perform_confirmed_change(
        env,
        &change,
        ChangeKind::RuleChange,
        &undo,
        Some(&replacement),
    );
}
