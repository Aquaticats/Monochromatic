//! What:
//! The lines a pass on pause processes ends with,
//! and the line of one process ended.
//! Why:
//! A person reads how many went,
//! how many stayed and for which reason,
//! without a line for each kept one.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! export function summaryLines(tally: Tally, dryRun: boolean): string[]
//! ```

/// The judged group and one member of it.
use super::judgement::{
    Group,
    Member,
};
/// What:
///     `BTreeMap` is a map that keeps its keys sorted.
/// Why:
///     The reasons print in one order in every run.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: a `Map`, sorted before printing.
/// ```
use std::collections::BTreeMap;

/// What one pass did.
#[derive(Debug, Default)]
pub(super) struct Tally {
    /// The processes ended,
    /// or in a dry run the ones that would be.
    ended: usize,
    /// The namespace groups they were in.
    kept: BTreeMap<&'static str, usize>,
    /// Whether the deadline stopped the pass.
    pub(super) cut: bool,
}

/// What:
///     `impl Tally` gives the type its methods.
/// Why:
///     The pass adds as it goes.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class Tally { end(n: number): void; keep(reason: string, n: number): void }
/// ```
impl Tally {
    /// Counts processes ended.
    pub(super) fn end(
        &mut self,
        processes: usize,
    ) {
        self.ended += processes;
    }

    /// Counts processes kept for one reason.
    pub(super) fn keep(
        &mut self,
        reason: &'static str,
        processes: usize,
    ) {
        // What: `entry(..).or_insert(0)` is the count of this reason, made as zero when absent; `*` writes through it.
        // Why: one number for each reason.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // kept.set(reason, (kept.get(reason) ?? 0) + processes)
        // ```
        *self.kept.entry(reason).or_insert(0) += processes;
    }
}

/// What:
///     `fn proof_line(..) -> String` is the line of one process ended or to be ended,
///     with what it was judged on.
/// Why:
///     Every removal of a run has a line with its proof.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const proofLine = (verb: string, member: Member, group: Group): string => ...
/// ```
pub(super) fn proof_line(
    verb: &str,
    member: &Member,
    group: &Group,
) -> String {
    // The age of a folder's own pause process may not have been read: it was not asked.
    let age: String = match member.age_seconds {
        Some(seconds) => seconds.to_string(),
        None => String::from("an unknown number of"),
    };
    return format!(
        "{verb} pause process {}: {age} s old, in {}, which holds only pause processes, and no pause.pid that was found names any of them",
        member.pid,
        group.namespaces.join(" and ")
    );
}

/// What:
///     `fn summary_lines(..) -> Vec<String>` is the end of a pass.
/// Why:
///     A pass that ended nothing still says what it kept.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function summaryLines(tally: Tally, dryRun: boolean): string[]
/// ```
pub(super) fn summary_lines(
    tally: &Tally,
    dry_run: bool,
) -> Vec<String> {
    let verb: &str = if dry_run { "would end" } else { "ended" };
    // What: `values().sum()` adds every count.
    // Why: the total kept.
    let kept: usize = tally.kept.values().sum();
    let mut lines: Vec<String> = vec![format!(
        "podman pause processes: {verb} {}; kept {kept}",
        tally.ended
    )];
    if !tally.kept.is_empty() {
        let mut reasons: Vec<String> = Vec::new();
        // What: `(reason, count)` takes each pair of the map.
        // Why: each prints as one part of the line.
        for (reason, count) in &tally.kept {
            reasons.push(format!("{count} {reason}"));
        }
        lines.push(format!("  kept by reason: {}", reasons.join("; ")));
    }
    if tally.cut {
        lines.push(String::from(
            "  the run's deadline passed while ending pause processes; what was not reached waits for the next run",
        ));
    }
    return lines;
}
