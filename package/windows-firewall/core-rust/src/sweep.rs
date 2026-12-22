//! A full reconcile:
//! walk every watch root,
//! diff against the firewall,
//! plan.
//!
//! Shared by `wfwc sync` and by the service's periodic sweep,
//! so the two can never disagree about what the desired state is.

/// What:
///     `use std::collections::BTreeSet;` imports `BTreeSet` from Rust's standard collection types,
///     kept in the standard library rather than a package.
/// Why:
///     This file needs `BTreeSet` for its job:
///     A full reconcile:
///     walk every watch root,
///     diff against the firewall,
///     plan.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: `Map`, `Set`, `Array` and their iterators.
/// ```
use std::collections::BTreeSet;
/// What:
///     `use std::path::{ Path, PathBuf, };` imports `Path`,
///     `PathBuf` from Rust's standard filesystem path module.
/// Why:
///     This file needs `Path`,
///     `PathBuf` for its job:
///     A full reconcile:
///     walk every watch root,
///     diff against the firewall,
///     plan.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import path from 'node:path';
/// ```
use std::path::{
    Path,
    PathBuf,
};

/// What:
///     `use crate::backend::FirewallBackend;` imports `FirewallBackend` from the sibling module `crate::backend::FirewallBackend` inside this crate.
/// Why:
///     This file needs `FirewallBackend` for its job:
///     A full reconcile:
///     walk every watch root,
///     diff against the firewall,
///     plan.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { FirewallBackend } from './backend';
/// ```
use crate::backend::FirewallBackend;
/// What:
///     `use crate::config::WatchConfig;` imports `WatchConfig` from the sibling module `crate::config::WatchConfig` inside this crate.
/// Why:
///     This file needs `WatchConfig` for its job:
///     A full reconcile:
///     walk every watch root,
///     diff against the firewall,
///     plan.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { WatchConfig } from './config';
/// ```
use crate::config::WatchConfig;
/// What:
///     `use crate::error::Result;` imports `Result` from the sibling module `crate::error::Result` inside this crate.
/// Why:
///     This file needs `Result` for its job:
///     A full reconcile:
///     walk every watch root,
///     diff against the firewall,
///     plan.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Result } from './error';
/// ```
use crate::error::Result;
/// What:
///     `use crate::plan::Plan;` imports `Plan` from the sibling module `crate::plan::Plan` inside this crate.
/// Why:
///     This file needs `Plan` for its job:
///     A full reconcile:
///     walk every watch root,
///     diff against the firewall,
///     plan.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Plan } from './plan';
/// ```
use crate::plan::Plan;
/// What:
///     `use crate::reconcile::{ orphaned_watch_rules, reconcile, };` imports `orphaned_watch_rules`,
///     `reconcile` from the sibling module `crate::reconcile` inside this crate.
/// Why:
///     This file needs `orphaned_watch_rules`,
///     `reconcile` for its job:
///     A full reconcile:
///     walk every watch root,
///     diff against the firewall,
///     plan.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { orphaned_watch_rules, reconcile } from './reconcile';
/// ```
use crate::reconcile::{
    orphaned_watch_rules,
    reconcile,
};
/// What:
///     `use crate::scan::{ FoundExe, LinkNote, WalkOpts, walk, };` imports `FoundExe`,
///     `LinkNote`,
///     `WalkOpts`,
///     `walk` from the sibling module `crate::scan` inside this crate.
/// Why:
///     This file needs `FoundExe`,
///     `LinkNote`,
///     `WalkOpts`,
///     `walk` for its job:
///     A full reconcile:
///     walk every watch root,
///     diff against the firewall,
///     plan.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { FoundExe, LinkNote, WalkOpts, walk } from './scan';
/// ```
use crate::scan::{
    FoundExe,
    LinkNote,
    WalkOpts,
    walk,
};

/// What a sweep found and what it proposes.
#[derive(Debug, Default)]
pub struct SweepReport {
    /// What:
    ///     `plan: Plan` holds plan as a `Plan` value from this crate's model (its raw siblings would be a `bool`,
    ///     `String` or integer).
    /// Why:
    ///     It records plan for `SweepReport`;
    ///     `Plan` is used because it names the domain choice the rest of the engine matches on instead of passing a raw value.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// Plan
    /// ```
    pub plan: Plan,
    /// Candidate executables discovered across **all** roots,
    /// deduplicated.
    ///
    /// Machine-wide,
    /// not per-watch.
    /// `wfwc block` once reported this as "covers N executable(s) under <the new root>",
    /// which was simply untrue whenever another watch existed — adding a 12-binary Firefox watch beside
    /// a 1-binary tool watch announced 13.
    pub discovered: usize,
    /// Everything found,
    /// so a caller can attribute files to a particular watch
    /// via [`crate::own::Resolver`] rather than guessing from the total.
    pub files: Vec<FoundExe>,
    /// Roots that could not be read at all — typically a removable or network path that is offline,
    /// or a directory that has been deleted.
    pub unreachable_roots: Vec<PathBuf>,
    /// Junctions and symlinks met along the way,
    /// followed or refused.
    pub links: Vec<LinkNote>,
    /// Extension matched but the PE header did not — a non-executable,
    /// or a file still being written.
    pub not_executable: Vec<PathBuf>,
    /// What:
    ///     `errors: Vec<(PathBuf, String)>` holds errors as a growable owned list `Vec<(PathBuf, String)>` of a `(PathBuf, String)` value (its siblings are a borrowed `&[T]` slice and a fixed-size `[T; N]` array).
    /// Why:
    ///     It records errors for `SweepReport`;
    ///     `Vec<(PathBuf, String)>` is used because the list grows while the program runs and this value owns its elements;
    ///     it carries the `(PathBuf, String)` data this code needs.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// (PathBuf, String)[]
    /// ```
    pub errors: Vec<(PathBuf, String)>,
}

/// Walk,
/// diff,
/// and produce a plan.
/// Reads the firewall;
/// changes nothing.
pub fn sweep(
    firewall: &dyn FirewallBackend,
    every: &WatchConfig,
) -> Result<SweepReport> {
    // A switched-off folder rule counts as absent: its rules are removed and files fall to any outer folder.
    let active = WatchConfig {
        version: every.version,
        watches: every
            .watches
            .iter()
            .filter(|w| return w.enabled)
            .cloned()
            .collect(),
    };
    let cfg = &active;
    let mut report = SweepReport::default();

    // A set, because nested watches mean the same file is found more than once —
    // walking `C:\Program Files` and `C:\Program Files\Adobe` both turn up
    // Adobe's binaries. Ownership resolution decides which watch gets them; this
    // just avoids handing the reconciler duplicates. BTreeSet also keeps the
    // order stable, which keeps plans diffable between runs.
    let mut found: BTreeSet<FoundExe> = BTreeSet::new();

    for watch in &cfg.watches {
        let root = Path::new(&watch.root);

        // A root that is not currently there is reported, not fatal. Removable
        // and network paths go away routinely, and the right response is to leave
        // the existing rules alone until it comes back — deleting them because a
        // USB drive was unplugged would be actively wrong.
        if !root.exists() {
            report.unreachable_roots.push(root.to_path_buf());
            continue;
        }

        let opts = WalkOpts {
            ext: watch.ext.clone(),
            recursive: watch.recursive,
            max_depth: watch.max_depth,
            verify_pe: true,
        };

        let result = walk(root, &opts)?;
        report.links.extend(result.links);
        report.not_executable.extend(result.not_executable);
        report.errors.extend(result.errors);
        found.extend(result.files);
    }

    report.discovered = found.len();

    let current = firewall.list_rules()?;
    let files: Vec<FoundExe> = found.into_iter().collect();

    // Two passes. The first handles files that exist; the second collects rules
    // belonging to watches that are gone entirely — which the first cannot see,
    // because a deleted watch contributes no walk and therefore no desired state.
    let mut plan = reconcile(&cfg.watches, &files, &current)?;

    // Roots that are unreachable must not have their rules reconciled away: the
    // walk found nothing there, which is indistinguishable from "every executable
    // was deleted" unless it is handled explicitly.
    if !report.unreachable_roots.is_empty() {
        plan = retain_rules_under_unreachable_roots(plan, &report.unreachable_roots);
    }

    // Rules whose owning watch no longer exists at all. The pass above cannot
    // see these when the watch is gone from the config, because a deleted watch
    // contributes no walk and therefore no desired state to diff against.
    // `Plan::remove` deduplicates, so the overlap between the two passes is
    // counted once.
    for step in orphaned_watch_rules(&cfg.watches, &current).steps {
        if let crate::plan::Step::Remove {
            name,
            why,
        } = step
        {
            plan.remove(name, why);
        }
    }

    report.plan = plan;
    report.files = files;
    return Ok(report);
}

/// What:
///     `impl SweepReport` adds the inherent methods and constants of `SweepReport`.
/// Why:
///     It gives `SweepReport` the operations it needs for its job in this file:
///     A full reconcile:
///     walk every watch root,
///     diff against the firewall,
///     plan.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Methods on `SweepReport`
/// ```
impl SweepReport {
    /// How many discovered executables the given watch actually owns.
    ///
    /// Ownership,
    /// not containment:
    /// a file inside this watch's root but claimed by a nested watch belongs to the nested one,
    /// and counting it here would overstate what this watch covers.
    pub fn owned_by(
        &self,
        watches: &[crate::config::Watch],
        watch_id: &str,
    ) -> Result<usize> {
        let resolver = crate::own::Resolver::new(watches)?;
        return Ok(self
            .files
            .iter()
            .filter(|found| {
                return resolver
                    .owner(&found.logical)
                    .is_some_and(|owner| return owner.id == watch_id);
            })
            .count());
    }
}

/// Drop removal steps that target a program underneath a root that is currently unreachable.
///
/// Without this,
/// unplugging a USB drive would remove every rule covering it,
/// and plugging it back in would recreate them all — churning the firewall and,
/// worse,
/// leaving the drive's executables unfirewalled for however long it was away.
fn retain_rules_under_unreachable_roots(
    plan: Plan,
    unreachable: &[PathBuf],
) -> Plan {
    let folded: Vec<String> = unreachable
        .iter()
        .map(|p| return p.to_string_lossy().to_lowercase())
        .collect();

    let steps = plan
        .steps
        .into_iter()
        .filter(|step| match step {
            crate::plan::Step::Remove {
                why,
                ..
            } => {
                // The reason line carries the program path for the "no longer
                // covered" case, which is the only removal reason that an absent
                // root can produce spuriously.
                let lower = why.to_lowercase();
                return !folded
                    .iter()
                    .any(|root| return lower.contains(root.as_str()));
            }
            _ => return true,
        })
        .collect();

    return Plan {
        steps,
    };
}

/// What:
///     `mod tests;` declares the sidecar test module for this file.
/// Why:
///     It keeps tests in their own file and out of the shipped binary,
///     and the child module can reach private items in its parent.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // `sweep.test.ts` next to the source file; tests may import internal helpers.
/// ```
#[cfg(test)]
#[path = "sweep_tests.rs"]
mod tests;
