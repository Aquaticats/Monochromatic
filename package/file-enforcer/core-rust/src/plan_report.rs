//! What:
//!  Everything a run learned while planning,
//! and the entries for who writes and who reads each path.
//! Why:
//!  A path has one owner,
//! two writers must compose,
//! and a rule may not read what a later rule writes;
//! fresh and cached rule plans are entered and judged by the same code.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! type PlanReport = { owners: Map<string, string>; errors: Diagnostic[] }
//! ```

/// Imports `Diagnostic` from `crate::diagnostic`.
use crate::diagnostic::Diagnostic;
/// Imports `Rule` from `crate::rule`.
use crate::rule::Rule;
/// Imports `View` from `crate::view`.
use crate::view::View;
/// Imports `BTreeMap` from `std::collections`.
use std::collections::BTreeMap;

/// What:
///  Everything a run learned while planning.
///  `(String, String)` is a pair of owned text (TS:
/// `[string, string]`).
/// Why:
///  Drift detection,
/// publishing,
/// `explain` and `watch` all start from this one value.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type PlanReport = { view: View; owners: Map<string, string>; wholeFiles: Map<string, boolean>; removedDirectories: [string, string][]; warnings: Diagnostic[]; errors: Diagnostic[]; rules: [string, string][] };
/// ```
#[derive(Debug)]
pub struct PlanReport {
    /// The view,
    /// with the overlay of planned outputs and the record of reads.
    pub view: View,
    /// Path to the id of the last rule that planned it.
    pub owners: BTreeMap<String, String>,
    /// Path to whether its owning rule writes the whole file content.
    pub whole_files: BTreeMap<String, bool>,
    /// Directories rules want removed,
    /// with the rule id.
    pub removed_directories: Vec<(String, String)>,
    /// Warnings from rules.
    pub warnings: Vec<Diagnostic>,
    /// Failures from rules and from whole-run validation.
    pub errors: Vec<Diagnostic>,
    /// `(id, kind)` of every rule,
    /// in order.
    pub rules: Vec<(String, String)>,
}

/// What:
///  Record that the rule at `index` owns `path` and whether it writes the whole file.
/// Why:
///  `explain` and `outputs` read this one map,
/// and a later rule that owns the same path takes over the entry.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function recordOwner(report, rules, index, path): void { report.owners.set(path, rules[index].id()); report.wholeFiles.set(path, rules[index].wholeFile()); }
/// ```
pub(crate) fn record_owner(
    report: &mut PlanReport,
    rules: &[Box<dyn Rule>],
    index: usize,
    path: &str,
) {
    report
        .owners
        .insert(path.to_string(), rules[index].id().to_string());
    report
        .whole_files
        .insert(path.to_string(), rules[index].whole_file());
}

/// What:
///  Record one written path,
/// rejecting a second non-composing writer.
/// Why:
///  Fresh and cached rules must enforce the same ownership and conflict rules.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function recordWriter(report, rules, writers, index, path): void
/// ```
pub(crate) fn record_writer(
    report: &mut PlanReport,
    rules: &[Box<dyn Rule>],
    writers: &mut BTreeMap<String, Vec<usize>>,
    index: usize,
    path: &str,
) {
    let earlier = writers.entry(path.to_string()).or_default();
    for previous in earlier.iter() {
        if *previous != index && !(rules[*previous].composes() && rules[index].composes()) {
            let message = format!(
                "the rules {} and {} both write {path}, and they do not compose on one file",
                rules[*previous].id(),
                rules[index].id()
            );
            report
                .errors
                .push(Diagnostic::new("output-conflict", &message).with_path(path));
        }
    }
    if !earlier.contains(&index) {
        earlier.push(index);
    }
    record_owner(report, rules, index, path);
}

/// What:
///  Report a rule that read a path a later rule writes,
/// unless the reader writes that path itself or both rules compose.
/// Why:
///  Config order is execution order;
/// reading an output that is only planned later would see stale content.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function checkReadOrder(report: PlanReport, rules: Rule[], writers: Map<string, number[]>): void
/// ```
pub(crate) fn check_read_order(
    report: &mut PlanReport,
    rules: &[Box<dyn Rule>],
    writers: &BTreeMap<String, Vec<usize>>,
) {
    let mut reported: Vec<String> = Vec::new();
    for (reader, path) in report.view.accesses() {
        let Some(path_writers) = writers.get(path) else {
            continue;
        };
        if path_writers.contains(reader) {
            continue;
        }
        for writer in path_writers {
            // Composing rules are stages of one pipeline over a shared file: a later stage transforms what the
            // earlier stage planned (or left unchanged), so an earlier composing reader sees no stale content.
            if rules[*reader].composes() && rules[*writer].composes() {
                continue;
            }
            if writer > reader {
                let message = format!(
                    "the rule {} reads {path}, which the later rule {} writes; move {} before {}",
                    rules[*reader].id(),
                    rules[*writer].id(),
                    rules[*writer].id(),
                    rules[*reader].id()
                );
                if !reported.contains(&message) {
                    reported.push(message.clone());
                }
            }
        }
    }
    for message in reported {
        report.errors.push(Diagnostic::new("rule-order", &message));
    }
}
