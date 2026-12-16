//! What:
//! The figures one pass over the host build base's trees found,
//! and the summary line they make.
//! Why:
//! A tree that was only partly removed is neither removed nor skipped,
//! and the counts are what a person reads instead of the pass itself,
//! so they are written and tested in one place apart from the pass that fills them.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! export type TreeTally = { judged: number; given: number; removed: number; bytes: number; partly: number; partlyBytes: number; kept: number; keptByCause: [KeepCause, number][]; skipped: number; goneLeadWithRelative: number };
//! export const line = (tally: TreeTally, verb: string): string => ...
//! ```

/// The cause of one kept tree.
use super::KeepCause;
/// The figures a summary line shows in gibibytes.
use crate::lean_run_report::gib;

/// What:
/// `pub struct TreeTally` is what a pass over the trees found,
/// by count,
/// so the summary line is written and tested in one place.
/// Why:
/// A tree that was only partly removed is neither removed nor skipped,
/// and a summary that counted it as either would say something untrue about it.
#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct TreeTally {
    /// Trees the pass judged.
    pub judged: usize,
    /// Trees it was given.
    pub given: usize,
    /// Trees removed whole.
    pub removed: usize,
    /// Disk bytes they freed.
    pub bytes: u64,
    /// Trees of which part stayed.
    pub partly: usize,
    /// Disk bytes their partial removals freed.
    pub partly_bytes: u64,
    /// Trees kept.
    pub kept: usize,
    /// How many of them were kept under each kind of reason,
    /// in the order `KEEP_CAUSES` names them.
    pub kept_by_cause: Vec<(KeepCause, usize)>,
    /// Trees skipped for a reason other than the deadline.
    pub skipped: usize,
    /// Trees judged on a gone absolute lead while their files also listed relative prerequisites,
    /// whether removed,
    /// would be removed,
    /// or kept inside the seven-day period.
    pub gone_lead_with_relative: usize,
}

/// What:
/// `pub fn line(&self, verb: &str) -> String` is the idle-trees summary line.
/// Why:
/// It says how far the pass got out of what it was given,
/// and it counts a partly removed tree as partly removed.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const line = (tally: TreeTally, verb: string): string => `idle trees: ${tally.judged} of ${tally.given} trees judged; ${verb} ${tally.removed} (${gib(tally.bytes)} by disk blocks); partly removed ${tally.partly} (${gib(tally.partlyBytes)} by disk blocks freed, what stayed is named); kept ${tally.kept}; skipped ${tally.skipped}`;
/// ```
impl TreeTally {
    /// The summary line,
    /// with the verb the run earns (`removed` or `would remove`).
    pub fn line(
        &self,
        verb: &str,
    ) -> String {
        return format!(
            "idle trees: {} of {} trees judged; {verb} {} ({} by disk blocks); partly removed {} ({} by disk blocks freed, what stayed is named); kept {}; skipped {}",
            self.judged,
            self.given,
            self.removed,
            gib(self.bytes),
            self.partly,
            gib(self.partly_bytes),
            self.kept,
            self.skipped
        );
    }
}
