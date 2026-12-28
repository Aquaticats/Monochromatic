//! What:
//! The report lines one units pass prints from its counts.
//! Why:
//! It sits in a file of its own so `lean_units_pass.rs` stays under the code-line limit,
//! while every line keeps its one place.

/// The age standing the pass report names.
use crate::lean_age_plan::AgeStanding;
/// The unread process table and its line.
use crate::lean_proc_scan::{
    UnreadTable,
    unread_table_line,
};
/// The size unit of the report.
use crate::lean_run_report::gib;
/// What one pass did.
use crate::lean_units_memory::UnitsPass;
/// The standing sentence of the age rule.
use crate::lean_units_memory::standing_text;

/// What:
/// `pub struct PassCounts` is the counts and notes one units pass reports.
/// Why:
/// The report function takes them as one value.
pub struct PassCounts {
    /// Whether the pass was a dry run.
    pub dry_run: bool,
    /// How many profile directories were given.
    pub profiles: usize,
    /// How many were judged.
    pub judged: usize,
    /// How many were unchanged in memory.
    pub remembered: usize,
    /// How many were read.
    pub read: usize,
    /// Units the older-compiler sweep removed.
    pub sweep_units: usize,
    /// Incremental directories the sweep removed.
    pub sweep_incremental: usize,
    /// Bytes the sweep freed.
    pub sweep_bytes: u64,
    /// Units the age rule removed.
    pub age_units: usize,
    /// Bytes the age rule freed.
    pub age_bytes: u64,
    /// Units kept because no reusing build reads a file of them.
    pub age_without_a_use_file: usize,
    /// Units this pass left unjudged.
    pub age_withheld: usize,
    /// The age rule's standing.
    pub standing: Option<AgeStanding>,
    /// Units the size caps removed.
    pub cap_units: usize,
    /// Incremental directories the size caps removed.
    pub cap_incremental: usize,
    /// Bytes the size caps freed.
    pub cap_bytes: u64,
    /// Profile directories retried because a build was running or queued.
    pub busy: usize,
    /// Directories whose process table was unread.
    pub unread: Vec<UnreadTable>,
    /// Notes the pass gathered.
    pub notes: Vec<String>,
}

/// What:
/// `pub fn pass_lines(counts: PassCounts) -> UnitsPass` builds the lines and counts of a finished pass.
/// Why:
/// One function renders the four summary lines and the bounded notes.
pub fn pass_lines(counts: PassCounts) -> UnitsPass {
    let verb: &str = if counts.dry_run {
        "would remove"
    } else {
        "removed"
    };
    let mut lines: Vec<String> = vec![
        format!(
            "older-compiler sweep: {} of {} profile directories read; {verb} {} units and {} incremental directories ({}); {} unchanged from memory",
            counts.judged,
            counts.profiles,
            counts.sweep_units,
            counts.sweep_incremental,
            gib(counts.sweep_bytes),
            counts.remembered
        ),
        format!(
            "age by access time: {verb} {} units ({}) in the shared build folder and checkout targets; {}; kept {} units that no reusing build reads a file of, and {} this pass left unjudged",
            counts.age_units,
            gib(counts.age_bytes),
            standing_text(counts.standing),
            counts.age_without_a_use_file,
            counts.age_withheld
        ),
        format!(
            "size caps: {verb} {} units and {} incremental directories ({})",
            counts.cap_units,
            counts.cap_incremental,
            gib(counts.cap_bytes)
        ),
        format!(
            "profile directories with a running or queued build, retried by the next run: {}",
            counts.busy
        ),
    ];
    lines.extend(unread_table_line(
        &counts.unread,
        "profile director(ies) keep what was due in them",
    ));
    lines.extend(
        crate::lean_run_report::unique_notes(counts.notes)
            .into_iter()
            .take(40),
    );
    return UnitsPass {
        lines,
        judged: counts.judged,
        read: counts.read,
        remembered: counts.remembered,
    };
}
