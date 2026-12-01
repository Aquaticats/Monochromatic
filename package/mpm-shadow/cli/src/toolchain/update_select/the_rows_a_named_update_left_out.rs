//! What:
//! The plan tools a named `update` did not select that the lock cannot hold as they are,
//! and the refusal that names them.
//! Why:
//! Keeping such a row would write a lock that fails `install --lockfile-only --frozen-lockfile`,
//! and resolving it unasked would move what the caller did not name.
//! A caller imports from `update_select` and never from this file.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // the-rows-a-named-update-left-out.ts
//! export function unnamedNeedingResolution(plan: Plan, disagreement: Disagreement | undefined, selected: Set<string>): string[]
//! export function leftOutRefusal(scope: 'repo' | 'global', ids: string[]): ToolchainError
//! ```

/// Imports `BTreeSet`,
/// a sorted set.
use std::collections::BTreeSet;

/// Imports what this module uses from `super::super::agree`.
use super::super::agree::Disagreement;
/// Imports `ToolchainError` from `super::super::error`.
use super::super::error::ToolchainError;
/// Imports `Plan` from `super::super::plan`.
use super::super::plan::Plan;
/// Imports `ScopeKind` from `super::super::scope`,
/// the scope whose plan the named `update` was run for.
use super::super::scope::ScopeKind;
/// Imports the builder of the command a remedy prints.
use super::super::the_command_a_remedy_prints::the_command;

/// What:
/// The plan tools `update <tool>...` did not select that the lock cannot hold as they are:
/// no lock row (the tool is new,
/// or there is no lock file),
/// or a resolution-affecting edit in the plan.
/// Why:
/// Keeping their rows would write a lock that fails `install --lockfile-only --frozen-lockfile`,
/// and resolving them unasked would move what the caller did not name,
/// so the command refuses and names them.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export function unnamedNeedingResolution(plan: Plan, disagreement: Disagreement | undefined, selected: Set<string>): string[]
/// ```
pub fn unnamed_needing_resolution(
    plan: &Plan,
    disagreement: Option<&Disagreement>,
    selected: &BTreeSet<String>,
) -> Vec<String> {
    let mut ids: Vec<String> = Vec::new();
    for declaration in &plan.tools {
        if selected.contains(&declaration.id) {
            continue;
        }
        let needs: bool = match disagreement {
            None => true,
            Some(found) => found.ids_needing_update().contains(&declaration.id),
        };
        if needs {
            ids.push(declaration.id.clone());
        }
    }
    return ids;
}

/// What:
/// The refusal for a named `update` that left out tools the lock cannot hold,
/// in the scope of the run that refused.
/// Why:
/// It tells the caller both ways forward:
/// name those tools too,
/// or update everything,
/// and both commands are verbs of this tool run where the plan is.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export function leftOutRefusal(scope: 'repo' | 'global', ids: string[]): ToolchainError
/// ```
pub fn left_out_refusal(
    scope: ScopeKind,
    ids: &[String],
) -> ToolchainError {
    return ToolchainError::drift(format!(
        "update was given tool names but the plan also has entries the lock cannot hold as they are (new, or edited in a way \
         that moves their version or artifacts): {}; add them to the names (`{} ... {}`) or run `{}` \
         with no names",
        ids.join(", "),
        the_command(scope, "update", ""),
        ids.join(" "),
        the_command(scope, "update", "")
    ));
}
