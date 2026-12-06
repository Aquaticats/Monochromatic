//! What:
//! What a caller runs `update` or `outdated` through:
//! every tool of the plan,
//! or only the tools the names a person wrote select.
//! Why:
//! With `check` set nothing is installed and nothing is written;
//! otherwise a failed npm or PyPI lookup for a tool that is locked but not installed triggers one sync of just
//! those tools (and what they need),
//! then one retry of each such lookup.
//! A caller imports from `update` and never from this file.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! export function runUpdate(scope, env, runner, http, host, check): UpdateReport;
//! export function runUpdateFor(scope, env, runner, http, host, check, names: string[]): UpdateReport;
//! ```

/// Imports `BTreeSet`,
/// a set sorted by value.
use std::collections::BTreeSet;

/// Imports what this file uses from `super::super::context`.
use super::super::context::Host;
/// Imports `ToolchainError` from `super::super::error`.
use super::super::error::ToolchainError;
/// Imports `HttpGet` from `super::super::http`.
use super::super::http::HttpGet;
/// Imports what this file uses from `super::super::load`.
use super::super::load::{
    Loaded,
    load,
};
/// Imports `parse_plan` from `super::super::plan`,
/// which reads a rewritten plan back before it is used.
use super::super::plan::parse_plan;
/// Imports the write of one entry's request into the plan's text.
use super::super::plan_request_rewrite::plan_with_the_request_of;
/// Imports `Runner` from `super::super::runner`.
use super::super::runner::Runner;
/// Imports what this file uses from `super::super::scope`.
use super::super::scope::{
    EnvMap,
    Scope,
};
/// Imports the builder of the command a remedy prints.
use super::super::the_command_a_remedy_prints::the_command;
/// Imports the argument reader,
/// the selection a command line makes,
/// and the refusal a version whose tool the plan does not hold answers with.
use super::super::update_select::{
    read_names,
    select_with_versions,
};

/// Imports the update over files that are already read.
use super::the_update_itself::update_loaded;
/// Imports the report the update answers with,
/// and what a lookup that fails means to the run.
use super::what_an_update_did::{
    UpdateReport,
    WhatAFailedLookupMeans,
};
/// What:
/// Runs `update` (or `outdated`) over every tool of the plan in a scope.
/// Why:
/// It is `run_update_for` with no names.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export function runUpdate(scope, env, runner, http, host, check): UpdateReport
/// ```
pub fn run_update(
    scope: &Scope,
    env: &EnvMap,
    runner: &dyn Runner,
    http: &dyn HttpGet,
    host: &Host,
    check: bool,
) -> Result<UpdateReport, ToolchainError> {
    return run_update_for(scope, env, runner, http, host, check, &[]);
}

/// What:
/// Runs `update` (or `outdated`) in a scope for the tools the `names` arguments select
/// (every tool when `names` is empty).
/// An argument is a pattern,
/// a tool id,
/// or a tool id with a version (`cargo:fastmod@2.0.0`),
/// which sets that entry's request to the version and resolves its row.
/// Why:
/// With `check` set nothing is installed and nothing is written.
/// Otherwise a failed npm or PyPI lookup for a
///           tool that is locked but not installed triggers one sync of just those tools (and what they need),
/// then one
///           retry of each such lookup;
/// a second failure stays a failure naming the tool.
/// With names,
/// only the selected tools are looked up;
/// every other row keeps its version and artifacts and takes the plan's current bins,
/// env and options,
/// as offline `install --lockfile-only` would give it.
/// A new tool is therefore resolved alone by naming it,
/// and a plan entry the lock cannot hold that the names left out is refused before any lookup.
/// A lookup that fails holds the tool when no names were given (a plain `update` sweeps the whole plan),
/// and fails the run when they were (a named `update` asked for those rows).
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export function runUpdateFor(scope, env, runner, http, host, check, names: string[]): UpdateReport
/// ```
pub fn run_update_for(
    scope: &Scope,
    env: &EnvMap,
    runner: &dyn Runner,
    http: &dyn HttpGet,
    host: &Host,
    check: bool,
    names: &[String],
) -> Result<UpdateReport, ToolchainError> {
    let loaded: Loaded = load(scope)?;
    let mut only: Option<BTreeSet<String>> = None;
    // What: what a versioned argument writes into the plan, once it is known which text the plan holds.
    // Why: the write is spliced into the bytes that were read, so the plan's comments and layout survive,
    //  and the plan a run resolves is the text it would publish rather than the one on disk.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // let rewritten: string | undefined;
    // ```
    let mut rewritten: Option<String> = None;
    if !names.is_empty() {
        let read = read_names(names)?;
        let (selected, versions) = select_with_versions(&loaded.plan, &read)?;
        only = Some(selected);
        if !versions.is_empty() {
            rewritten = the_plan_with_the_named_requests(&loaded, scope, &versions)?;
        }
    }
    // What: the files this run resolves, which are the plan as it would be written and the lock it would hold.
    // Why: a version moves one request before anything is looked up, so a lookup that fails leaves the file on disk
    //  as it was, and the publish that follows writes the plan and then the lock.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const loadable: Loaded = rewritten === undefined ? loaded : { ...loaded, plan: parsePlan(scope.kind, rewritten, label), planText: rewritten };
    // ```
    let mut loadable: Loaded = loaded;
    if let Some(text) = &rewritten {
        loadable.plan = parse_plan(scope.kind, text, &scope.plan_file.display().to_string())?;
        loadable.plan_text = text.clone();
    }
    return update_loaded(
        &loadable,
        scope,
        env,
        runner,
        http,
        host,
        check,
        // What: what a lookup that fails means to this run: a hold for a plain `update`, a failure otherwise.
        // Why: a plain `update` sweeps every tool, so one tool it cannot look up need not stop the others;
        //  a named `update` asked for particular rows, and `outdated` writes nothing at all.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const failedLookups = check || only !== undefined ? 'fails' : 'holds';
        // ```
        if check || only.is_some() {
            WhatAFailedLookupMeans::Fails
        } else {
            WhatAFailedLookupMeans::Holds
        },
        only.as_ref(),
        &the_command(scope.kind, "update", ""),
        rewritten.as_deref(),
    );
}

/// What:
/// The plan's text with the request of each versioned argument set to the version it names,
/// or `None` when every entry already asks for the version the command named.
/// Why:
/// A version is written at the entry's own `request` and nowhere else,
/// so the file people edit keeps its comments and its layout;
/// the new text is built from the entry's own request source,
/// because a tool's id and the repository its request names are not the same text
/// (`llama.cpp` is `github:ggml-org/llama.cpp`).
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function thePlanWithTheNamedRequests(loaded: Loaded, scope: Scope, versions: [string, string][]): string | undefined
/// ```
fn the_plan_with_the_named_requests(
    loaded: &Loaded,
    scope: &Scope,
    versions: &[(String, String)],
) -> Result<Option<String>, ToolchainError> {
    let label: String = scope.plan_file.display().to_string();
    let mut requests: Vec<(String, String)> = Vec::new();
    for (id, range) in versions {
        let Some(declaration) = loaded.plan.tools.iter().find(|tool| return tool.id == *id) else {
            return Err(ToolchainError::config(format!(
                "{label} holds no tool named {id}"
            )));
        };
        requests.push((
            id.clone(),
            format!("{}@{range}", declaration.request.source),
        ));
    }
    let text: String = plan_with_the_request_of(scope.kind, &loaded.plan_text, &label, &requests)?;
    if text == loaded.plan_text {
        return Ok(None);
    }
    return Ok(Some(text));
}
