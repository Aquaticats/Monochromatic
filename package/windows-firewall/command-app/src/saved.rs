//! What:
//!     What this person's commands remember between runs:
//!     the list last shown,
//!     the rules last listed,
//!     and the last change with its undo details.
//! Why:
//!     A typed number picks the line this person last saw,
//!     and undo needs the last change and its restart details in a later command.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! export type SavedChange = ...;
//! export function encodePersonState(state: PersonState): string
//! export function decodePersonState(text: string): PersonState
//! ```

/// What:
///     `crate::environment::ConfirmedChange` is the structured change the raised part receives.
/// Why:
///     A change interrupted by a permission window resumes the same structured value.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { ConfirmedChange } from './environment.ts';
/// ```
use crate::environment::ConfirmedChange;
/// What:
///     `serde::{ Deserialize, Serialize }` turn the saved values into JSON and build them back.
/// Why:
///     The per-person state lives in one JSON file under the user's profile.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // `JSON.stringify` and `JSON.parse` with a schema such as zod.
/// ```
use serde::{
    Deserialize,
    Serialize,
};
/// What:
///     `wfwc_rule_core::screen::UndoneChange` is the undo description saved with the last change.
/// Why:
///     `wfwc undo` shows what will be taken back from this saved value.
use wfwc_rule_core::screen::UndoneChange;
/// What:
///     `wfwc_rule_core::{ Action, RefusedProgram, Rule, UndoneChange, WindowsPath }` are the stored answers,
///     refused rows and undo descriptions the commands remember.
/// Why:
///     These values are already serializable and shared with the screens.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Action, RefusedProgram, Rule, UndoneChange, WindowsPath } from 'wfwc_rule_core';
/// ```
use wfwc_rule_core::{
    Action,
    RefusedProgram,
    Rule,
    WindowsPath,
};
/// What:
///     `wfwc_service_messages::{ OtherRule, SeenTarget }` are the other-rule and seen-fact values.
/// Why:
///     The saved change holds the exact facts that were confirmed.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { OtherRule, SeenTarget } from 'wfwc_service_messages';
/// ```
use wfwc_service_messages::OtherRule;

/// What:
///     `PERSON_STATE_VERSION` is the format version of the saved per-person file.
/// Why:
///     An older or damaged file is ignored instead of breaking a command.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const PERSON_STATE_VERSION = 1;
/// ```
pub const PERSON_STATE_VERSION: u32 = 1;

/// What:
///     `RulesListKind` says which rule list `wfwc rules` showed last:
///     the person's own answers or rules found on this PC.
/// Why:
///     A typed number after `wfwc rules` picks a line of that last shown list.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type RulesListKind = 'own' | 'other';
/// ```
#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum RulesListKind {
    /// The person's own stored answers.
    Own,
    /// Rules of Windows or another program.
    Other,
}

/// What:
///     `SavedRulesList` is the rules list last shown to this person and which kind it was.
/// Why:
///     `wfwc rules` followed by a number acts on exactly the line the person saw.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type SavedRulesList = { kind: RulesListKind; own_rules: Rule[]; other_rules: OtherRule[] };
/// ```
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct SavedRulesList {
    /// Which list the person saw.
    pub kind: RulesListKind,
    /// The person's own answers in the shown order.
    pub own_rules: Vec<Rule>,
    /// The other rules in the shown order.
    pub other_rules: Vec<OtherRule>,
}

/// What:
///     `SavedLastChange` is one change the person made and how to undo it.
/// Why:
///     `wfwc undo` works for one minute in a later command and across a raised part.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type SavedLastChange = {
///   made_at_unix_seconds: number; undo: UndoneChange; resume: SavedResume;
///   undo_confirm: boolean;
/// };
/// ```
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct SavedLastChange {
    /// When the change was made,
    /// in Unix seconds.
    pub made_at_unix_seconds: i64,
    /// The undo confirmation the screens need.
    pub undo: UndoneChange,
    /// The exact structured change to resume when the raised part was not reached.
    pub resume: ConfirmedChange,
    /// Whether the person confirmed an `undo` request whose outcome was not yet shown.
    pub undo_confirmed: bool,
}

/// What:
///     `PersonState` is everything saved per person:
///     the refused list last shown and the last change.
/// Why:
///     The per-person file stays under the user's profile so others cannot change it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type PersonState = {
///   version: number; stopped_last_shown: RefusedProgram[];
///   rules_list: SavedRulesList | null; last_change: SavedLastChange | null;
/// };
/// ```
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct PersonState {
    /// The JSON format version.
    pub version: u32,
    /// The refused list last shown to this person.
    pub stopped_last_shown: Vec<RefusedProgram>,
    /// The rules list last shown to this person,
    /// when one was shown.
    pub rules_list: Option<SavedRulesList>,
    /// The last change this person made,
    /// when one was made.
    pub last_change: Option<SavedLastChange>,
}

/// An empty saved state for a person who has not run a list command yet.
impl Default for PersonState {
    /// Returns an empty state with the current format version.
    fn default() -> Self {
        return Self {
            version: PERSON_STATE_VERSION,
            stopped_last_shown: Vec::new(),
            rules_list: None,
            last_change: None,
        };
    }
}

/// What:
///     `encode_person_state` writes the person's state as JSON text.
/// Why:
///     The host saves the state through this one checked encoder.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function encodePersonState(state: PersonState): string { return JSON.stringify(state); }
/// ```
pub fn encode_person_state(state: &PersonState) -> Result<String, String> {
    // `serde_json::to_string` returns the JSON text or a plain parse error.
    return serde_json::to_string(state).map_err(|error| return error.to_string());
}

/// What:
///     `decode_person_state` parses saved JSON and ignores damaged or another-version state.
/// Why:
///     A damaged per-person file must not stop a command,
///     and only current-version state is trusted.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function decodePersonState(text: string): PersonState {
///   try { const s = JSON.parse(text); if (s.version !== PERSON_STATE_VERSION) return empty(); return s; } catch { return empty(); }
/// }
/// ```
pub fn decode_person_state(text: &str) -> PersonState {
    // `serde_json::from_str` returns a parsed value or an error.
    let parsed: Result<PersonState, _> = serde_json::from_str(text);
    let state: PersonState = match parsed {
        Ok(value) => value,
        Err(_) => return PersonState::default(),
    };
    if state.version != PERSON_STATE_VERSION {
        return PersonState::default();
    }
    return state;
}

/// What:
///     `undo_screen_value` keeps the undo description for a stored rule change.
/// Why:
///     The undo confirmation speaks the same words as every other change.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function undoneRule(choice: RuleChoice): UndoneChange { return { RuleChanged: choice }; }
/// ```
pub fn saved_program_change(
    action: Action,
    path: WindowsPath,
) -> UndoneChange {
    if action == Action::Allow {
        return UndoneChange::ProgramAllowed {
            path,
        };
    }
    return UndoneChange::ProgramBlocked {
        path,
    };
}
