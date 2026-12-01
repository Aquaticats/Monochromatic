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

/// What:
/// Whether `text` matches `pattern`,
/// where `*` stands for any run of characters (including none) and every other character stands for itself.
/// Why:
/// pnpm selects packages with patterns such as `@babel/*`;
/// tool ids contain `:` and `/`,
/// which `*` crosses.
/// One pass over each text with a single remembered `*` position,
/// so the work is bounded by the lengths of both.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export function matchesPattern(pattern: string, text: string): boolean
/// ```
pub fn matches_pattern(
    pattern: &str,
    text: &str,
) -> bool {
    let pattern_chars: Vec<char> = pattern.chars().collect();
    let text_chars: Vec<char> = text.chars().collect();
    let mut pattern_index: usize = 0;
    let mut text_index: usize = 0;
    let mut star_pattern_index: Option<usize> = None;
    let mut star_text_index: usize = 0;
    while text_index < text_chars.len() {
        if pattern_index < pattern_chars.len() && pattern_chars[pattern_index] == '*' {
            star_pattern_index = Some(pattern_index);
            star_text_index = text_index;
            pattern_index += 1;
        } else if pattern_index < pattern_chars.len()
            && pattern_chars[pattern_index] == text_chars[text_index]
        {
            pattern_index += 1;
            text_index += 1;
        } else if let Some(star) = star_pattern_index {
            // The last `*` absorbs one more character and the match resumes after it.
            pattern_index = star + 1;
            star_text_index += 1;
            text_index = star_text_index;
        } else {
            return false;
        }
    }
    while pattern_index < pattern_chars.len() && pattern_chars[pattern_index] == '*' {
        pattern_index += 1;
    }
    return pattern_index == pattern_chars.len();
}

/// The ids of the plan's tools that match one pattern,
/// in plan order.
fn ids_matching(
    plan: &Plan,
    pattern: &str,
) -> Vec<String> {
    let mut matched: Vec<String> = Vec::new();
    for declaration in &plan.tools {
        if matches_pattern(pattern, &declaration.id) {
            matched.push(declaration.id.clone());
        }
    }
    return matched;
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
        let matched: Vec<String> = ids_matching(plan, body);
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
