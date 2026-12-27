//! What:
//!     Prints the pairs a check of a change shows as plain text or JSON lines.
//! Why:
//!     Plain text gives each place as `path:line` with its innermost heading
//!     and an indented quoted statement,
//!     while JSON lines give each place its path,
//!     paragraph line,
//!     titles,
//!     statement and whole text.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // checkOutput.ts
//! // writeNoTouched(output, json): void
//! // writeShownPairs(output, index, pairs, json): void
//! ```

/// Import the shown pair record.
/// What:
///     `ShownPair` holds the pair identifier,
///     score,
///     two place indexes and both shown statements;
///     its sibling is the report group record.
/// Why:
///     The formatter reads the pair record the dismissal filter returned.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { ShownPair } from './checkPairs.ts';
/// ```
use crate::check_pairs::ShownPair;
/// Import the summary line writer.
/// What:
///     `write_summary_line` writes one line with the check write-failure message;
///     its sibling `flush_summary` is called by the command entry point.
/// Why:
///     Every check line reports a closed standard output with the command's own advice.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { writeSummaryLine } from './commandOutput.ts';
/// ```
use crate::command_output::write_summary_line;
/// Import the place index record.
/// What:
///     `PlaceIndex` holds each place's path id,
///     heading titles and whole text;
///     its sibling `PlacePosition` holds one place's facts.
/// Why:
///     Both output forms read path,
///     titles and whole text from the same index the check scored.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { PlaceIndex } from './scoring_index.ts';
/// ```
use crate::scoring_index::PlaceIndex;
/// Import the two-line place formatter.
/// What:
///     `ShownPlace` holds the path,
///     paragraph line,
///     heading titles and statement a place prints as;
///     its sibling is the JSON place record.
/// Why:
///     Check and report share these two plain-text lines through this one formatter.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { ShownPlace } from './shownPlace.ts';
/// ```
use crate::shown_place::ShownPlace;
/// Import the JSON serializer derive.
/// What:
///     `Serialize` is the trait behind the derive that writes struct fields as JSON;
///     its sibling `Deserialize` reads JSON back.
/// Why:
///     Each JSON line is one compact pair record with its whole place texts.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: JSON.stringify(record).
/// ```
use serde::Serialize;
/// Import the writer trait so tests can pass a memory buffer.
/// What:
///     `Write` is the trait of anything that accepts bytes and reports write failures;
///     its sibling `BufWriter` adds a buffer around another writer.
/// Why:
///     The command writes to standard output or to a test buffer through the same code.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: NodeJS.WritableStream.
/// ```
use std::io::Write;

/// What:
///     One place inside a JSON pair line with its whole text.
/// Why:
///     A program reading JSON lines gets the full place text,
///     its full heading titles and the whole repeated statement.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type JsonPlace = { path: string; line: number; titles: string; statement: string; text: string };
/// ```
#[derive(Serialize)]
struct JsonPlace<'a> {
    /// Repository-relative path of the Markdown file.
    path: &'a str,
    /// Inclusive 1-based source line of the paragraph the statement stands in.
    line: usize,
    /// Heading titles from the outermost heading down to the place's own heading.
    titles: &'a str,
    /// The whole statement the other place repeats most clearly.
    statement: &'a str,
    /// The whole place text with its paragraphs joined by line breaks.
    text: &'a str,
}

/// What:
///     One JSON pair line with its identifier,
///     score and two places.
/// Why:
///     The pair identifier is what a person copies into the dismissal file,
///     and the places stand touched one first.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type PairRecord = { id: string; score: number; places: JsonPlace[] };
/// ```
#[derive(Serialize)]
struct PairRecord<'a> {
    /// Twelve lowercase hexadecimal digits of the pair identifier.
    id: &'a str,
    /// The shared rule's people-facing score or the equal-text score.
    score: f64,
    /// The touched place first and the other place second.
    places: Vec<JsonPlace<'a>>,
}

/// What:
///     Prints the one line that says the change touches no place.
/// Why:
///     A check with nothing touched ends at once without a key and without reading vectors.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function writeNoTouched(output, json): void {
///   if (json) output.write('{"touchedPlaces":0,"message":"no place touched by this change; nothing to check"}\n');
///   else output.write('no place touched by this change; nothing to check\n');
/// }
/// ```
pub(crate) fn write_no_touched<W: Write>(
    output: &mut W,
    json: bool,
) -> Result<(), String> {
    if json {
        return write_summary_line(
            output,
            "check",
            "{\"touchedPlaces\":0,\"message\":\"no place touched by this change; nothing to check\"}",
        );
    }
    return write_summary_line(
        output,
        "check",
        "no place touched by this change; nothing to check",
    );
}

/// What:
///     The first JSON line of a check that had something to look at.
/// Why:
///     A program can tell "looked and found nothing" from "did not run",
///     and sees what the run cost.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type CheckedRecord = { touchedPlaces: number; pairs: number; usDollars: number };
/// ```
#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct CheckedRecord {
    /// How many places the change touches.
    touched_places: usize,
    /// How many pairs follow.
    pairs: usize,
    /// The list price of this run's requests.
    us_dollars: f64,
}

/// What:
///     Prints how many places were checked,
///     how many pairs were found and what the run cost.
/// Why:
///     Without this line a check that finds nothing would print nothing,
///     which looks like a check that did not run.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function writeChecked(output: Writable, touched: number, pairs: number, usDollars: number, json: boolean): void
/// ```
pub(crate) fn write_checked<W: Write>(
    output: &mut W,
    touched_places: usize,
    pairs: usize,
    us_dollars: f64,
    json: bool,
) -> Result<(), String> {
    if json {
        let record: CheckedRecord = CheckedRecord {
            touched_places,
            pairs,
            us_dollars,
        };
        let line: String = serde_json::to_string(&record).map_err(|error| {
            return format!(
                "cannot encode the summary of the check as JSON: {error}; report this defect and run duplicate-prose check again"
            );
        })?;
        return write_summary_line(output, "check", line.as_str());
    }
    return write_summary_line(
        output,
        "check",
        format!(
            "touched places: {touched_places}, pairs: {pairs}, US dollars spent: {us_dollars:.8}"
        )
        .as_str(),
    );
}

/// What:
///     Prints every shown pair in score order as plain text or JSON lines.
/// Why:
///     Both forms list the touched place first,
///     print a pair that has two touched places once,
///     and use the same paragraph line and statement in either output.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function writeShownPairs(output, index, pairs, json): void
/// ```
pub(crate) fn write_shown_pairs<W: Write>(
    output: &mut W,
    index: &PlaceIndex,
    pairs: &[ShownPair],
    json: bool,
) -> Result<(), String> {
    if json {
        for pair in pairs.iter() {
            let touched_place = &index.positions[pair.touched];
            let other_place = &index.positions[pair.other];
            // `vec![...]` keeps the touched place first in the JSON array.
            let json_places: Vec<JsonPlace<'_>> = vec![
                JsonPlace {
                    path: index.paths[touched_place.path_id].as_str(),
                    line: pair.touched_statement_line,
                    titles: touched_place.titles.as_str(),
                    statement: pair.touched_statement.as_str(),
                    text: touched_place.text.as_str(),
                },
                JsonPlace {
                    path: index.paths[other_place.path_id].as_str(),
                    line: pair.other_statement_line,
                    titles: other_place.titles.as_str(),
                    statement: pair.other_statement.as_str(),
                    text: other_place.text.as_str(),
                },
            ];
            let record: PairRecord<'_> = PairRecord {
                id: pair.id.as_str(),
                score: pair.score,
                places: json_places,
            };
            // `serde_json::to_string` writes one compact JSON object with no line break.
            let line: String = serde_json::to_string(&record).map_err(|error| {
                return format!(
                    "cannot encode pair {} as JSON: {error}; report this defect and run duplicate-prose check again",
                    pair.id
                );
            })?;
            write_summary_line(output, "check", line.as_str())?;
        }
        return Ok(());
    }
    for pair in pairs.iter() {
        let heading: String = format!("pair {} score {:.4}", pair.id, pair.score);
        write_summary_line(output, "check", heading.as_str())?;
        // The paired values keep the touched place first and carry its shown statement and line.
        let sides: [(usize, &str, usize); 2] = [
            (
                pair.touched,
                pair.touched_statement.as_str(),
                pair.touched_statement_line,
            ),
            (
                pair.other,
                pair.other_statement.as_str(),
                pair.other_statement_line,
            ),
        ];
        for (place_index, statement, line) in sides {
            let position = &index.positions[place_index];
            let path: &str = index.paths[position.path_id].as_str();
            // `ShownPlace` borrows the place's path, titles and statement to build its two lines.
            let place = ShownPlace {
                path,
                line,
                titles: position.titles.as_str(),
                statement,
            };
            for text in place.plain_lines() {
                write_summary_line(output, "check", text.as_str())?;
            }
        }
    }
    return Ok(());
}
