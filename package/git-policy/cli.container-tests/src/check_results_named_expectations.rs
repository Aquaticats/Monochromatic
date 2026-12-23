//! What:
//!  Parses complete passing suite lines into suite and test names,
//!  and answers which expected names are missing from one check's output.
//! Why:
//!  Counting suite lines alone cannot prove every expected named suite and test ran.
//!  The test harness writes one info line per passing named suite,
//!  carrying its tag path and the comma-separated names of its passing children,
//!  and a truncated or malformed line names nothing.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! suitePassRecordsOf({ output });
//! missingExpectedNamesOf({ output, expected });
//! ```

/// Import the suite line opening and stamp closing markers shared with the counter.
///
/// What:
///     `SUITE_LINE_OPENS` is `[info] [` and `STAMP_CLOSES` is `] `.
///     Their sibling a second spelling would let the counter and parser disagree.
/// Why:
///     both read the console sink's info record shape from the same constants.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const suiteLineOpens = '[info] [';
/// const stampCloses = '] ';
/// ```
use crate::check_results_ran_expectations::{
    STAMP_CLOSES,
    SUITE_LINE_OPENS,
};
/// Import the ordered map used to count available and consumed names.
///
/// What:
///     `BTreeMap<String, usize>` holds one count per name.
///     Its sibling `HashMap` has no stable iteration order and names are few.
/// Why:
///     repeated expected names need a count of how many passing records provide them.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const counts = new Map<string, number>();
/// ```
use std::collections::BTreeMap;

/// The tag text the verdict logger writes for a suite pass.
///
/// What:
///     `PASS_TAG_TEXT` is the borrowed text `PASS`.
/// Why:
///     the tag path before the verdict ends with this tag name.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const passTag = 'PASS';
/// ```
const PASS_TAG_TEXT: &str = "PASS";
/// The opening bracket of one logger tag.
///
/// What:
///     `TAG_OPEN` is `[`.
/// Why:
///     each message begins with bracketed tag names.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // '[tag] '
/// ```
const TAG_OPEN: char = '[';
/// The closing bracket and following space of one logger tag.
///
/// What:
///     `TAG_CLOSE` is `] `.
/// Why:
///     the tagged logger prefixes every message with `[tag] `.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const prefix = `[${tag}] `;
/// ```
const TAG_CLOSE: &str = "] ";
/// The separator between child names in a suite pass line.
///
/// What:
///     `CHILD_SEPARATOR` is `, `.
/// Why:
///     the harness joins fulfilled child names with this separator.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// passedNames.join(', ');
/// ```
const CHILD_SEPARATOR: &str = ", ";
/// The opening of the duration suffix on a suite pass line.
///
/// What:
///     `DURATION_OPEN` is ` (`.
/// Why:
///     every suite line ends with a parenthesized duration after a space when it has children.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// `${passedNames.join(', ')} (${formatDuration(durationMs)})`
/// ```
const DURATION_OPEN: &str = " (";
/// The parentheses a suite line's duration is wrapped in.
///
/// What:
///     `OPEN_PARENTHESIS` and `CLOSE_PARENTHESIS` are `(` and `)`.
/// Why:
///     a complete suite line ends with a closing parenthesis.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // `(13ms)` or `children (13ms)`
/// ```
const OPEN_PARENTHESIS: char = '(';
/// What:
///  `CLOSE_PARENTHESIS` is the character `)` that closes the duration a complete suite line ends with.
/// Why:
///  the line parser finds the opening parenthesis and trims through this closing one.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// line.lastIndexOf(')');
/// ```
const CLOSE_PARENTHESIS: char = ')';

/// One complete passing suite line reduced to its tag path and child names.
///
/// What:
///     `SuitePassRecord` owns the tag path before `[PASS]`,
///     the last tag as the suite name and the parsed child names.
///     Its sibling a tuple would hide which tag names the suite.
/// Why:
///     expected names are checked against the suite name and the child test names.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type SuitePassRecord = { tags: string[]; suite: string; children: string[] };
/// ```
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct SuitePassRecord {
    /// Every logger tag before the pass verdict,
    /// root first.
    pub tags: Vec<String>,
    /// The last tag before the pass verdict,
    /// naming the suite that logged the line.
    pub suite: String,
    /// The child names the suite reported as passed.
    pub children: Vec<String>,
}

/// The named suites and tests one check's output must report.
///
/// What:
///     `ExpectedRanNames` owns the expected suite names and expected test names.
///     Its sibling one flat list would lose which kind each expected name has.
/// Why:
///     suites match the suite tag and tests match the children listed after the pass tag.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type ExpectedRanNames = { suites: string[]; tests: string[] };
/// ```
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ExpectedRanNames {
    /// Every suite name the output must report passing.
    pub suites: Vec<String>,
    /// Every test name the output must list as passing in a suite line.
    pub tests: Vec<String>,
}

/// Parse the child names of a complete suite line body.
///
/// What:
///     accepts `(duration)` as no children,
///     or `child, child (duration)` as the listed children,
///     and rejects any body without the closing duration parenthesis.
/// Why:
///     a line truncated after its pass tag or inside its duration names no complete pass.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function childrenOfSuiteBody(body: string): string[] | undefined {
///   if (body.startsWith('(')) return body.endsWith(')') ? [] : undefined;
///   if (!body.endsWith(')')) return undefined;
///   const split = body.lastIndexOf(' (');
///   if (split === -1) return undefined;
///   const names = body.slice(0, split);
///   return names === '' ? undefined : names.split(', ');
/// }
/// ```
fn children_of_suite_body(body: &str) -> Option<Vec<String>> {
    if body.starts_with(OPEN_PARENTHESIS) {
        if body.ends_with(CLOSE_PARENTHESIS) {
            // What: `Some(Vec::new())` returns an empty child list for an empty suite.
            // Why:  the harness logs `[PASS] (duration)` when a named suite held no children.
            return Some(Vec::new());
        }
        // What: `None` rejects a body cut before the duration's closing parenthesis.
        // Why:  an incomplete line names no complete suite pass.
        return None;
    }
    if !body.ends_with(CLOSE_PARENTHESIS) {
        // What: `None` rejects a line that does not end its duration.
        // Why:  a truncated suite line must not supply names.
        return None;
    }
    // What: `rfind(" (")` finds the last space before the duration parenthesis.
    // Why:  child names stand before this separator and the duration follows it.
    let split = body.rfind(DURATION_OPEN)?;
    // What: `&body[..split]` borrows the child name list before the duration.
    // Why:  the names are split from this text.
    let names: &str = &body[..split];
    if names.is_empty() {
        // What: `None` rejects a body whose child list is empty before a duration.
        // Why:  the producer never writes a leading space before an empty duration.
        return None;
    }
    // What: `split(", ")` yields each comma-separated child name as a borrowed slice.
    // Why:  the harness writes passed child names with this separator.
    let mut children: Vec<String> = Vec::new();
    for name in names.split(CHILD_SEPARATOR) {
        // What: `.to_owned()` copies each borrowed child name into the record.
        // Why:  the record outlives the output text's borrow in callers that keep it.
        children.push(name.to_owned());
    }
    // What: `Some(children)` returns the parsed child names.
    // Why:  the caller checks expected tests against them.
    return Some(children);
}

/// Parse one output line as a complete passing suite record when it is one.
///
/// What:
///     requires the info prefix,
///     a closing stamp followed by the message tag path,
///     at least one tag before the `PASS` tag,
///     and a complete duration-suffixed body.
///     Its sibling the line counter accepts truncated lines because the TypeScript count does.
/// Why:
///     expected names must only be credited to full passing suite records.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function suitePassRecordOf(line: string): SuitePassRecord | undefined { ... }
/// ```
fn suite_pass_record_of(line: &str) -> Option<SuitePassRecord> {
    if !line.starts_with(SUITE_LINE_OPENS) {
        // What: `None` ignores a line that is not an info record.
        // Why:  debug lines and ordinary output are not suite lines.
        return None;
    }
    // What: `&line[SUITE_LINE_OPENS.len()..]` borrows the line from just after the info prefix.
    // Why:  the stamp close is searched after this prefix.
    let after_open: &str = &line[SUITE_LINE_OPENS.len()..];
    // What: `?` returns `None` when the stamp never closes.
    // Why:  a truncated stamp names no suite.
    let close: usize = after_open.find(STAMP_CLOSES)?;
    // What: `SUITE_LINE_OPENS.len() + close + STAMP_CLOSES.len()` is the message start byte.
    // Why:  the tag path starts immediately after the stamp's closing delimiter.
    let message_start: usize = SUITE_LINE_OPENS.len() + close + STAMP_CLOSES.len();
    // What: `&line[message_start..]` borrows the message text.
    // Why:  the tag path and body are parsed from it.
    let raw_message: &str = &line[message_start..];
    // What: `strip_suffix('\r')` removes a carriage return from a CRLF output line.
    // Why:  a line split on `\n` leaves `\r` at the end and the closing parenthesis precedes it.
    let message: &str = raw_message.strip_suffix('\r').unwrap_or(raw_message);
    // What: `message` is walked as `rest`, beginning at the first tag.
    // Why:  each loop iteration consumes one bracketed tag and its following space.
    let mut rest: &str = message;
    // What: `Vec::new` collects the tag names before the pass verdict.
    // Why:  the last tag names the suite and all tags form its path.
    let mut tags: Vec<String> = Vec::new();
    // What: `false` records that no `PASS` tag has been read yet.
    // Why:  a line without the pass verdict is no passing suite line.
    let mut found_pass: bool = false;
    while rest.starts_with(TAG_OPEN) {
        // What: `?` returns `None` when a tag lacks its closing bracket and space.
        // Why:  a malformed tag makes the line unreadable as a suite record.
        let tag_close: usize = rest.find(TAG_CLOSE)?;
        // What: `&rest[1..tag_close]` borrows the text inside this bracket pair.
        // Why:  one logger tag is the text between `[` and `] `.
        let tag: &str = &rest[1..tag_close];
        // What: `.to_owned()` copies the tag name into the owned record.
        // Why:  the record outlives the output text when kept by a caller.
        tags.push(tag.to_owned());
        // What: `tag_close + TAG_CLOSE.len()` advances past the bracket and its space.
        // Why:  the next iteration reads the next tag or the body.
        rest = &rest[tag_close + TAG_CLOSE.len()..];
        if tag == PASS_TAG_TEXT {
            // What: `found_pass = true` records that the verdict tag was reached.
            // Why:  the remaining text is the suite body of passed children.
            found_pass = true;
            break;
        }
    }
    if !found_pass {
        // What: `None` rejects a line that never reached the pass verdict tag.
        // Why:  a failure or skip record names no passing suite.
        return None;
    }
    if tags.len() < 2 {
        // What: `None` rejects a pass tag with no suite tag before it.
        // Why:  the line must name the suite that logged the pass.
        return None;
    }
    // What: `.pop()` removes the trailing `PASS` tag from the tag path.
    // Why:  the remaining tags are the suite path and its last entry is the suite name.
    let _pass_tag: Option<String> = tags.pop();
    // What: `tags.last()?.clone()` copies the last suite tag as the suite name.
    // Why:  expected suite names match the suite that logged this line.
    let suite: String = tags.last()?.clone();
    // What: `?` returns `None` when the body is incomplete or malformed.
    // Why:  a truncated or malformed body names no complete pass.
    let children: Vec<String> = children_of_suite_body(rest)?;
    // What: `Some(SuitePassRecord { ... })` returns the complete parsed record.
    // Why:  callers check expected suite and test names against it.
    return Some(SuitePassRecord {
        tags,
        suite,
        children,
    });
}

/// Every complete passing suite line in one check's output.
///
/// What:
///     splits the output on line feeds and parses each complete suite record in order.
/// Why:
///     named expectations are checked against complete pass records and never counts alone.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export function suitePassRecordsOf({ output }): SuitePassRecord[] { ... }
/// ```
pub fn suite_pass_records_of(output: &str) -> Vec<SuitePassRecord> {
    // What: `Vec::new` collects the parsed records in output order.
    // Why:  callers can inspect which named suites and tests a run reported.
    let mut records: Vec<SuitePassRecord> = Vec::new();
    for line in output.split('\n') {
        // What: `suite_pass_record_of` returns a record only for a complete suite pass line.
        // Why:  malformed and truncated lines contribute no names.
        let parsed: Option<SuitePassRecord> = suite_pass_record_of(line);
        if let Some(record) = parsed {
            // What: `.push(record)` keeps this passing suite record.
            // Why:  available names are counted from the returned list.
            records.push(record);
        }
    }
    return records;
}

/// Add one name occurrence to a count map.
///
/// What:
///     increments the count for the name,
///     starting from zero when absent.
/// Why:
///     repeated expected names need the number of matching passing records.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// counts.set(name, (counts.get(name) ?? 0) + 1);
/// ```
fn count_name(
    counts: &mut BTreeMap<String, usize>,
    name: &str,
) {
    // What: `entry(name.to_owned()).or_insert(0)` returns the mutable count for this name.
    // Why:  the count can then be incremented without a second lookup.
    let counter = counts.entry(name.to_owned()).or_insert(0);
    // What: `*counter += 1` adds one occurrence.
    // Why:  available and consumed names are compared by count.
    *counter += 1;
}

/// Names one check's output must report,
/// in expected order.
///
/// What:
///     parses complete suite pass records,
///     counts their suite names and child test names,
///     and lists each expected suite then each expected test that lacks an available occurrence.
/// Why:
///     a green run counts only when every expected named suite and test reported a pass.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export function missingExpectedNamesOf({ output, expected }): string[] { ... }
/// ```
pub fn missing_expected_names_of(
    output: &str,
    expected: &ExpectedRanNames,
) -> Vec<String> {
    // What: `suite_pass_records_of` returns every complete passing suite record.
    // Why:  names are counted only from complete records.
    let records: Vec<SuitePassRecord> = suite_pass_records_of(output);
    // What: `BTreeMap::new` starts the count of available suite names.
    // Why:  an expected suite must have enough passing suite lines.
    let mut available_suites: BTreeMap<String, usize> = BTreeMap::new();
    // What: `BTreeMap::new` starts the count of available child test names.
    // Why:  an expected test must be listed by enough suite lines.
    let mut available_tests: BTreeMap<String, usize> = BTreeMap::new();
    for record in &records {
        // What: `count_name` adds one available occurrence of this suite name.
        // Why:  repeated expected suites need enough distinct passing lines.
        count_name(&mut available_suites, record.suite.as_str());
        for child in &record.children {
            // What: `count_name` adds one available occurrence of this child test name.
            // Why:  a test name is credited only from passing children of complete records.
            count_name(&mut available_tests, child.as_str());
        }
    }
    // What: `BTreeMap::new` tracks how many occurrences of each expected name were matched.
    // Why:  one available occurrence can satisfy only one expected entry.
    let mut used_suites: BTreeMap<String, usize> = BTreeMap::new();
    // What: `Vec::new` collects missing names in expected order.
    // Why:  refusal messages list the names a run did not report.
    let mut missing: Vec<String> = Vec::new();
    for name in &expected.suites {
        // What: `available_suites.get(name)` answers how many passing lines named this suite.
        // Why:  the expected entry needs one unconsumed occurrence.
        let available: usize = available_suites.get(name).copied().unwrap_or(0);
        // What: `used_suites.entry(name.clone()).or_insert(0)` returns consumed count for this name.
        // Why:  each expected entry consumes one available occurrence.
        let used = used_suites.entry(name.clone()).or_insert(0);
        if *used < available {
            // What: `*used += 1` consumes one available occurrence.
            // Why:  a repeated expected name needs another passing line.
            *used += 1;
        } else {
            // What: `.push(name.clone())` records this expected suite as missing.
            // Why:  the output did not report enough passing lines for it.
            missing.push(name.clone());
        }
    }
    // What: `BTreeMap::new` tracks consumed expected test names.
    // Why:  repeated expected tests need separate occurrences as suites do.
    let mut used_tests: BTreeMap<String, usize> = BTreeMap::new();
    for name in &expected.tests {
        // What: `available_tests.get(name)` answers how many passing children carried this name.
        // Why:  the expected test entry needs one unconsumed occurrence.
        let available: usize = available_tests.get(name).copied().unwrap_or(0);
        // What: `used_tests.entry(name.clone()).or_insert(0)` returns consumed count for this test.
        // Why:  each expected entry consumes one available occurrence.
        let used = used_tests.entry(name.clone()).or_insert(0);
        if *used < available {
            // What: `*used += 1` consumes one available occurrence.
            // Why:  a repeated expected test needs another passing child.
            *used += 1;
        } else {
            // What: `.push(name.clone())` records this expected test as missing.
            // Why:  the output did not list enough passing children for it.
            missing.push(name.clone());
        }
    }
    return missing;
}
