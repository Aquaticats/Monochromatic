//! What:
//! What one `update` or `outdated` argument names:
//! a tool id,
//! a pattern,
//! or a tool id with the version the command sets its request to (`cargo:fastmod@2.0.0`),
//! and the plan tools those arguments select.
//! Why:
//! `pnpm update <pkg>@<version>` writes a version back to the place the dependency is declared,
//! and `update <tool id>@<version>` mirrors it:
//! the version names the request's new range,
//! so the argument has to be read apart before anything is looked up.
//! pnpm refuses a package that is not a direct dependency with `ERR_PNPM_UPDATE_VERSION_ON_INDIRECT_DEP`
//! (measured 2026-12-01,
//! pnpm 12.23.0,
//! case `case2-not-declared`),
//! because "there is nowhere to record the version";
//! a tool the plan does not hold is refused here for the same reason,
//! with the exit code this tool already answers an unknown name with.
//! A caller imports from `update` and never from this file.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // update_select.ts
//! export function readNames(arguments: string[]): { name: string; range?: string }[]  // throws
//! export function selectToolsWithVersions(plan: Plan, names: { name: string; range?: string }[]): { ids: Set<string>; versions: [string, string][] }  // throws
//! export function matchesPattern(pattern: string, text: string): boolean
//! export function selectTools(plan: Plan, patterns: string[]): Set<string>  // throws
//! export function unnamedNeedingResolution(plan: Plan, lock: Lock | undefined, selected: Set<string>): string[]
//! export function leftOutRefusal(scope: 'repo' | 'global', ids: string[]): Error
//! ```

/// Imports `BTreeSet`,
/// a sorted set.
use std::collections::BTreeSet;

/// Imports `ToolchainError` from `super::error`.
use super::error::ToolchainError;
/// Imports `Plan` from `super::plan`.
use super::plan::Plan;
/// Imports `separator_index` from `super::request`,
/// which is the one owner of where a request's range begins.
use super::request::separator_index;

/// What:
/// One argument of `update` or `outdated`:
/// the tool it names,
/// and the version it sets that tool's request to,
/// or `None` for an argument that sets no version.
/// Why:
/// A pattern and an id are read the same way until the range is split off,
/// and a version is part of what the command writes into the plan rather than something it looks up.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type UpdateName = { name: string; range?: string };
/// ```
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct UpdateName {
    /// The tool id or pattern,
    /// as the plan spells it.
    pub name: String,
    /// The version the argument sets the tool's request to,
    /// or `None` when it names no version.
    pub range: Option<String>,
}

/// What:
/// The arguments of `update` or `outdated`,
/// read apart into the tool each names and the version it sets.
/// Why:
/// A version is written into the plan,
/// so an argument that cannot be read as one has to be refused before any lookup
/// and before any file is touched:
/// a range that is empty or holds a space is a mistake in the command line,
/// not a plan this tool can write.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export function readNames(arguments: string[]): UpdateName[]
/// ```
pub fn read_names(arguments: &[String]) -> Result<Vec<UpdateName>, ToolchainError> {
    let mut read: Vec<UpdateName> = Vec::new();
    for argument in arguments {
        let Some(at) = separator_index(argument) else {
            read.push(UpdateName {
                name: argument.clone(),
                range: None,
            });
            continue;
        };
        let range: &str = &argument[at + 1..];
        if range.is_empty() {
            return Err(ToolchainError::config(format!(
                "update: {argument:?} names no version after `@`; write `<tool id>@<version>`, or drop the `@` to set no version"
            )));
        }
        // What: a range holding a space, a tab or a newline, which no request may hold.
        // Why: the plan's own reader refuses such a request, and the refusal is about the argument a person typed
        //  rather than about the file the command would have written.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (/\\s/.test(range)) throw new ConfigError(`update: ${JSON.stringify(argument)} holds a space, which no version can`);
        // ```
        if range.contains(char::is_whitespace) {
            return Err(ToolchainError::config(format!(
                "update: {argument:?} holds a space in its version, and no request may hold one"
            )));
        }
        read.push(UpdateName {
            name: argument[..at].to_string(),
            range: Some(range.to_string()),
        });
    }
    return Ok(read);
}

/// What:
/// The plan tools the arguments select,
/// with the version each argument sets,
/// and the refusal of a version whose tool the plan does not hold.
/// Why:
/// A version is recorded in one entry,
/// so naming one has to name a tool the plan holds;
/// the refusal lists every valid id,
/// as the refusal of an unknown pattern already does,
/// because the person's next try is to pick one of them.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export function selectToolsWithVersions(plan: Plan, names: UpdateName[]): { ids: Set<string>; versions: [string, string][] }
/// ```
pub fn select_with_versions(
    plan: &Plan,
    names: &[UpdateName],
) -> Result<(BTreeSet<String>, Vec<(String, String)>), ToolchainError> {
    let mut patterns: Vec<String> = Vec::new();
    let mut versions: Vec<(String, String)> = Vec::new();
    for name in names {
        match &name.range {
            Some(range) => versions.push((name.name.clone(), range.clone())),
            None => patterns.push(name.name.clone()),
        }
    }
    // What: the ids the arguments select: those a pattern matches, plus each tool an argument names a version for.
    // Why: a bare name selects the way it always did, and a versioned id selects exactly the one row it names,
    //  even when no pattern was given at all.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const ids = patterns.length === 0 ? new Set<string>() : selectTools(plan, patterns);
    // ```
    let mut ids: BTreeSet<String> = if patterns.is_empty() {
        BTreeSet::new()
    } else {
        select_tools(plan, &patterns)?
    };
    let mut unmatched: Vec<String> = Vec::new();
    for (id, _) in &versions {
        if !plan.tools.iter().any(|tool| return tool.id == *id) {
            unmatched.push(id.clone());
            continue;
        }
        ids.insert(id.clone());
    }
    if !unmatched.is_empty() {
        return Err(unnamed_refusal(&unmatched, plan));
    }
    return Ok((ids, versions));
}

/// The patterns that select plan tools,
/// and the wildcard one pattern is read with.
mod the_patterns_that_select_tools;

/// The rows a named update left out that the lock cannot hold.
mod the_rows_a_named_update_left_out;

/// Imports the refusal of a name that selects no tool,
/// which a version whose tool the plan does not hold answers with too.
use self::the_patterns_that_select_tools::unnamed_refusal;
/// Re-exports the pattern matcher and the selection,
/// which the tests and `update` read.
pub use self::the_patterns_that_select_tools::{
    matches_pattern,
    select_tools,
};
/// Re-exports the rows a named update left out,
/// and the refusal that names them.
pub use self::the_rows_a_named_update_left_out::{
    left_out_refusal,
    unnamed_needing_resolution,
};
