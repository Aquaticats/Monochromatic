//! What:
//! The patterns an `update` or `outdated` command line selects plan tools with:
//! the wildcard match,
//! the selection a list of patterns makes,
//! and the refusal of a pattern that selects nothing.
//! Why:
//! pnpm selects packages with patterns such as `@babel/*`,
//! and a misspelled pattern that selected nothing would update nothing and look like success.
//! A caller imports from `update_select` and never from this file.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // the-patterns-that-select-tools.ts
//! export function matchesPattern(pattern: string, text: string): boolean
//! export function selectTools(plan: Plan, patterns: string[]): Set<string>  // throws
//! export function unnamedRefusal(unmatched: string[], plan: Plan): Error
//! ```

/// Imports `BTreeSet`,
/// a sorted set.
use std::collections::BTreeSet;

/// Imports `ToolchainError` from `super::super::error`.
use super::super::error::ToolchainError;
/// Imports `Plan` from `super::super::plan`.
use super::super::plan::Plan;

/// The ids of the plan's tools that match one pattern,
/// in plan order.
fn ids_matching(
    plan: &Plan,
    pattern: &str,
) -> Result<Vec<String>, ToolchainError> {
    let matcher = super::super::util::star_pattern(pattern).map_err(|error| {
        return ToolchainError::config(format!("cannot match the tool selector: {error}"));
    })?;
    let mut matched: Vec<String> = Vec::new();
    for declaration in &plan.tools {
        if matcher.is_match(&declaration.id) {
            matched.push(declaration.id.clone());
        }
    }
    return Ok(matched);
}

/// What:
/// The plan tools the `update` patterns select.
/// A pattern selects the tools whose id it matches;
/// a pattern with a leading `!` removes the tools it matches from the selection
/// (only exclusions select everything else);
/// no pattern at all selects every tool.
/// Why:
/// This is pnpm's `pnpm update "@babel/*" "!@babel/core"`.
/// A pattern that matches no plan tool is refused before any lookup,
/// naming it and listing every valid id,
/// because a misspelled name would otherwise update nothing and look like success.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export function selectTools(plan: Plan, patterns: string[]): Set<string>
/// ```
pub fn select_tools(
    plan: &Plan,
    patterns: &[String],
) -> Result<BTreeSet<String>, ToolchainError> {
    let mut included: BTreeSet<String> = BTreeSet::new();
    let mut excluded: BTreeSet<String> = BTreeSet::new();
    let mut has_inclusion: bool = false;
    let mut unmatched: Vec<String> = Vec::new();
    for pattern in patterns {
        let (negated, body): (bool, &str) = match pattern.strip_prefix('!') {
            Some(rest) => (true, rest),
            None => (false, pattern.as_str()),
        };
        let matched: Vec<String> = ids_matching(plan, body)?;
        if matched.is_empty() {
            unmatched.push(pattern.clone());
            continue;
        }
        if negated {
            excluded.extend(matched);
        } else {
            has_inclusion = true;
            included.extend(matched);
        }
    }
    if !unmatched.is_empty() {
        return Err(unnamed_refusal(&unmatched, plan));
    }
    if !has_inclusion {
        for declaration in &plan.tools {
            included.insert(declaration.id.clone());
        }
    }
    for id in &excluded {
        included.remove(id);
    }
    return Ok(included);
}

/// What:
/// The refusal for names that select no tool of the plan,
/// listing every valid id.
/// Why:
/// One sentence answers both a pattern that matches nothing and a version whose tool the plan does not hold,
/// so a person reads one shape whichever mistake they made.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function unnamedRefusal(unmatched: string[], plan: Plan): Error
/// ```
pub(super) fn unnamed_refusal(
    unmatched: &[String],
    plan: &Plan,
) -> ToolchainError {
    let mut valid: Vec<String> = Vec::new();
    for declaration in &plan.tools {
        valid.push(declaration.id.clone());
    }
    return ToolchainError::config(format!(
        "update names no tool of the plan: {}; the plan's tool ids are: {}",
        unmatched.join(", "),
        valid.join(", ")
    ));
}
