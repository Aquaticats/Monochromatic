//! What:
//!     The `report` command:
//!     it scans the passages as they are now,
//!     finds the pairs above the threshold in the stored scores,
//!     groups them,
//!     leaves out dismissed groups and prints the rest.
//! Why:
//!     This is the one library entry point behind `duplicate-prose report`,
//!     which never changes a file and only reports.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // report.ts
//! // reportPassages(output: Writable, from: number, json: boolean): void
//! ```

/// Import the set that looks up dismissed identifiers.
/// What:
///     `HashSet` keeps unique strings with no order;
///     its siblings `BTreeSet` keeps sorted order and `Vec` keeps duplicates.
/// Why:
///     Each found group asks whether its identifier was dismissed in the file.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: new Set<string>().
/// ```
use std::collections::HashSet;
/// Import the writer trait so the command writes to standard output or a test buffer.
/// What:
///     `Write` is the trait of anything that accepts bytes and reports write failures;
///     its sibling `BufWriter` adds a buffer around another writer.
/// Why:
///     Taking any writer lets tests call the library and inspect the printed report.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: NodeJS.WritableStream.
/// ```
use std::io::Write;

/// Import the report formatting helpers.
/// What:
///     `write_report` prints the summary and groups,
///     and `flush_report` flushes the writer;
///     their siblings are the scan and scoring steps.
/// Why:
///     The entry point keeps output shape in one module.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { flushReport, writeReport } from './reportFormat.ts';
/// ```
use crate::report_format::{
    flush_report,
    write_report,
};
/// Import the group builder.
/// What:
///     `build_groups` joins scored pairs into connected groups and orders them.
/// Why:
///     The report filters and prints the groups this step returns.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { buildGroups } from './reportGrouping.ts';
/// ```
use crate::report_grouping::build_groups;
/// Import the dismissal reader.
/// What:
///     `read_dismissals` reads and checks `duplicate-prose.ignore.txt` at the checkout root.
/// Why:
///     A bare dismissal or unreadable file must stop the report before it prints groups.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { readDismissals } from './reportIgnore.ts';
/// ```
use crate::report_ignore::read_dismissals;
/// Import what the report prints beside the groups.
/// What:
///     `ReportNotes` holds the dismissed groups,
///     stale dismissals and what has no score yet.
/// Why:
///     The printing step takes them as one value.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { ReportNotes } from './reportModel.ts';
/// ```
use crate::report_model::ReportNotes;
/// Import the current-passage scan.
/// What:
///     `scan_current_passages` reads the listed passages.
/// Why:
///     The report covers every listed passage as it is now.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { scanCurrentPassages } from './reportPassages.ts';
/// ```
use crate::report_passages::scan_current_passages;
/// Import the optional path filter and its group check.
/// What:
///     `build_path_selector` turns file or folder arguments into a filter,
///     and `group_matches_selector` says whether a group has a passage in it;
///     their siblings are the scan and scoring steps.
/// Why:
///     A person working on one package wants only groups touching its files or folders.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { buildPathSelector, groupMatchesSelector } from './reportPaths.ts';
/// ```
use crate::report_paths::{
    build_path_selector,
    group_matches_selector,
};
/// Import the step that finds the pairs in the stored scores.
/// What:
///     `stored_pairs` answers with a `StoredPairs`:
///     the pairs from the cut-off up and how much `score` has not compared yet.
/// Why:
///     The report costs no request and no search.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { storedPairs, type StoredPairs } from './reportScores.ts';
/// ```
use crate::report_scores::{
    StoredPairs,
    stored_pairs,
};
/// Import the named report text length and setting exports.
/// What:
///     `REPORT_THRESHOLD` is the default score cut-off;
///     its siblings are the folder bonus and text length.
/// Why:
///     The command's default and tests read the same named setting.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { REPORT_THRESHOLD } from './reportSettings.ts';
/// ```
use crate::report_settings::REPORT_THRESHOLD;

/// What:
///     Runs `duplicate-prose report`,
///     printing the summary and each visible group as plain text or JSON lines.
/// Why:
///     This is the one library entry point behind the command;
///     it never writes any file and succeeds however many groups it finds.
///     Passages without a score are counted in the output,
///     because other sessions edit documents all the time and the rest is still worth reading.
///
/// # Errors
///
/// Returns a message naming the file,
/// command or passage and what to do when the settings or the dismissals are wrong
/// or the database cannot be read.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function reportPassages(output: Writable, from: number, json: boolean): void
/// ```
pub fn report_passages<W: Write>(
    output: &mut W,
    from: f64,
    json: bool,
    all: bool,
    limit: Option<usize>,
    paths: &[String],
) -> Result<(), String> {
    if let Some(value) = limit
        && value == 0
    {
        return Err(
            "--limit must be at least 1; pass a positive group count or use --all, then run duplicate-prose report again"
                .to_string(),
        );
    }
    // `scan_current_passages` scans exactly the passages the other commands see.
    let current = scan_current_passages()?;
    // `build_path_selector` resolves optional file or folder arguments before the scores are read.
    let path_selector = build_path_selector(current.root.as_path(), paths)?;
    // `read_dismissals` checks the dismissal file before the scores are read.
    let dismissals: Vec<String> = read_dismissals(current.root.as_path())?;
    let found: StoredPairs = stored_pairs(&current, from)?;
    // `build_groups` joins qualifying pairs and orders the groups.
    let all_groups = build_groups(current.passages.as_slice(), found.pairs.as_slice());
    // `HashSet::new()` collects every found group identifier for the unmatched check.
    let mut found_ids: HashSet<String> = HashSet::new();
    for group in all_groups.iter() {
        found_ids.insert(group.id.clone());
    }
    // `HashSet::new()` holds the dismissed identifiers for fast filtering.
    let dismissed_ids: HashSet<&str> = dismissals.iter().map(String::as_str).collect();
    // `Vec::new()` keeps the visible groups in their sorted order.
    let mut visible = Vec::new();
    // `usize` counts selected groups left out because the file dismisses them.
    let mut dismissed_count: usize = 0;
    for group in all_groups {
        if let Some(selector) = path_selector.as_ref()
            && !group_matches_selector(selector, &group, current.passages.as_slice())
        {
            continue;
        }
        if dismissed_ids.contains(group.id.as_str()) {
            dismissed_count += 1;
            continue;
        }
        visible.push(group);
    }
    // `HashSet::new()` remembers which unmatched identifiers were already reported.
    let mut reported_unmatched: HashSet<&str> = HashSet::new();
    // `Vec::new()` keeps unmatched dismissal identifiers in file order.
    let mut unmatched: Vec<String> = Vec::new();
    for identifier in dismissals.iter() {
        if found_ids.contains(identifier) || found.check_pair_ids.contains(identifier) {
            continue;
        }
        if reported_unmatched.insert(identifier.as_str()) {
            unmatched.push(identifier.clone());
        }
    }
    let effective_limit: usize = if all {
        usize::MAX
    } else {
        limit.unwrap_or(crate::report_settings::DEFAULT_REPORT_LIMIT)
    };
    write_report(
        output,
        current.passages.as_slice(),
        visible.as_slice(),
        &ReportNotes {
            dismissed: dismissed_count,
            unmatched,
            passages_not_scored: found.passages_not_scored,
            pairs_not_scored: found.pairs_not_scored,
        },
        json,
        effective_limit,
    )?;
    return flush_report(output);
}

/// What:
///     The default threshold exported beside the command entry point.
/// Why:
///     The binary's option default and tests read the one named setting.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export const DEFAULT_REPORT_FROM = REPORT_THRESHOLD;
/// ```
pub const DEFAULT_REPORT_FROM: f64 = REPORT_THRESHOLD;
