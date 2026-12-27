//! What:
//!     Prints the report for a person as plain text or for a program as JSON lines.
//! Why:
//!     Plain text keeps each place short enough to read,
//!     JSON lines keep the whole texts,
//!     and both print the summary first and the same groups in the same order.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // reportFormat.ts
//! // writeReport(output, places, groups, dismissed, unmatched, json): void
//! ```

/// Import the JSON serializer for the report records.
/// What:
///     `Serialize` is the trait behind the derive that writes struct fields as JSON members;
///     its sibling `Deserialize` reads JSON into a Rust type.
/// Why:
///     Each JSON line is one compact object with the summary or one group and its whole places.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: JSON.stringify(record).
/// ```
use serde::Serialize;
/// Import the set that counts distinct files and the map that remembers printed texts.
/// What:
///     `BTreeSet` keeps unique values in sorted order and `BTreeMap` keeps a value for each key;
///     their siblings `HashSet` and `HashMap` keep no order.
/// Why:
///     A file with several places in the report must count once in the first line,
///     and a text that stands in several files is printed once.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: new Set<string>() and new Map<string, number>().
/// ```
use std::collections::{
    BTreeMap,
    BTreeSet,
};
/// Import the writer trait so tests can pass a memory buffer.
/// What:
///     `Write` is the trait of anything that accepts bytes and reports write failures;
///     its sibling `BufWriter` adds a buffer around another writer.
/// Why:
///     The report entry point writes to standard output or to a test buffer through the same code.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: NodeJS.WritableStream.
/// ```
use std::io::Write;

/// Import the summary line helpers shared with the other commands.
/// What:
///     `write_summary_line` writes one line with a write-failure message,
///     and `flush_summary` flushes buffered bytes;
///     their sibling `report_places` owns the command.
/// Why:
///     The report uses the same standard-output failure wording as the other commands.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { flushSummary, writeSummaryLine } from './commandOutput.ts';
/// ```
use crate::command_output::{
    flush_summary,
    write_summary_line,
};
/// Import the shared record types.
/// What:
///     `ReportPlace` holds one current place and `ReportGroup` one connected group;
///     their sibling `ScoredPair` is one edge of a group.
/// Why:
///     Formatting reads the places and groups produced by the earlier report steps.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { ReportGroup, ReportPlace } from './reportModel.ts';
/// ```
use crate::report_model::{
    ReportGroup,
    ReportNotes,
    ReportPlace,
};
/// Import the ignore file name and readable text length.
/// What:
///     `IGNORE_FILE_NAME` names the dismissal file in the unmatched warning,
///     and `REPORT_PASSAGE_TEXT_CHARS` is the plain-text cut length;
///     their siblings are the threshold and identifier width.
/// Why:
///     Plain text prints the named cut length and names the file to clean.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { IGNORE_FILE_NAME, REPORT_PASSAGE_TEXT_CHARS } from './reportSettings.ts';
/// ```
use crate::report_settings::{
    IGNORE_FILE_NAME,
    REPORT_PASSAGE_TEXT_CHARS,
};

/// What:
///     The first JSON line with the counts and unmatched dismissal identifiers.
/// Why:
///     A program reading JSON lines gets the same summary facts the plain first line gives a person.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type SummaryRecord = { groups: number; passages: number; files: number; dismissed: number; unmatchedDismissals: string[]; passagesNotScored: number; pairsNotScored: number };
/// ```
#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct SummaryRecord<'notes> {
    /// How many groups the report prints after dismissals.
    groups: usize,
    /// How many places appear in those groups.
    passages: usize,
    /// How many distinct files hold those places.
    files: usize,
    /// How many found groups were dismissed and left out.
    dismissed: usize,
    /// Dismissal identifiers that matched no group in this report.
    unmatched_dismissals: &'notes [String],
    /// Places whose text `score` has not compared yet.
    passages_not_scored: usize,
    /// Pairs of texts that wait for the second model.
    pairs_not_scored: usize,
}

/// What:
///     One place inside a JSON group line with its whole text.
/// Why:
///     The JSON form keeps the complete text so a program can compare or act on it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type JsonPlace = { path: string; line: number; text: string };
/// ```
#[derive(Serialize)]
struct JsonPlace<'a> {
    /// Repository-relative path of the Markdown file.
    path: &'a str,
    /// Inclusive 1-based first source line of the place.
    line: usize,
    /// The whole place text with line breaks joined by single spaces.
    text: &'a str,
}

/// What:
///     One JSON group line with its identifier,
///     score and whole places.
/// Why:
///     The identifier is what a person copies into the dismissal file.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type GroupRecord = { id: string; score: number; passages: JsonPlace[] };
/// ```
#[derive(Serialize)]
struct GroupRecord<'a> {
    /// Twelve lowercase hexadecimal digits of the group identifier.
    id: &'a str,
    /// The highest pair score inside the group.
    score: f64,
    /// Places of the group in path and line order.
    passages: Vec<JsonPlace<'a>>,
}

/// What:
///     Writes the summary,
///     unmatched dismissals and visible groups in the chosen format.
/// Why:
///     Both output forms share the same counts,
///     group order and dismissal handling,
///     and differ only in readable cuts versus whole JSON texts.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function writeReport(output, places, groups, notes: ReportNotes, json, limit): void
/// ```
pub(crate) fn write_report<W: Write>(
    output: &mut W,
    places: &[ReportPlace],
    groups: &[ReportGroup],
    notes: &ReportNotes,
    json: bool,
    limit: usize,
) -> Result<(), String> {
    // `BTreeSet::new()` counts each file of the visible groups once.
    let mut files: BTreeSet<&str> = BTreeSet::new();
    // A place can stand in several groups, so a set counts it once.
    let mut shown_places: BTreeSet<usize> = BTreeSet::new();
    for group in groups {
        for place_index in group.places.iter() {
            files.insert(places[*place_index].path.as_str());
            shown_places.insert(*place_index);
        }
    }
    // `take` selects the highest groups allowed by `--limit`, or every group for `--all`.
    let printed_count: usize = groups.len().min(limit);
    let printed_groups = groups.iter().take(printed_count);
    let more: usize = groups.len().saturating_sub(printed_count);
    if json {
        let summary = SummaryRecord {
            groups: groups.len(),
            passages: shown_places.len(),
            files: files.len(),
            dismissed: notes.dismissed,
            unmatched_dismissals: notes.unmatched.as_slice(),
            passages_not_scored: notes.places_not_scored,
            pairs_not_scored: notes.pairs_not_scored,
        };
        let line: String = serde_json::to_string(&summary).map_err(|error| {
            return format!(
                "cannot encode the report summary as JSON: {error}; report this defect and run duplicate-prose report again"
            );
        })?;
        write_summary_line(output, "report", line.as_str())?;
        for group in printed_groups {
            // `Vec::with_capacity` reserves one JSON place per group member.
            let mut json_places: Vec<JsonPlace<'_>> = Vec::with_capacity(group.places.len());
            for place_index in group.places.iter() {
                let place: &ReportPlace = &places[*place_index];
                json_places.push(JsonPlace {
                    path: place.path.as_str(),
                    line: place.start_line,
                    text: place.text.as_str(),
                });
            }
            let record = GroupRecord {
                id: group.id.as_str(),
                score: group.score,
                passages: json_places,
            };
            let group_line: String = serde_json::to_string(&record).map_err(|error| {
                return format!(
                    "cannot encode group {} as JSON: {error}; report this defect and run duplicate-prose report again",
                    group.id
                );
            })?;
            write_summary_line(output, "report", group_line.as_str())?;
        }
        if more > 0 {
            let more_line: String =
                format!("{{\"moreGroups\":{more},\"showWith\":\"--all or --limit <n>\"}}");
            write_summary_line(output, "report", more_line.as_str())?;
        }
        return Ok(());
    }
    let summary_line: String = format!(
        "groups: {}, passages: {}, files: {}, dismissed: {}",
        groups.len(),
        shown_places.len(),
        files.len(),
        notes.dismissed
    );
    write_summary_line(output, "report", summary_line.as_str())?;
    if notes.places_not_scored > 0 || notes.pairs_not_scored > 0 {
        let waiting: String = format!(
            "not compared yet: passages: {}, pairs: {}; run duplicate-prose score to compare them",
            notes.places_not_scored, notes.pairs_not_scored
        );
        write_summary_line(output, "report", waiting.as_str())?;
    }
    for identifier in notes.unmatched.iter() {
        let warning: String = format!(
            "{IGNORE_FILE_NAME}: {identifier} matches no group; remove the line or correct the identifier to clean the file"
        );
        write_summary_line(output, "report", warning.as_str())?;
    }
    for group in printed_groups {
        let heading: String = format!("group {} score {:.4}", group.id, group.score);
        write_summary_line(output, "report", heading.as_str())?;
        // One sentence can stand in dozens of files, so its text is printed at its first place only.
        let mut first_place: BTreeMap<&str, usize> = BTreeMap::new();
        for place_index in group.places.iter() {
            let place: &ReportPlace = &places[*place_index];
            // `get` answers the place that showed this text already, or `None` for a new text.
            let shown: String = match first_place.get(place.text.as_str()) {
                Some(first) => {
                    let earlier: &ReportPlace = &places[*first];
                    format!("the same text as {}:{}", earlier.path, earlier.start_line)
                }
                None => {
                    first_place.insert(place.text.as_str(), *place_index);
                    shorten_place_text(place.text.as_str())
                }
            };
            let line: String = format!("  {}:{}: {shown}", place.path, place.start_line);
            write_summary_line(output, "report", line.as_str())?;
        }
    }
    if more > 0 {
        let more_line: String = format!(
            "more groups: {more}; run with --all to print every group or --limit <n> to raise the limit"
        );
        write_summary_line(output, "report", more_line.as_str())?;
    }
    return Ok(());
}

/// What:
///     Cuts one place text to the readable length without splitting a character.
/// Why:
///     Plain text lines stay short enough to read,
///     and a multi-byte character at the cut must stay whole.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function shortenPlaceText(text: string): string {
///   const chars = [...text]; return chars.length > 300 ? chars.slice(0, 300).join('') + '...' : text;
/// }
/// ```
pub(crate) fn shorten_place_text(text: &str) -> String {
    // `chars()` walks whole Unicode characters instead of bytes.
    let mut chars = text.chars();
    // `take` collects at most the named readable length of whole characters.
    let mut shortened: String = chars.by_ref().take(REPORT_PASSAGE_TEXT_CHARS).collect();
    if chars.next().is_some() {
        shortened.push_str("...");
    }
    return shortened;
}

/// What:
///     Flushes the report writer before the command ends.
/// Why:
///     A closed pipe or full disk must report its failure before the command reports success.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function flushReport(output): void { flushSummary(output, 'report'); }
/// ```
pub(crate) fn flush_report<W: Write>(output: &mut W) -> Result<(), String> {
    return flush_summary(output, "report");
}
