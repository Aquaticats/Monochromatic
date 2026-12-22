//! Desired state versus actual state,
//! expressed as a [`Plan`].
//!
//! This is the correctness backbone of the whole program.
//! Live filesystem events
//! are only a latency optimisation on top of it:
//! neither `notify` nor Node's
//! `fs.watch` reliably reports `ReadDirectoryChangesW` buffer overflow,
//! so events alone can never be a sound basis for "a rule exists if and only if the
//! executable exists".
//! A periodic full reconcile is what makes that invariant
//! true,
//! and it also covers service downtime,
//! offline network paths,
//! and watch roots that did not exist yet.
//!
//! Everything here is pure:
//! it takes the current rule list and a walk result and
//! returns a plan.
//! Nothing is applied,
//! nothing touches COM.

use std::collections::{
    HashMap,
    HashSet,
};
use std::path::{
    Path,
    PathBuf,
};

use crate::compose::{
    RuleSpec,
    build,
};
use crate::config::Watch;
use crate::error::Result;
use crate::identity::{
    Classification,
    classify,
};
use crate::model::{
    Origin,
    Rule,
};
use crate::own::Resolver;
use crate::plan::Plan;
use crate::scan::FoundExe;

/// Build the plan that moves the firewall from `current` to what `watches`
/// describe over `found`.
///
/// `found` is the union of every watch's walk.
/// Ownership is resolved per file by
/// [`Resolver`],
/// so a file discovered while walking an outer watch but owned by a
/// nested one is attributed to the nested watch — which is the entire point.
pub fn reconcile(
    watches: &[Watch],
    found: &[FoundExe],
    current: &[Rule],
) -> Result<Plan> {
    let resolver = Resolver::new(watches)?;
    let mut plan = Plan::new();

    // Desired: for every discovered file, the rules its owning watch implies.
    // Keyed by (lowercased path, direction) so it can be compared against what
    // already exists without caring about path casing.
    let mut desired: HashMap<(String, crate::model::Direction), (&Watch, PathBuf)> = HashMap::new();

    for file in found {
        // Ownership is judged on the LOGICAL path — the one under the watch
        // root. Using the resolved path here would mean a followed junction
        // escaped its own watch, because the target lives elsewhere.
        let Some(watch) = resolver.owner(&file.logical) else {
            // No watch claims it. Any existing wfwc rule for it is stale and
            // will be removed by the sweep below.
            continue;
        };
        for dir in &watch.directions {
            // The rule, however, must name the REAL path. Windows Filtering
            // Platform resolves a program to its canonical path before matching,
            // so a rule naming a junction path is accepted and never fires.
            desired.insert(
                (file.real.to_string_lossy().to_lowercase(), *dir),
                (watch, file.real.clone()),
            );
        }
    }

    // Actual: every watch-derived rule wfwc currently has.
    let mut seen: HashSet<(String, crate::model::Direction)> = HashSet::new();

    for rule in current {
        let Classification::Managed(ident) = classify(rule) else {
            // Foreign rules and orphans are never touched by a sweep. Orphans are
            // `wfwc rule prune`'s business, explicitly and separately.
            continue;
        };
        // Manual rules are the user's, not the reconciler's.
        let Origin::Watch {
            w: owning_watch,
        } = &ident.meta.origin
        else {
            continue;
        };

        let Some(program) = rule.program.as_deref() else {
            plan.remove(
                &rule.name,
                "watch-derived rule with no program path — cannot be reconciled",
            );
            continue;
        };
        let key = (program.to_lowercase(), rule.direction);

        match desired.get(&key) {
            None => {
                // The executable is gone, or no longer claimed by any watch —
                // which also covers the case where a nested watch was added and
                // took ownership away from this rule's watch.
                plan.remove(
                    &rule.name,
                    format!("{program} is no longer covered by any watch"),
                );
            }
            Some((watch, _)) if watch.id != *owning_watch => {
                // Ownership moved between watches. The rule must be reissued
                // under the new owner so the back-pointer in its description
                // stays truthful.
                plan.remove(
                    &rule.name,
                    format!("ownership moved to watch {}", watch.display()),
                );
            }
            Some((watch, _)) if drifted(rule, watch) => {
                // Someone edited the rule in wf.msc, or the watch's policy
                // changed. Either way the rule no longer says what the watch
                // means, so replace it.
                plan.remove(&rule.name, "rule no longer matches its watch's policy");
            }
            Some(_) => {
                // Correct and current. Mark it so the add pass skips it.
                seen.insert(key);
            }
        }
    }

    // Add whatever is missing. Sorted for a stable, diffable plan.
    let mut missing: Vec<_> = desired
        .iter()
        .filter(|(key, _)| return !seen.contains(*key))
        .collect();
    missing.sort_by(|a, b| return (&a.0.0, a.0.1.token()).cmp(&(&b.0.0, b.0.1.token())));

    for ((_, dir), (watch, path)) in missing {
        let spec = RuleSpec {
            program: path.to_string_lossy().to_string(),
            direction: *dir,
            action: watch.action,
            profiles: watch.profiles,
            origin: Origin::Watch {
                w: watch.id.clone(),
            },
            label: None,
        };
        plan.add(
            build(&spec)?,
            format!("covered by watch {}", watch.display()),
        );
    }

    return Ok(plan);
}

/// Has a rule stopped matching what its watch says it should be?
///
/// Compares only the properties a watch actually determines.
/// `enabled` is included deliberately:
/// a user disabling a wfwc rule in `wf.msc` is drift,
/// and leaving it disabled would mean a watch that silently does nothing.
fn drifted(
    rule: &Rule,
    watch: &Watch,
) -> bool {
    return rule.action != watch.action || rule.profiles != watch.profiles || !rule.enabled;
}

/// Every wfwc rule belonging to a watch that no longer exists.
///
/// Run when a watch is removed,
/// and as part of a full sweep,
/// so deleting a watch
/// takes its rules with it even if the sweep finds no files at all — a watch root
/// that has been deleted from disk still has rules to clean up.
pub fn orphaned_watch_rules(
    watches: &[Watch],
    current: &[Rule],
) -> Plan {
    let live: HashSet<&str> = watches.iter().map(|w| return w.id.as_str()).collect();
    let mut plan = Plan::new();

    for rule in current {
        if let Classification::Managed(ident) = classify(rule)
            && let Origin::Watch {
                w,
            } = &ident.meta.origin
            && !live.contains(w.as_str())
        {
            plan.remove(&rule.name, format!("watch {w} no longer exists"));
        }
    }
    return plan;
}

/// Rules belonging to one specific watch.
/// Used by `watch remove`.
pub fn rules_for_watch(
    watch_id: &str,
    current: &[Rule],
) -> Plan {
    let mut plan = Plan::new();
    for rule in current {
        if let Classification::Managed(ident) = classify(rule)
            && let Origin::Watch {
                w,
            } = &ident.meta.origin
            && w == watch_id
        {
            plan.remove(&rule.name, format!("removing watch {watch_id}"));
        }
    }
    return plan;
}

/// Why a given path is or is not covered — the data behind `wfwc explain`.
pub struct Explanation<'a> {
    pub path: PathBuf,
    pub owner: Option<&'a Watch>,
    /// Watches whose root contains the path but which did not claim it,
    /// with the reason.
    /// This is what makes a precedence system debuggable.
    pub rejected: Vec<(&'a Watch, String)>,
}

pub fn explain<'a>(
    watches: &'a [Watch],
    path: &Path,
) -> Result<Explanation<'a>> {
    let resolver = Resolver::new(watches)?;
    let owner = resolver.owner(path);

    let folded = path.to_string_lossy().to_lowercase();
    let mut rejected = Vec::new();

    for watch in resolver.watches_deepest_first() {
        if owner.is_some_and(|o| return o.id == watch.id) {
            continue;
        }
        let root = watch.root.to_lowercase();
        if !folded.starts_with(&root) {
            continue;
        }
        // The path is inside this watch's root but it did not win. Work out which
        // condition it failed, so the message is specific.
        let single = std::slice::from_ref(watch);
        let solo = Resolver::new(single)?;
        let reason = if solo.owner(path).is_some() {
            match owner {
                Some(o) => format!("a deeper watch takes precedence: {}", o.display()),
                None => "not claimed".to_string(),
            }
        } else if !crate::scan::matches_ext(path, &watch.ext) {
            format!("extension not in {:?}", watch.ext)
        } else if !watch.exclude.is_empty() {
            format!("excluded by one of {:?}", watch.exclude)
        } else if !watch.recursive {
            "watch is not recursive and the file is not a direct child".to_string()
        } else {
            "beyond the watch's --max-depth".to_string()
        };
        rejected.push((watch, reason));
    }

    return Ok(Explanation {
        path: path.to_path_buf(),
        owner,
        rejected,
    });
}

#[cfg(test)]
#[path = "reconcile_tests.rs"]
mod tests;
