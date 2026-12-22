//! A full reconcile:
//! walk every watch root,
//! diff against the firewall,
//! plan.
//!
//! Shared by `wfwc watch sync` and by the service's periodic sweep,
//! so the two
//! can never disagree about what the desired state is.

use std::collections::BTreeSet;
use std::path::{
    Path,
    PathBuf,
};

use crate::backend::FirewallBackend;
use crate::config::WatchConfig;
use crate::error::Result;
use crate::plan::Plan;
use crate::reconcile::{
    orphaned_watch_rules,
    reconcile,
};
use crate::scan::{
    FoundExe,
    LinkNote,
    WalkOpts,
    walk,
};

/// What a sweep found and what it proposes.
#[derive(Debug, Default)]
pub struct SweepReport {
    pub plan: Plan,
    /// Candidate executables discovered across **all** roots,
    /// deduplicated.
    ///
    /// Machine-wide,
    /// not per-watch.
    /// `wfwc watch add` once reported this as
    /// "covers N executable(s) under <the new root>",
    /// which was simply untrue
    /// whenever another watch existed — adding a 12-binary Firefox watch beside
    /// a 1-binary tool watch announced 13.
    pub discovered: usize,
    /// Everything found,
    /// so a caller can attribute files to a particular watch
    /// via [`crate::own::Resolver`] rather than guessing from the total.
    pub files: Vec<FoundExe>,
    /// Roots that could not be read at all — typically a removable or network
    /// path that is offline,
    /// or a directory that has been deleted.
    pub unreachable_roots: Vec<PathBuf>,
    /// Junctions and symlinks met along the way,
    /// followed or refused.
    pub links: Vec<LinkNote>,
    /// Extension matched but the PE header did not — a non-executable,
    /// or a file
    /// still being written.
    pub not_executable: Vec<PathBuf>,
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

impl SweepReport {
    /// How many discovered executables the given watch actually owns.
    ///
    /// Ownership,
    /// not containment:
    /// a file inside this watch's root but claimed by
    /// a nested watch belongs to the nested one,
    /// and counting it here would
    /// overstate what this watch covers.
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

/// Drop removal steps that target a program underneath a root that is currently
/// unreachable.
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

#[cfg(test)]
#[path = "sweep_tests.rs"]
mod tests;
