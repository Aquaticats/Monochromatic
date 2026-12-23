//! What:
//!     The takeover plan report that `wfwc-svc.exe takeover-plan` prints as JSON.
//! Why:
//!     Every command met by an older wfwc reads these counts and refusal reasons before asking once.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! export type TakeoverPlan = { trusted: boolean; problems: string[]; ... };
//! export function parseTakeoverPlan(text: string): TakeoverPlan
//! ```

/// What:
///     `serde::{ Deserialize, Serialize }` turn the service program's plan JSON into this value and back.
/// Why:
///     The plan arrives over a child process's standard output as JSON data.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // `JSON.parse` and `JSON.stringify` with a schema such as zod.
/// ```
use serde::{
    Deserialize,
    Serialize,
};
/// What:
///     `wfwc_rule_core::screen::OlderTakeover` is the plain plan value the screen and setup step use.
/// Why:
///     The command maps the service report once into the rule core's screen value.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { OlderTakeover } from 'wfwc_rule_core';
/// ```
use wfwc_rule_core::screen::OlderTakeover;

/// What:
///     `TakeoverPlan` mirrors the JSON report of `wfwc-svc.exe takeover-plan`.
/// Why:
///     The offer screen shows its counts,
///     its refusal reasons and whether a take-over is half done.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type TakeoverPlan = {
///   trusted: boolean; problems: string[]; unreadable: string[]; put_aside: string[];
///   older: boolean; unfinished: boolean; rolling_back: boolean; folders: number; folder_answers: number;
///   folders_kept: number; single_programs: number; programs: number; answers: number;
///   old_rules: number; new_rules: number; rules_to_remove: number; rules_kept: number;
/// };
/// ```
#[derive(Clone, Debug, Default, Deserialize, Eq, PartialEq, Serialize)]
#[serde(default)]
pub struct TakeoverPlan {
    /// Whether the older watch list and record passed their owner and rights check.
    pub trusted: bool,
    /// Why the plan was refused;
    /// empty when trusted.
    pub problems: Vec<String>,
    /// What could not be read while planning;
    /// empty when everything needed was read.
    pub unreadable: Vec<String>,
    /// Names of untrusted record or folder items that setup puts aside when no older version exists.
    pub put_aside: Vec<String>,
    /// Whether an older wfwc installation was found.
    pub older: bool,
    /// Whether a recorded take-over was begun and has not finished.
    pub unfinished: bool,
    /// Whether the older version is being put back after a take-over was cut off.
    pub rolling_back: bool,
    /// How many folder rules the older watch list holds.
    pub folders: usize,
    /// How many folder rules become kept folder decisions.
    pub folder_answers: usize,
    /// How many folder rules stay as they are because the new version has no answer for them.
    pub folders_kept: usize,
    /// How many single-program decisions become kept program decisions.
    pub single_programs: usize,
    /// How many distinct program files the kept decisions cover.
    pub programs: usize,
    /// How many new stored answers takeover will write.
    pub answers: usize,
    /// How many older Windows rules were found.
    pub old_rules: usize,
    /// How many Windows rules the new answers require.
    pub new_rules: usize,
    /// How many older Windows rules are covered and will be removed after the new ones exist.
    pub rules_to_remove: usize,
    /// How many older Windows rules stay exactly as they are.
    pub rules_kept: usize,
}

/// What:
///     `to_older_takeover` maps the service report into the plain value the screens and setup step carry.
/// Why:
///     The screen and the confirmed step use the same counts and reasons the plan reported.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function toOlderTakeover(plan: TakeoverPlan): OlderTakeover
/// ```
pub fn to_older_takeover(plan: &TakeoverPlan) -> OlderTakeover {
    // `OlderTakeover { ... }` copies each field the screen and raised part need.
    return OlderTakeover {
        trusted: plan.trusted,
        older: plan.older,
        half_done: plan.unfinished,
        rolling_back: plan.rolling_back,
        plan_unknown: false,
        problems: plan.problems.clone(),
        unreadable: plan.unreadable.clone(),
        folders: plan.folders,
        folder_answers: plan.folder_answers,
        folders_kept: plan.folders_kept,
        single_programs: plan.single_programs,
        programs: plan.programs,
        old_rules: plan.old_rules,
        rules_kept: plan.rules_kept,
    };
}

/// What:
///     `takeover_plan_without_numbers` is the half-done plan used when the plan cannot be read.
/// Why:
///     The take-over marker alone tells that a take-over is unfinished without its counts.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function takeoverPlanWithoutNumbers(): OlderTakeover {
///   return { trusted: true, older: true, half_done: true, rolling_back: false, plan_unknown: true, ...zeros };
/// }
/// ```
pub fn takeover_plan_without_numbers() -> OlderTakeover {
    return OlderTakeover {
        trusted: true,
        older: true,
        half_done: true,
        rolling_back: false,
        plan_unknown: true,
        problems: Vec::new(),
        unreadable: Vec::new(),
        folders: 0,
        folder_answers: 0,
        folders_kept: 0,
        single_programs: 0,
        programs: 0,
        old_rules: 0,
        rules_kept: 0,
    };
}

/// What:
///     `takeover_plan_needs_offer` says whether a plan calls for the take-over or put-back question.
/// Why:
///     Setup reads the plan's own fields instead of words in an error text.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function takeoverPlanNeedsOffer(plan: TakeoverPlan): boolean {
///   return plan.unfinished || plan.rolling_back;
/// }
/// ```
pub fn takeover_plan_needs_offer(plan: &TakeoverPlan) -> bool {
    return plan.unfinished || plan.rolling_back;
}

/// What:
///     `plan_matches_seen` says whether the plan read again is still the one the person saw.
/// Why:
///     The raised part refuses to start when any count,
///     refusal or half-done mark changed.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function planMatchesSeen(seen: OlderTakeover, current: OlderTakeover): boolean {
///   return JSON.stringify(seen) === JSON.stringify(current);
/// }
/// ```
pub fn plan_matches_seen(
    seen: &OlderTakeover,
    current: &OlderTakeover,
) -> bool {
    return seen == current;
}

/// What:
///     `parse_takeover_plan` reads the JSON text that `wfwc-svc.exe takeover-plan` printed.
/// Why:
///     A missing or unreadable report becomes one plain error instead of a guessed plan.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function parseTakeoverPlan(text: string): TakeoverPlan {
///   return JSON.parse(text);
/// }
/// ```
pub fn parse_takeover_plan(text: &str) -> Result<TakeoverPlan, String> {
    let trimmed: &str = text.trim();
    if trimmed.is_empty() {
        return Err("the plan command printed nothing".to_string());
    }
    // `serde_json::from_str` returns the plan value or a parse error.
    let parsed: Result<TakeoverPlan, _> = serde_json::from_str(trimmed);
    // `match` returns the plan or a plain error text.
    return match parsed {
        Ok(plan) => Ok(plan),
        Err(error) => Err(format!("cannot read the takeover plan: {error}")),
    };
}

/// What:
///     `done_plan_from_journal_text` reads the take-over numbers from a finished journal record.
/// Why:
///     `takeover-plan` can describe an empty PC once the take-over finished,
///     while the journal still holds the plan the take-over actually ran with.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function donePlanFromJournalText(text: string): OlderTakeover | undefined
/// ```
pub fn done_plan_from_journal_text(text: &str) -> Option<OlderTakeover> {
    // `record` is the finished journal record with its confirmed plan.
    let record: JournalDonePlan = match serde_json::from_str(text) {
        Ok(value) => value,
        Err(_) => return None,
    };
    if record.phase != "done" || !record.plan.older {
        // `None` refuses an unfinished record or a plan that describes no older version.
        return None;
    }
    // `Some(...)` hands back the true older-version numbers the take-over ran with.
    return Some(to_older_takeover(&record.plan));
}

/// What:
///     `JournalDonePlan` is the two journal fields the finished screen needs.
/// Why:
///     Unknown journal fields are ignored while the phase and confirmed plan are read.
#[derive(Deserialize)]
struct JournalDonePlan {
    /// The journal phase word.
    phase: String,
    /// The plan the take-over ran with.
    plan: TakeoverPlan,
}
