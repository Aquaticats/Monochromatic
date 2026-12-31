//! What:
//!  The linter finding record and the parser over one linter's standard output.
//! Why:
//!  Round two counts the repository linter's `rust/max-lines` findings and
//!  treats one line that is not a finding as a refusal of the whole reading.
//!  The parser keeps the TypeScript field order and first-refusal rule.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // package/git-policy/cli/bin/the-crate-split-rounds-left-linter-reading.ts
//! ```

/// Import the ECMAScript trimming rule the captured reader uses.
use monochromatic_javascript_text::trim_javascript as trim_javascript_whitespace;
/// Import serialization for the public finding record.
use serde::Serialize;
/// Import the JSON tree for parsing one linter line.
use serde_json::Value;

/// What:
///  One finding of the repository linter as its JSONL output spells it.
/// Why:
///  Round two compares a finding's rule code and prints its filename;
///  the message is kept for a processing failure naming the rule that failed.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type LinterFinding = { readonly code: string; readonly message: string; readonly filename: string };
/// ```
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct LinterFinding {
    /// The rule that reported this finding.
    pub code: String,
    /// What the rule said,
    /// which names the rule when a processing failure stopped it.
    pub message: String,
    /// The file the finding is about.
    pub filename: String,
}

/// What:
///  Every finding one linter output held and the first line that was not one.
/// Why:
///  Round two still reads valid findings beside a refused line and reports the first refusal it met.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type FindingsReading = { readonly findings: readonly LinterFinding[]; readonly refused: string };
/// ```
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct FindingsReading {
    /// Every finding the output named,
    /// in output order.
    pub findings: Vec<LinterFinding>,
    /// The sentence describing the first unreadable line,
    /// empty when every non-blank line was a finding.
    pub refused: String,
}

/// What:
///  What one line of linter output held.
/// Why:
///  A line is either one finding or the sentence its refusal gives.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type ParsedLine = { found?: LinterFinding; refused?: string };
/// ```
enum ParsedLinterLine {
    /// The line held one complete finding.
    Found(
        /// The finding the line named.
        LinterFinding,
    ),
    /// The line could not be read as a finding.
    Refused(
        /// The sentence saying why the line names no finding.
        &'static str,
    ),
}

/// What:
///  The refusal sentence for a line that is valid JSON but not a JSON object.
/// Why:
///  The sentence is compared byte for byte by captured rejection envelopes.
const NOT_AN_OBJECT: &str = "a line the linter wrote is not a JSON object";
/// What:
///  The refusal sentence for a line that is not JSON at all.
/// Why:
///  JavaScript `JSON.parse` throws an Error on such text,
///  which the captured reader names.
const NOT_JSON: &str = "a line the linter wrote is not JSON, and it raised an Error";
/// What:
///  The refusal sentence for a JSON object without a string `code`.
/// Why:
///  The captured reader names the missing rule this way.
const NO_RULE: &str = "a line the linter wrote names no rule";
/// What:
///  The refusal sentence for a JSON object without a string `message`.
/// Why:
///  The captured reader names the missing message this way.
const NO_MESSAGE: &str = "a line the linter wrote says nothing";
/// What:
///  The refusal sentence for a JSON object without a string `filename`.
/// Why:
///  The captured reader names the missing file this way.
const NO_FILE: &str = "a line the linter wrote names no file";

/// What:
///  Read one linter output line as either a finding or a refusal sentence.
/// Why:
///  The captured parser requires an object with string `code`,
///  `message` and `filename` members in that order.
///  Arrays are objects in JavaScript and therefore refuse as missing `code`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function parsedLineOf(line: string): { found?: LinterFinding; refused?: string }
/// ```
fn parsed_line_of(line: &str) -> ParsedLinterLine {
    // What: `parsed` is the JSON value the line wrote, or the parse failure.
    // Why:  TypeScript catches JSON.parse's Error and answers the captured sentence.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const written = JSON.parse(line);
    // ```
    let parsed: Result<Value, serde_json::Error> = serde_json::from_str(line);
    let written: Value = match parsed {
        Ok(found) => found,
        Err(_error) => return ParsedLinterLine::Refused(NOT_JSON),
    };
    // What: `members` is the JSON object's members, absent for every other value.
    // Why:  Null and primitives refuse as not an object,
    //  while arrays pass JavaScript's object test and then lack `code`.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (written === null || typeof written !== 'object') return { refused: 'a line ... not a JSON object' };
    // ```
    let members: &serde_json::Map<String, Value> = match &written {
        Value::Object(found) => found,
        Value::Array(_items) => return ParsedLinterLine::Refused(NO_RULE),
        _other => return ParsedLinterLine::Refused(NOT_AN_OBJECT),
    };
    // What: `rule` is the rule text the object names, when it names a string one.
    // Why:  The first required member is a string `code`.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (!('code' in written) || typeof written.code !== 'string') return { refused: '... names no rule' };
    // ```
    let rule: &str = match members.get("code") {
        Some(Value::String(found)) => found.as_str(),
        _other => return ParsedLinterLine::Refused(NO_RULE),
    };
    // What: `message` is the finding text when the object names a string one.
    // Why:  The second required member is a string `message`.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (!('message' in written) || typeof written.message !== 'string') return { refused: '... says nothing' };
    // ```
    let message: &str = match members.get("message") {
        Some(Value::String(found)) => found.as_str(),
        _other => return ParsedLinterLine::Refused(NO_MESSAGE),
    };
    // What: `filename` is the file text when the object names a string one.
    // Why:  The last required member is a string `filename`.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (!('filename' in written) || typeof written.filename !== 'string') return { refused: '... names no file' };
    // ```
    let filename: &str = match members.get("filename") {
        Some(Value::String(found)) => found.as_str(),
        _other => return ParsedLinterLine::Refused(NO_FILE),
    };
    return ParsedLinterLine::Found(LinterFinding {
        code: rule.to_owned(),
        message: message.to_owned(),
        filename: filename.to_owned(),
    });
}

/// What:
///  Every finding one linter wrote and the first line that was not a finding.
/// Why:
///  Blank lines are skipped,
///  every valid finding is kept,
///  and the first refusal keeps its own sentence.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function findingsIn({ written }): { findings: LinterFinding[]; refused: string }
/// ```
pub fn findings_in(written: &str) -> FindingsReading {
    // The findings found so far, in output order.
    let mut findings: Vec<LinterFinding> = Vec::new();
    // The first refusal sentence, empty until a line refuses.
    let mut refused: String = String::new();
    for line in written.split('\n') {
        if trim_javascript_whitespace(line).is_empty() {
            continue;
        }
        match parsed_line_of(line) {
            ParsedLinterLine::Found(found) => findings.push(found),
            ParsedLinterLine::Refused(sentence) => {
                if refused.is_empty() {
                    refused = sentence.to_owned();
                }
            }
        }
    }
    return FindingsReading {
        findings,
        refused,
    };
}
