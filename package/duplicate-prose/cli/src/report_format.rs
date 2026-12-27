//! What:
//!     Prints the report for a person as plain text or for a program as JSON lines.
//! Why:
//!     Plain text keeps each place short enough to read and shows the repeated statement beside it,
//!     JSON lines keep the whole texts and chosen statements,
//!     and both print the summary first and the same groups in the same order.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // reportFormat.ts
//! // writeReport(output, places, details, groups, notes, statementHits, json, limit): void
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
/// Import the maps and sets that remember printed texts and group members.
/// What:
///     `BTreeMap` keeps a value for each key in sorted order,
///     `BTreeSet` keeps unique values in sorted order,
///     and `HashMap` and `HashSet` keep no order;
///     their sibling `Vec` keeps duplicates.
/// Why:
///     A file with several places counts once,
///     a text that stands in several files prints its statement once,
///     and each place's chosen statement is looked up by place index.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: new Map<string, number>(), new Set<string>() and new Map<number, StatementHit[]>().
/// ```
use std::collections::{
    BTreeMap,
    BTreeSet,
    HashMap,
    HashSet,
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
/// Import the statement hit record.
/// What:
///     `StatementHit` is one statement with its word count,
///     paragraph index and rerank score;
///     its sibling is the chosen statement the formatter prints.
/// Why:
///     Each place's line shows the statement of it that another place of the group repeats most clearly.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { StatementHit } from './placeResult.ts';
/// ```
use crate::place_result::StatementHit;
/// Import the shared record types.
/// What:
///     `PlaceDetail` holds headings and paragraph lines,
///     `ReportPlace` holds one current place and `ReportGroup` one connected group;
///     their sibling `ScoredPair` is one edge of a group.
/// Why:
///     Formatting reads the places and groups produced by the earlier report steps.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { PlaceDetail, ReportGroup, ReportPlace } from './reportModel.ts';
/// ```
use crate::report_model::{
    PlaceDetail,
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
/// Import the statement cutter for places whose pair is only an equal text.
/// What:
///     `statements_of_place` cuts one place text into statements with paragraph indices;
///     its sibling is the pair evaluator that returns scored statement hits.
/// Why:
///     Equal texts have no stored statement scores,
///     so the first statement of the place is shown as the repeated statement.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { statementsOfPlace } from './statements.ts';
/// ```
use crate::statements::statements_of_place;

/// What:
///     The selected statement and source line the report prints for one place in one group.
/// Why:
///     The text output names the paragraph line of the chosen statement,
///     and JSON carries the same statement and line.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type ChosenStatement = { text: string; line: number };
/// ```
struct ChosenStatement {
    /// The whole chosen statement text before plain-text shortening.
    text: String,
    /// The 1-based source line of the paragraph that holds the chosen statement.
    line: usize,
}

/// What:
///     Returns the innermost heading title of a place's title path.
/// Why:
///     The text report shows the heading that gives the place its context without its parent chain.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function innermostTitle(titles: string): string {
///   return titles.split(' > ').at(-1) ?? '(top)';
/// }
/// ```
fn innermost_title(titles: &str) -> &str {
    // `rsplit_once` splits at the last separator so the deepest heading stays.
    let Some((_outer, inner)) = titles.rsplit_once(" > ") else {
        return titles;
    };
    return inner;
}

/// What:
///     Finds the statement of one place that another place of its group repeats most clearly.
/// Why:
///     A group's each place must show one statement that the other places say again,
///     and a place with only equal-text partners still gets its first statement shown.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function chooseStatement(placeIndex, place, detail, members, statementHits): ChosenStatement {
///   const candidates = (statementHits.get(placeIndex) ?? []).filter(([partner]) => members.has(partner));
///   let best;
///   for (const [partner, hit] of candidates) if (!best || hit.score > best.hit.score) best = { partner, hit };
///   if (best) return { text: best.hit.text, line: detail.paragraphFirstLines[best.hit.paragraphIndex] ?? place.startLine };
///   const first = statementsOfPlace(place.text)[0];
///   if (first) return { text: first.text, line: detail.paragraphFirstLines[first.paragraphIndex] ?? place.startLine };
///   return { text: place.text, line: place.startLine };
/// }
/// ```
fn choose_statement(
    place_index: usize,
    place: &ReportPlace,
    detail: &PlaceDetail,
    members: &HashSet<usize>,
    statement_hits: &HashMap<usize, Vec<(usize, StatementHit)>>,
) -> ChosenStatement {
    // `best` keeps the partner and hit of the highest-scoring statement inside this group.
    let mut best: Option<(usize, &StatementHit)> = None;
    if let Some(candidates) = statement_hits.get(&place_index) {
        for (partner, hit) in candidates.iter() {
            if !members.contains(partner) {
                continue;
            }
            let better: bool = match best {
                Some((best_partner, best_hit)) => {
                    hit.score > best_hit.score
                        || (hit.score == best_hit.score && *partner < best_partner)
                }
                None => true,
            };
            if better {
                best = Some((*partner, hit));
            }
        }
    }
    if let Some((_partner, hit)) = best {
        let line: usize = detail
            .paragraph_first_lines
            .get(hit.paragraph_index)
            .copied()
            .unwrap_or(place.start_line);
        // `.clone()` copies the chosen statement text into the printed statement record.
        return ChosenStatement {
            text: hit.text.clone(),
            line,
        };
    }
    // `statements_of_place` cuts the place when no non-equal pair gave a scored statement hit.
    let statements = statements_of_place(place.text.as_str());
    if let Some(first) = statements.first() {
        let line: usize = detail
            .paragraph_first_lines
            .get(first.paragraph_index)
            .copied()
            .unwrap_or(place.start_line);
        // `.clone()` copies the first statement text into the printed statement record.
        return ChosenStatement {
            text: first.text.clone(),
            line,
        };
    }
    // A place without statements has no paragraph line to cut shorter, so its whole text is the fallback.
    return ChosenStatement {
        text: place.text.clone(),
        line: place.start_line,
    };
}

/// What:
///     The first JSON line with the counts and unmatched dismissal identifiers.
/// Why:
///     A program reading JSON lines gets the same summary facts the plain first line gives a person.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type SummaryRecord = { groups: number; places: number; files: number; dismissed: number; unmatchedDismissals: string[]; placesNotScored: number; pairsNotScored: number };
/// ```
#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct SummaryRecord<'notes> {
    /// How many groups the report prints after dismissals.
    groups: usize,
    /// How many places appear in those groups.
    places: usize,
    /// How many distinct files hold those places.
    files: usize,
    /// How many found groups were dismissed and left out.
    dismissed: usize,
    /// Dismissal identifiers that matched no group in this report.
    unmatched_dismissals: &'notes [String],
    /// Places whose answers of the three score steps are missing.
    places_not_scored: usize,
    /// Pairs whose answers of any of the three score steps are missing.
    pairs_not_scored: usize,
}

/// What:
///     One place inside a JSON group line with its chosen statement and whole text.
/// Why:
///     The JSON form keeps the complete place text and chosen statement so a program can act on them.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type JsonPlace = { path: string; line: number; titles: string; statement: string; text: string };
/// ```
#[derive(Serialize)]
struct JsonPlace<'a> {
    /// Repository-relative path of the Markdown file.
    path: &'a str,
    /// Inclusive 1-based source line of the paragraph the chosen statement stands in.
    line: usize,
    /// Heading titles from the outermost heading down to the place's heading.
    titles: &'a str,
    /// The whole statement of this place that another place in the group repeats most clearly.
    statement: String,
    /// The whole place text with its paragraphs joined by line breaks.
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
/// type GroupRecord = { id: string; score: number; places: JsonPlace[] };
/// ```
#[derive(Serialize)]
struct GroupRecord<'a> {
    /// Twelve lowercase hexadecimal digits of the group identifier.
    id: &'a str,
    /// The highest pair score inside the group.
    score: f64,
    /// Places of the group in path and line order.
    places: Vec<JsonPlace<'a>>,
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
/// function writeReport(output, places, details, groups, notes, statementHits, json, limit): void
/// ```
pub(crate) fn write_report<W: Write>(
    output: &mut W,
    places: &[ReportPlace],
    details: &[PlaceDetail],
    groups: &[ReportGroup],
    notes: &ReportNotes,
    statement_hits: &HashMap<usize, Vec<(usize, StatementHit)>>,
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
            places: shown_places.len(),
            files: files.len(),
            dismissed: notes.dismissed,
            unmatched_dismissals: notes.unmatched.as_slice(),
            places_not_scored: notes.places_not_scored,
            pairs_not_scored: notes.pairs_not_scored,
        };
        let line: String = match serde_json::to_string(&summary) {
            Ok(serialized) => serialized,
            Err(error) => {
                return Err(format!(
                    "cannot encode the report summary as JSON: {error}; report this defect and run duplicate-prose report again"
                ));
            }
        };
        write_summary_line(output, "report", line.as_str())?;
        for group in printed_groups {
            // `HashSet` holds this group's members so a place only chooses a partner in the same group.
            let members: HashSet<usize> = group.places.iter().copied().collect();
            // `Vec::with_capacity` reserves one JSON place per group member.
            let mut json_places: Vec<JsonPlace<'_>> = Vec::with_capacity(group.places.len());
            for place_index in group.places.iter() {
                let place: &ReportPlace = &places[*place_index];
                let detail: &PlaceDetail = &details[*place_index];
                let chosen: ChosenStatement =
                    choose_statement(*place_index, place, detail, &members, statement_hits);
                json_places.push(JsonPlace {
                    path: place.path.as_str(),
                    line: chosen.line,
                    titles: detail.titles.as_str(),
                    statement: chosen.text,
                    text: place.text.as_str(),
                });
            }
            let record = GroupRecord {
                id: group.id.as_str(),
                score: group.score,
                places: json_places,
            };
            let group_line: String = match serde_json::to_string(&record) {
                Ok(serialized) => serialized,
                Err(error) => {
                    return Err(format!(
                        "cannot encode group {} as JSON: {error}; report this defect and run duplicate-prose report again",
                        group.id
                    ));
                }
            };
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
        "groups: {}, places: {}, files: {}, dismissed: {}",
        groups.len(),
        shown_places.len(),
        files.len(),
        notes.dismissed
    );
    write_summary_line(output, "report", summary_line.as_str())?;
    if notes.places_not_scored > 0 || notes.pairs_not_scored > 0 {
        let waiting: String = format!(
            "not compared yet: places: {}, pairs: {}; run duplicate-prose score to compare them",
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
        // `HashSet` holds this group's members so a place only chooses a partner in the same group.
        let members: HashSet<usize> = group.places.iter().copied().collect();
        // One sentence can stand in dozens of files, so its statement is printed at its first place only.
        let mut first_place: BTreeMap<&str, (&str, usize)> = BTreeMap::new();
        for place_index in group.places.iter() {
            let place: &ReportPlace = &places[*place_index];
            let detail: &PlaceDetail = &details[*place_index];
            let chosen: ChosenStatement =
                choose_statement(*place_index, place, detail, &members, statement_hits);
            let heading_text: &str = innermost_title(detail.titles.as_str());
            let place_line: String = format!("  {}:{}: {heading_text}", place.path, chosen.line);
            write_summary_line(output, "report", place_line.as_str())?;
            // `get` answers the earlier printed place of this text, or `None` for a new text.
            match first_place.get(place.text.as_str()) {
                Some((earlier_path, earlier_line)) => {
                    let repeated: String =
                        format!("    the same text as {earlier_path}:{earlier_line}");
                    write_summary_line(output, "report", repeated.as_str())?;
                }
                None => {
                    first_place.insert(place.text.as_str(), (place.path.as_str(), chosen.line));
                    let shortened: String = shorten_place_text(chosen.text.as_str());
                    let statement_line: String = format!("    \"{shortened}\"");
                    write_summary_line(output, "report", statement_line.as_str())?;
                }
            }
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
