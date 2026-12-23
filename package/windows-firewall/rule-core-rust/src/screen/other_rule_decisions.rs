//! What:
//!     The plain values naming a rule of Windows or another program that decides about a program.
//! Why:
//!     Deletion and undo screens name the rule that still blocks or lets a program out,
//!     and these values keep the screen module under the repository line limit.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! export type OtherRuleDecision = { ruleName: string; action: Action };
//! export type OtherRuleProgramDecision = { path: WindowsPath; ruleName: string; action: Action };
//! ```

/// What:
///     `crate::rule::Action` is the allow or block action of a rule that decides.
/// Why:
///     The sentence says whether the named rule keeps a program off the internet or lets it out.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Action } from '../rule.ts';
/// ```
use crate::rule::Action;
/// What:
///     `crate::windows_path::WindowsPath` is one Windows path stored as text whose equality ignores letter case.
/// Why:
///     A folder decision says which program file inside it a rule of Windows decides about.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { WindowsPath } from '../windows_path.ts';
/// ```
use crate::windows_path::WindowsPath;
/// What:
///     `serde::{ Deserialize, Serialize }` turn an undo outcome with deciding rules into saved data.
/// Why:
///     The service sends the last change to the command as JSON,
///     and the undo outcome can carry these deciding rules.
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
///     `OtherRuleDecision` names one rule of Windows or another program that decides about one target.
/// Why:
///     A deletion confirmation says which rule still keeps a program blocked or lets it out.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type OtherRuleDecision = { rule_name: string; action: Action };
/// ```
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct OtherRuleDecision {
    /// The display name of the deciding rule.
    pub rule_name: String,
    /// Whether that rule allows or blocks.
    pub action: Action,
}

/// What:
///     `OtherRuleProgramDecision` names one rule of Windows or another program that decides about one program in a folder.
/// Why:
///     Deleting a folder decision and undoing one name the rule still deciding about a program in it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type OtherRuleProgramDecision = { path: WindowsPath; rule_name: string; action: Action };
/// ```
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct OtherRuleProgramDecision {
    /// The program file inside the folder that the rule decides about.
    pub path: WindowsPath,
    /// The display name of the deciding rule.
    pub rule_name: String,
    /// Whether that rule allows or blocks the program.
    pub action: Action,
}
