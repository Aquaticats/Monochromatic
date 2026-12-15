//! What:
//! Resolves an update's first pass in plan order while independent registries can answer together.
//! Why:
//! The repository lock selected fourteen crates,
//! twelve npm packages and two PyPI packages at
//! the 2026-12-13T13:04:22+00:00 inspection.
//! One worker per represented registry overlaps those hosts without
//! increasing the number of in-flight reads to any of them.
//! A worker has only the shared HTTP client,
//! immutable declarations and its own output slots.
//! GitHub release walks,
//! notices and every other origin stay on the calling thread.
//! Scoped workers finish before retries,
//! holds or lock writes can start.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // looking_up_independent_registries.ts
//! const slots = plan.map(tool => ({ tool, locked: findTool(tool.id) }));
//! await Promise.all(groups.map(async group => {
//!   for (const slot of group) slot.answer = await lookup(slot.tool);
//! }));
//! return slots.map(slot => slot.answer ?? resolveOnCaller(slot));
//! ```

/// Imports the groups of requests and the selected names.
use std::collections::{
    BTreeMap,
    BTreeSet,
};
/// Imports the scoped workers whose borrows end before the next pass.
use std::thread;

/// Imports the caller's context,
/// which stays on the caller.
use super::super::context::Context;
/// Imports the only client a worker needs.
use super::super::http::HttpGet;
/// Imports each entry,
/// its previous version,
/// and the source of its release.
use super::super::model::{
    Declaration,
    LockedTool,
    Origin,
};
/// Imports the prefix searches owned by the calling thread.
use super::super::update_github::ReleaseLists;
/// Imports the same registry resolvers used on a serial retry.
use super::super::update_registry::{
    resolve_crate,
    resolve_npm,
    resolve_pypi,
};
/// Imports the shared version and exact-pin checks.
use super::super::update_resolve::{
    checked_version,
    keep,
    matching_pin,
};
/// Imports the lookup of an entry in the previous lock.
use super::super::util::find_tool;
/// Imports the single-tool and reporting rules shared with the serial path.
use super::resolving_one_tool::{
    Resolved,
    is_left_out,
    outcome_for,
    resolve_one,
};
/// Imports the outcome of a tool that the caller left out.
use super::what_an_update_did::{
    Outcome,
    OutcomeKind,
};

/// What:
/// A service whose requests are independent of those to every other service in this list.
/// Why:
/// A private group per host preserves the request order and pressure each registry saw before.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Registry = 'npm' | 'crates.io' | 'PyPI';
/// ```
#[derive(Clone, Copy, Eq, Ord, PartialEq, PartialOrd)]
enum Registry {
    /// The npm registry,
    /// including named distribution tags.
    Npm,
    /// The stable release metadata from crates.io.
    Crates,
    /// Python package metadata,
    /// including the wheel needed at bootstrap.
    PyPi,
}

/// One tool's output is borrowed by at most one worker.
/// The slot remains empty on a failed thread start so the caller can do that lookup.
struct Lookup<'a> {
    /// The declaration that selects the release.
    tool: &'a Declaration,
    /// The corresponding entry of the previous lock,
    /// if present.
    locked: Option<&'a LockedTool>,
    /// The result will be read at this position in the plan.
    slot: &'a mut Option<Resolved>,
}

/// The individual lookups of one registry run in their original order.
/// An error is still one tool's result and never cancels a later lookup.
fn read_registry(
    http: &dyn HttpGet,
    registry: Registry,
    jobs: Vec<(String, Lookup<'_>)>,
) {
    for (name, job) in jobs {
        let range: &str = &job.tool.request.range;
        let wanted = (range != "latest").then_some(range);
        let result = match registry {
            Registry::Npm => resolve_npm(http, &name, wanted),
            Registry::Crates => resolve_crate(http, &name, wanted),
            Registry::PyPi => resolve_pypi(http, job.tool, &name, wanted),
        };
        let checked = match result {
            Ok(resolution) => checked_version(job.tool, resolution),
            Err(error) => Err(error),
        };
        *job.slot = Some(outcome_for(job.tool, job.locked, checked));
    }
}

/// Runs one group on the caller when all the work belongs to registries.
/// A single group on its own therefore needs no worker.
fn run_groups(
    http: &(dyn HttpGet + Sync),
    mut groups: BTreeMap<Registry, Vec<(String, Lookup<'_>)>>,
    on_caller: impl FnOnce(),
    caller_has_work: bool,
) {
    let local = if caller_has_work {
        None
    } else {
        groups.pop_last()
    };
    thread::scope(|scope| {
        for (registry, jobs) in groups {
            let started = thread::Builder::new().spawn_scoped(scope, move || {
                read_registry(http, registry, jobs);
            });
            if let Err(error) = started {
                crate::notices::say(&format!(
                    "chromapm update: could not start a registry worker ({error}). Its lookups will run on the calling thread."
                ));
            }
        }
        if let Some((registry, jobs)) = local {
            read_registry(http, registry, jobs);
        }
        on_caller();
    });
}

/// Issues only independent registry reads to workers.
/// A client that cannot be shared keeps all requests in plan order.
pub(super) fn first_pass(
    ctx: &Context,
    plan: &[Declaration],
    only: Option<&BTreeSet<String>>,
    share_failed_lists: bool,
) -> Vec<Resolved> {
    let selected = plan
        .iter()
        .filter(|tool| return !is_left_out(only, &tool.id));
    let mut lists = ReleaseLists::for_tools(selected, share_failed_lists);
    let mut slots: Vec<Option<Resolved>> = plan.iter().map(|_| return None).collect();
    let mut groups: BTreeMap<Registry, Vec<(String, Lookup)>> = BTreeMap::new();
    let mut ordinary: Vec<Lookup> = Vec::new();
    for (tool, slot) in plan.iter().zip(&mut slots) {
        let locked = find_tool(ctx.tools, &tool.id);
        if let Some(previous) = locked
            && is_left_out(only, &tool.id)
        {
            *slot = Some(Resolved {
                outcome: Outcome {
                    id: tool.id.clone(),
                    kind: OutcomeKind::Kept,
                },
                resolution: Some(keep(previous)),
            });
            continue;
        }
        let job = Lookup {
            tool,
            locked,
            slot,
        };
        if matching_pin(tool, locked).is_some() {
            ordinary.push(job);
            continue;
        }
        let (registry, name) = match tool.request.origin() {
            Origin::Npm(name) => (Registry::Npm, name),
            // An exact crate is locked as written, even when it was absent from the lock.
            Origin::Cargo(name) if tool.request.range == "latest" => (Registry::Crates, name),
            Origin::Pipx(name) => (Registry::PyPi, name),
            _ => {
                ordinary.push(job);
                continue;
            }
        };
        groups.entry(registry).or_default().push((name, job));
    }
    // Asking the HTTP client to share its runtime can reserve a DNS thread.
    // Never reserve one for local pins or for a pass that has no reads to overlap.
    let has_ordinary = !ordinary.is_empty();
    if !groups.is_empty()
        && (groups.len() > 1 || has_ordinary)
        && let Some(http) = ctx.http.for_parallel_lookups()
    {
        let on_caller = || {
            for job in ordinary {
                *job.slot = Some(resolve_one(ctx, job.tool, job.locked, &mut lists));
            }
        };
        run_groups(http, groups, on_caller, has_ordinary);
    }
    let mut results: Vec<Resolved> = Vec::with_capacity(plan.len());
    for (tool, slot) in plan.iter().zip(slots) {
        match slot {
            Some(answer) => results.push(answer),
            // Serial clients and refused starts both leave their slots untouched.
            // No completed or failed request is repeated.
            None => results.push(resolve_one(
                ctx,
                tool,
                find_tool(ctx.tools, &tool.id),
                &mut lists,
            )),
        }
    }
    return results;
}
