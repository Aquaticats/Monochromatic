//! What:
//!  The printed lines of one branch check:
//!  Python representations,
//!  the red sentence,
//!  local time,
//!  step lines,
//!  error excerpts and landing summaries.
//! Why:
//!  The TypeScript task kept the scratch script's exact printed fields and spacing.
//!  Any drift changes what a person or a fixture reads.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! import { pythonListReprOf, redMessageOf, stepLineOf, timeTextOf, errorExcerptOf, landingSummaryOf } from './native-rented-branch-lines.ts';
//! ```

/// Import the clock formatter that turns the epoch second into the local parts the printed time line spells.
use crate::gate_arguments_unit_name::local_parts_at_epoch_second;
/// Import JavaScript UTF-16 slice helpers.
use crate::module_index_text_units::{
    js_slice,
    utf16_len,
};

/// One red step,
/// as the scratch script kept it.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct RedStep {
    /// The action word such as `check` or `test:binary`.
    pub what: String,
    /// The filter words the action was given.
    pub words: Vec<String>,
}

/// One line a step printed,
/// with every field the scratch line carried.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct StepLine {
    /// Local time text `HH:MM:SS`.
    pub time: String,
    /// Machine slot `r1` or `r2`.
    pub machine: String,
    /// Action word.
    pub what: String,
    /// Filter words;
    /// an empty word stays one empty field.
    pub filter_words: Vec<String>,
    /// Exit status.
    pub status: i32,
    /// Whole seconds the call took.
    pub seconds: i64,
    /// Nextest summary sentences.
    pub summary_lines: Vec<String>,
    /// Failed test names named by the output.
    pub failed: Vec<String>,
    /// Failed names no known pattern excused.
    pub new_failed: Vec<String>,
}

/// How many characters one error excerpt line keeps.
const ERROR_LINE_WIDTH: isize = 260;
/// How many characters of the joined error excerpt a red step prints.
const ERROR_EXCERPT_WIDTH: isize = 1_500;
/// How many characters one landing log line keeps.
const LANDING_LINE_WIDTH: isize = 330;
/// How many trailing characters of the joined landing summary are printed.
const LANDING_SUMMARY_WIDTH: isize = 2_600;
/// Nextest's longest failure list one step line prints.
const PRINTED_FAILURES: usize = 8;

/// Python's `repr` for one string.
pub fn python_string_repr_of(value: &str) -> String {
    // What: `use_double` follows Python's quote choice for a single quote without a double quote.
    // Why:  captured Python literals in red sentences and failure lists use this rule.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const useDouble = value.includes("'") && !value.includes('"');
    // ```
    let use_double: bool = value.contains('\'') && !value.contains('"');
    // What: `quote` is the selected quote character.
    // Why:  escaping depends on which quote ends the literal.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const quote = useDouble ? '"' : "'";
    // ```
    let quote: char = if use_double { '"' } else { '\'' };
    // What: `body` is built by the same replacement order as the TypeScript.
    // Why:  backslash escaping must run before quote and control escapes.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // value.replaceAll('\\', '\\\\').replaceAll(quote, '\\' + quote)
    // ```
    let mut body: String = value.replace('\\', "\\\\");
    body = body.replace(quote, &format!("\\{quote}"));
    body = body.replace('\n', "\\n");
    body = body.replace('\r', "\\r");
    body = body.replace('\t', "\\t");
    // What: `format!` wraps the body in the selected quotes.
    // Why:  the result is the Python string literal.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return `${quote}${body}${quote}`;
    // ```
    return format!("{quote}{body}{quote}");
}

/// Python's `repr` for a list of strings.
pub fn python_list_repr_of(items: &[String]) -> String {
    // What: `rendered` maps each entry through the string representation.
    // Why:  the list literal joins each quoted entry with comma-space.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // items.map((item) => pythonStringReprOf(item)).join(', ')
    // ```
    let rendered: Vec<String> = items
        .iter()
        .map(|item| return python_string_repr_of(item.as_str()))
        .collect();
    // What: `format!` adds the square brackets around the joined entries.
    // Why:  Python list syntax is part of the captured output.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return `[${rendered.join(', ')}]`;
    // ```
    return format!("[{}]", rendered.join(", "));
}

/// Python's `repr` for one red tuple.
fn python_red_tuple_of(red: &RedStep) -> String {
    // What: `items` starts with the action word and adds every filter word.
    // Why:  the scratch script stored one Python tuple per red step.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const items = [red.what, ...red.words];
    // ```
    let mut items: Vec<String> = vec![red.what.clone()];
    for word in &red.words {
        items.push(word.clone());
    }
    // What: `one_value_comma` keeps Python's trailing comma for a one-value tuple.
    // Why:  `repr(('check',))` prints the comma.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const oneValueComma = items.length === 1 ? ',' : '';
    // ```
    let one_value_comma: &str = if items.len() == 1 { "," } else { "" };
    // What: `rendered` quotes each tuple item.
    // Why:  the joined tuple uses Python string literals.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // items.map((item) => pythonStringReprOf(item)).join(', ')
    // ```
    let rendered: Vec<String> = items
        .iter()
        .map(|item| return python_string_repr_of(item.as_str()))
        .collect();
    // What: `format!` wraps the joined items and trailing comma in parentheses.
    // Why:  the red message embeds this tuple literal.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return `(${rendered.join(', ')}${oneValueComma})`;
    // ```
    return format!("({}{})", rendered.join(", "), one_value_comma);
}

/// The sentence printed when one or more steps were red.
pub fn red_message_of(red: &[RedStep]) -> String {
    // What: `rendered` maps each red step to its tuple literal.
    // Why:  the list joins tuples with comma-space.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // red.map((step) => pythonRedTupleOf(step)).join(', ')
    // ```
    let rendered: Vec<String> = red
        .iter()
        .map(|step| return python_red_tuple_of(step))
        .collect();
    // What: `format!` builds the stable NOT LANDED sentence.
    // Why:  the fixture asserts this exact prefix and tuple list.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return `NOT LANDED, red at Beam: [${rendered.join(', ')}]`;
    // ```
    return format!("NOT LANDED, red at Beam: [{}]", rendered.join(", "));
}

/// The local clock text printed by the branch runner,
/// including JavaScript's invalid date.
pub fn time_text_of_milliseconds(epoch_milliseconds: i64) -> String {
    // ECMA-262 TimeClip accepts exactly 100 million days on either side of the epoch.
    /// Milliseconds in one second:
    /// the divisor that turns the millisecond count into whole seconds.
    const MILLIS_PER_SECOND: i64 = 1_000;
    /// The largest millisecond count ECMA-262's TimeClip still accepts:
    /// 100 million days on either side of the epoch.
    const LAST_DATE_MILLIS: u64 = 100_000_000 * 24 * 60 * 60 * 1_000;
    /// The text JavaScript prints for an invalid date,
    /// returned for a time beyond that range.
    const INVALID_DATE: &str = "NaN:NaN:NaN";
    if epoch_milliseconds.unsigned_abs() > LAST_DATE_MILLIS {
        return INVALID_DATE.to_owned();
    }
    // A negative fraction of a second is still on the previous calendar second.
    let seconds = epoch_milliseconds.div_euclid(MILLIS_PER_SECOND);
    let Some(local) = local_parts_at_epoch_second(seconds) else {
        return INVALID_DATE.to_owned();
    };
    return format!("{:02}:{:02}:{:02}", local.hour, local.minute, local.second);
}

/// The one line one step prints.
pub fn step_line_of(line: &StepLine) -> String {
    // What: `summary_text` quotes the last summary sentence as a one-item list or stays empty.
    // Why:  the scratch line printed only the last summary sentence.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const summaryText = summaryLines.length === 0 ? '' : pythonListReprOf([summaryLines.at(-1)]);
    // ```
    let summary_text: String = match line.summary_lines.last() {
        Some(last) => python_list_repr_of(std::slice::from_ref(last)),
        None => String::new(),
    };
    // What: `failed_known_text` names the known-failure count only when failures were named.
    // Why:  a green line prints no known-failure clause.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const failedKnownText = failed.length === 0 ? '' : `failed and known: ${failed.length - newFailed.length}`;
    // ```
    let failed_known_text: String = if line.failed.is_empty() {
        String::new()
    } else {
        format!(
            "failed and known: {}",
            line.failed.len() - line.new_failed.len()
        )
    };
    // What: `printed_failures` holds at most the first eight new failure names.
    // Why:  the scratch line cut the failure list at eight entries.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // newFailed.slice(0, 8)
    // ```
    let limit: usize = std::cmp::min(PRINTED_FAILURES, line.new_failed.len());
    let mut printed_failures: Vec<String> = Vec::new();
    for failure in &line.new_failed[..limit] {
        printed_failures.push(failure.clone());
    }
    // What: `fields` gathers the exact printed fields including empty filter words.
    // Why:  joining with spaces preserves the script's double spaces for empty words.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // [time, machine, what, ...filterWords, '| exit', String(status), `after ${seconds} s |`, summaryText, failedKnownText, pythonListReprOf(newFailed.slice(0, 8))].join(' ')
    // ```
    let mut fields: Vec<String> = vec![line.time.clone(), line.machine.clone(), line.what.clone()];
    for word in &line.filter_words {
        fields.push(word.clone());
    }
    fields.push(String::from("| exit"));
    fields.push(line.status.to_string());
    fields.push(format!("after {} s |", line.seconds));
    fields.push(summary_text);
    fields.push(failed_known_text);
    fields.push(python_list_repr_of(printed_failures.as_slice()));
    return fields.join(" ");
}

/// Whether one line names an error or refusal.
fn names_an_error(line: &str) -> bool {
    // What: three fixed spellings match the scratch script's filter.
    // Why:  compiler errors, `error:` lines and refusal lines are printed under a red step.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // /(?:^error|rror:|refus)/u.test(line)
    // ```
    return line.starts_with("error") || line.contains("rror:") || line.contains("refus");
}

/// The short excerpt a red step prints.
pub fn error_excerpt_of(text: &str) -> String {
    // What: `kept` collects matching lines cut to the line width.
    // Why:  the excerpt prints only error and refusal lines.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const lines = text.split('\n').filter(namesAnError).map((line) => line.slice(0, 260));
    // ```
    let mut kept: Vec<String> = Vec::new();
    for line in text.split('\n') {
        if names_an_error(line) {
            kept.push(js_slice(line, 0, ERROR_LINE_WIDTH));
        }
    }
    // What: `joined` joins the kept lines with newlines.
    // Why:  the excerpt keeps the original line layout.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const joined = lines.join('\n');
    // ```
    let joined: String = kept.join("\n");
    // What: `js_slice` keeps only the trailing 1500 UTF-16 units.
    // Why:  the scratch script printed the end of a long excerpt.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return joined.slice(-1500);
    // ```
    return js_slice(joined.as_str(), -ERROR_EXCERPT_WIDTH, isize::MAX);
}

/// Every line of a text with its own ending,
/// as Python `splitlines(True)` gives them.
fn lines_with_their_endings(text: &str) -> Vec<String> {
    // What: `lines` collects each line including its newline when present.
    // Why:  landing summary cuts by character and keeps line endings.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // text.match(/[^\n]*\n|[^\n]+$/gu) ?? []
    // ```
    let mut lines: Vec<String> = Vec::new();
    // What: `start` is the byte offset of the current line.
    // Why:  scanning byte indices preserves UTF-8 boundaries at newlines.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // let start = 0;
    // ```
    let mut start: usize = 0;
    for (index, byte) in text.bytes().enumerate() {
        if byte == b'\n' {
            lines.push(text[start..=index].to_owned());
            start = index + 1;
        }
    }
    if start < text.len() {
        lines.push(text[start..].to_owned());
    }
    return lines;
}

/// Whether one landing log line is kept by the scratch script's words.
fn is_kept_landing_line(line: &str) -> bool {
    // What: `matches` tests the fixed verdict words and the `rror` substring.
    // Why:  the scratch script filtered landing logs by these markers.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // /(?: exit |LANDED|RED|NOT|STOPPED|rror)/u.test(line)
    // ```
    return line.contains(" exit ")
        || line.contains("LANDED")
        || line.contains("RED")
        || line.contains("NOT")
        || line.contains("STOPPED")
        || line.contains("rror");
}

/// The part of a landing log printed after its heading.
pub fn landing_summary_of(text: &str) -> String {
    // What: `kept` collects filtered lines each cut to the line width.
    // Why:  the summary prints only lines naming an exit, verdict or error.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const lines = text.match(...).filter(isKept).map((line) => line.slice(0, 330));
    // ```
    let mut kept: Vec<String> = Vec::new();
    for line in lines_with_their_endings(text) {
        if is_kept_landing_line(line.as_str()) {
            kept.push(js_slice(line.as_str(), 0, LANDING_LINE_WIDTH));
        }
    }
    // What: `joined` concatenates the kept lines without a separator.
    // Why:  each line already carries its own ending.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const joined = lines.join('');
    // ```
    let joined: String = kept.concat();
    // What: `js_slice` keeps only the trailing 2600 UTF-16 units.
    // Why:  the tail holds the final verdict and errors.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return joined.slice(-2600);
    // ```
    let length: isize = isize::try_from(utf16_len(joined.as_str())).unwrap_or(isize::MAX);
    let end: isize = length;
    return js_slice(joined.as_str(), -LANDING_SUMMARY_WIDTH, end);
}
