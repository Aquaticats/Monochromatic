//! What:
//!     Prints the pairs a check of a change shows as plain text or JSON lines.
//! Why:
//!     Plain text addresses both passages as `path:line` with the report's text cut,
//!     while JSON lines carry their whole texts.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // checkOutput.ts
//! // writeNoTouched(output, json): void
//! // writeShownPairs(output, passages, pairs, json): void
//! ```

/// Import the shown pair record.
/// What:
///     `ShownPair` holds the pair identifier,
///     score and the two passage indexes;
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
/// Import the report text cut helper.
/// What:
///     `shorten_passage_text` cuts a passage without splitting a character;
///     its sibling `REPORT_PASSAGE_TEXT_CHARS` is the cut length.
/// Why:
///     The brief says a check cuts text the same way `report` cuts it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { shortenPassageText } from './reportFormat.ts';
/// ```
use crate::report_format::shorten_passage_text;
/// Import the passage record.
/// What:
///     `ReportPassage` holds one passage's path,
///     line,
///     text and hash;
///     its sibling is the report group.
/// Why:
///     Both output forms read path,
///     line and text from the same record.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { ReportPassage } from './reportModel.ts';
/// ```
use crate::report_model::ReportPassage;
/// Import the JSON serializer derive.
/// What:
///     `Serialize` is the trait behind the derive that writes struct fields as JSON;
///     its sibling `Deserialize` reads JSON back.
/// Why:
///     Each JSON line is one compact pair record with its whole passage texts.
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
///     One passage inside a JSON pair line with its whole text.
/// Why:
///     A program reading JSON lines gets the full text instead of the readable cut.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type JsonPassage = { path: string; line: number; text: string };
/// ```
#[derive(Serialize)]
struct JsonPassage<'a> {
    /// Repository-relative path of the Markdown file.
    path: &'a str,
    /// Inclusive 1-based first source line of the passage.
    line: usize,
    /// The whole passage text with line breaks joined by single spaces.
    text: &'a str,
}

/// What:
///     One JSON pair line with its identifier,
///     score and two passages.
/// Why:
///     The pair identifier is what a person copies into the dismissal file,
///     and the passages stand touched one first.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type PairRecord = { id: string; score: number; passages: JsonPassage[] };
/// ```
#[derive(Serialize)]
struct PairRecord<'a> {
    /// Twelve lowercase hexadecimal digits of the pair identifier.
    id: &'a str,
    /// The averaged `rerank-2.5` score or the equal-text score.
    score: f64,
    /// The touched passage first and the other passage second.
    passages: Vec<JsonPassage<'a>>,
}

/// What:
///     Prints the one line that says the change touches no passage.
/// Why:
///     A check with nothing touched ends at once without a key and without reading vectors.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function writeNoTouched(output, json): void {
///   if (json) output.write('{"touchedPassages":0,"message":"no passage touched by this change; nothing to check"}\n');
///   else output.write('no passage touched by this change; nothing to check\n');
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
            "{\"touchedPassages\":0,\"message\":\"no passage touched by this change; nothing to check\"}",
        );
    }
    return write_summary_line(
        output,
        "check",
        "no passage touched by this change; nothing to check",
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
/// type CheckedRecord = { touchedPassages: number; pairs: number; usDollars: number };
/// ```
#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct CheckedRecord {
    /// How many passages the change touches.
    touched_passages: usize,
    /// How many pairs follow.
    pairs: usize,
    /// The list price of this run's requests.
    us_dollars: f64,
}

/// What:
///     Prints how many passages were checked,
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
    touched_passages: usize,
    pairs: usize,
    us_dollars: f64,
    json: bool,
) -> Result<(), String> {
    if json {
        let record: CheckedRecord = CheckedRecord {
            touched_passages,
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
            "touched passages: {touched_passages}, pairs: {pairs}, US dollars spent: {us_dollars:.8}"
        )
        .as_str(),
    );
}

/// What:
///     Prints every shown pair in score order as plain text or JSON lines.
/// Why:
///     Both forms list the touched passage first and print a pair that has two touched passages once.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function writeShownPairs(output, passages, pairs, json): void
/// ```
pub(crate) fn write_shown_pairs<W: Write>(
    output: &mut W,
    passages: &[ReportPassage],
    pairs: &[ShownPair],
    json: bool,
) -> Result<(), String> {
    if json {
        for pair in pairs.iter() {
            let touched: &ReportPassage = &passages[pair.touched];
            let other: &ReportPassage = &passages[pair.other];
            // `vec![...]` keeps the touched passage first in the JSON array.
            let json_passages: Vec<JsonPassage<'_>> = vec![
                JsonPassage {
                    path: touched.path.as_str(),
                    line: touched.start_line,
                    text: touched.text.as_str(),
                },
                JsonPassage {
                    path: other.path.as_str(),
                    line: other.start_line,
                    text: other.text.as_str(),
                },
            ];
            let record: PairRecord<'_> = PairRecord {
                id: pair.id.as_str(),
                score: pair.score,
                passages: json_passages,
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
        // `[pair.touched, pair.other]` keeps the touched passage first in the plain output.
        for passage_index in [pair.touched, pair.other] {
            let passage: &ReportPassage = &passages[passage_index];
            let shown: String = shorten_passage_text(passage.text.as_str());
            let line: String = format!("  {}:{}: {shown}", passage.path, passage.start_line);
            write_summary_line(output, "check", line.as_str())?;
        }
    }
    return Ok(());
}
