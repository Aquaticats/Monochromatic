//! What:
//!  Plan every rule against the virtual view and validate the whole run.
//! Why:
//!  Rules run in config order and each reads what earlier rules planned.
//! Every rule failure,
//! every pair of writers
//!  that cannot share a path,
//! and every rule that reads a later rule's output is collected before anything is published,
//! so a failing run writes nothing.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! function planRun(root: string, rules: Rule[]): PlanReport
//! ```

/// Imports `Diagnostic` from `crate::diagnostic`.
use crate::diagnostic::Diagnostic;
/// Imports how a path's writers and readers are entered in the report.
use crate::plan_report::{
    check_read_order,
    record_owner,
    record_writer,
};
/// Imports `Change`,
/// `Rule` from `crate::rule`.
use crate::rule::{
    Change,
    Rule,
};
/// Imports `View` from `crate::view`.
use crate::view::View;
/// Imports the watch cache records.
use crate::watch_cache::{
    CachedEffect,
    CachedRule,
    WatchCache,
};
/// Imports `BTreeMap` from `std::collections`.
use std::collections::BTreeMap;
/// Imports `Path` from `std::path`.
use std::path::Path;

/// Hands on `PlanReport`,
/// which every reader of a plan imports from here.
pub use crate::plan_report::PlanReport;

/// What:
///  The path a change is about.
/// Why:
///  Conflict checks key on paths.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function changePath(change: Change): string
/// ```
fn change_path(change: &Change) -> &str {
    match change {
        Change::Write {
            path,
            ..
        } => return path,
        Change::Remove {
            path,
        } => return path,
        Change::SetMode {
            path,
            ..
        } => return path,
        Change::RemoveDirectory {
            path,
        } => return path,
    }
}

/// What:
///  Run every rule's `plan` in order and validate the run as a whole.
/// Why:
///  The planning half of every command;
/// publishing happens only when `errors` is empty.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function planRun(root: string, rules: Rule[]): PlanReport
/// ```
pub fn plan_run(
    root: &Path,
    rules: &[Box<dyn Rule>],
) -> PlanReport {
    return plan_run_with_cache(root, rules, None);
}

/// What:
///  The path one cached effect changes.
/// Why:
///  Ownership and writer checks use it while replaying a cached rule.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function effectPath(effect: CachedEffect): string
/// ```
fn effect_path(effect: &CachedEffect) -> &str {
    match effect {
        CachedEffect::Write {
            path: written_path,
            ..
        } => return written_path,
        CachedEffect::Remove {
            path: removed_path,
        } => return removed_path,
        CachedEffect::SetMode {
            path: mode_path,
            ..
        } => return mode_path,
        CachedEffect::RemoveDirectory {
            path: directory_path,
        } => return directory_path,
    }
}

/// What:
///  Run every rule's `plan` in order,
/// reusing cached rule plans when a watch cache is given.
/// Why:
///  A watch round after one change replans only the rules whose dependencies changed,
/// while an uncached run plans every rule from its view's first snapshots.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function planRunWithCache(root: string, rules: Rule[], cache?: WatchCache): PlanReport
/// ```
pub(crate) fn plan_run_with_cache(
    root: &Path,
    rules: &[Box<dyn Rule>],
    watch_cache: Option<WatchCache>,
) -> PlanReport {
    let view = match watch_cache {
        Some(value) => View::new_cached(root, value),
        None => View::new(root),
    };
    let mut report = PlanReport {
        view,
        owners: BTreeMap::new(),
        whole_files: BTreeMap::new(),
        removed_directories: Vec::new(),
        warnings: Vec::new(),
        errors: Vec::new(),
        rules: Vec::new(),
    };
    if let Some(active_cache) = &mut report.view.cache {
        active_cache.prepare_rules(rules.len());
    }
    let mut writers: BTreeMap<String, Vec<usize>> = BTreeMap::new();
    for (index, rule) in rules.iter().enumerate() {
        report
            .rules
            .push((rule.id().to_string(), rule.kind().to_string()));
        if let Some(cached_rule) = report
            .view
            .take_valid_cached_rule(index, rule.id(), rule.kind())
        {
            for declared in &cached_rule.outputs {
                record_owner(&mut report, rules, index, declared);
            }
            for effect in &cached_rule.effects {
                let path = effect_path(effect).to_string();
                record_writer(&mut report, rules, &mut writers, index, &path);
                if let CachedEffect::RemoveDirectory {
                    path: directory,
                } = effect
                {
                    report
                        .removed_directories
                        .push((directory.clone(), rule.id().to_string()));
                }
            }
            report.warnings.extend(cached_rule.warnings.iter().cloned());
            report.errors.extend(cached_rule.errors.iter().cloned());
            report.view.replay_cached_rule_inputs(
                index,
                &cached_rule.accesses,
                &cached_rule.unsettled,
                &cached_rule.files,
                &cached_rule.dirs,
            );
            for effect in &cached_rule.effects {
                report.view.apply_cached_effect(effect);
            }
            report.view.put_cached_rule(index, cached_rule);
            continue;
        }
        report.view.begin_rule(index);
        let rule_plan = match rule.plan(&mut report.view) {
            Ok(rule_plan) => rule_plan,
            Err(error) => {
                report.view.clear_rule_record();
                report.errors.push(error.with_rule(rule.id()));
                continue;
            }
        };
        for warning in &rule_plan.warnings {
            report.warnings.push(warning.clone());
        }
        let mut scoped_errors: Vec<Diagnostic> = Vec::new();
        for error in &rule_plan.errors {
            scoped_errors.push(error.clone().with_rule(rule.id()));
        }
        report.errors.extend(scoped_errors.iter().cloned());
        for declared in &rule_plan.outputs {
            record_owner(&mut report, rules, index, declared);
        }
        let mut effects: Vec<CachedEffect> = Vec::new();
        let mut apply_failed = false;
        for change in &rule_plan.changes {
            let path = change_path(change).to_string();
            record_writer(&mut report, rules, &mut writers, index, &path);
            if let Change::RemoveDirectory {
                path: directory,
            } = change
            {
                report
                    .removed_directories
                    .push((directory.clone(), rule.id().to_string()));
            }
            if let Err(error) = report.view.apply(change) {
                report.errors.push(error.with_rule(rule.id()));
                apply_failed = true;
                continue;
            }
            match change {
                Change::Write {
                    path: written_path,
                    ..
                } => {
                    let Some(planned) = report.view.overlay().get(written_path).cloned() else {
                        apply_failed = true;
                        continue;
                    };
                    effects.push(CachedEffect::Write {
                        path: written_path.clone(),
                        planned,
                    });
                }
                Change::Remove {
                    path: removed_path,
                } => {
                    effects.push(CachedEffect::Remove {
                        path: removed_path.clone(),
                    });
                }
                Change::SetMode {
                    path: mode_path,
                    ..
                } => {
                    effects.push(CachedEffect::SetMode {
                        path: mode_path.clone(),
                        planned: report.view.overlay().get(mode_path).cloned(),
                    });
                }
                Change::RemoveDirectory {
                    path: directory_path,
                } => {
                    effects.push(CachedEffect::RemoveDirectory {
                        path: directory_path.clone(),
                    });
                }
            }
        }
        let rule_record = report.view.finish_rule_record();
        if apply_failed {
            continue;
        }
        if let Some(finished) = rule_record {
            report.view.put_cached_rule(
                index,
                CachedRule {
                    id: rule.id().to_string(),
                    kind: rule.kind().to_string(),
                    outputs: rule_plan.outputs.clone(),
                    effects,
                    warnings: rule_plan.warnings.clone(),
                    errors: scoped_errors,
                    files: finished.files,
                    dirs: finished.dirs,
                    overlay_reads: finished.overlay_reads,
                    overlay_lists: finished.overlay_lists,
                    unsettled: finished.unsettled.into_iter().collect(),
                    accesses: finished.accesses,
                },
            );
        }
    }
    check_read_order(&mut report, rules, &writers);
    return report;
}
