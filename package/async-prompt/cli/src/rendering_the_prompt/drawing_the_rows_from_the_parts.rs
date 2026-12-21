//! What:
//! Lays out and encodes one prompt's rows from known values, fresh results and kept last values.
//! Why:
//! The `async-prompt render` command and its tests share this one pure step:
//! it chooses each segment's text, styles it, lets the layout fit it to the window and reserved rows,
//! and encodes the result for the shell that will print it.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // drawing_the_rows_from_the_parts.ts
//! function renderThePrompt(input: PromptRenderInput): PromptRenderAnswer;
//! ```

/// Import the ordered map type.
/// What:
/// `BTreeMap` is a sorted map from segment names to their layout settings.
/// Its sibling `HashMap` has no order.
/// Why:
/// The layout takes one map from configured segment names to their text and cut setting.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const segments: Map<string, SegmentForLayout> = new Map();
/// ```
use std::collections::BTreeMap;

/// Import the layout entry point.
/// What:
/// `lay_out_lines` places configured lines into rows, fits them to the window and cuts to a reserved row count.
/// Why:
/// The render hands it the segment texts and gets back the rows plus the needed row count.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { layOutLines } from '../laying_out_the_lines/laying_out_the_prompt.ts';
/// ```
use crate::laying_out_the_lines::laying_out_the_prompt::lay_out_lines;

/// Import the layout's cut-end enum.
/// What:
/// `CutEnd` names which end of an over-wide segment is removed.
/// Why:
/// The render translates the configuration's cut setting into the layout's type.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { CutEnd } from '../laying_out_the_lines/what_the_layout_takes_and_gives.ts';
/// ```
use crate::laying_out_the_lines::what_the_layout_takes_and_gives::CutEnd as LayoutCutEnd;

/// Import the layout's line and segment types.
/// What:
/// `LineOfTheConfiguration` names a line's start and end segment names,
/// and `SegmentForLayout` holds one segment's text and cut end.
/// Why:
/// The layout takes these shapes, so the render builds them from the prepared configuration.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { LineOfTheConfiguration, SegmentForLayout } from '../laying_out_the_lines/what_the_layout_takes_and_gives.ts';
/// ```
use crate::laying_out_the_lines::what_the_layout_takes_and_gives::{
    LineOfTheConfiguration,
    SegmentForLayout,
};

/// Import the configuration's cut-end enum.
/// What:
/// `CutEnd` names which end of an over-wide configured segment is removed.
/// Why:
/// The render maps it to the layout's own cut-end enum.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { CutEnd } from '../reading_the_configuration/configuration_as_written.ts';
/// ```
use crate::reading_the_configuration::configuration_as_written::CutEnd as ConfigurationCutEnd;

/// Import the shell encoding function.
/// What:
/// `written_into_prompt` escapes prompt text for one shell and marks its SGR style bytes non-printing.
/// Why:
/// The render returns rows ready for the shell to print.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { writtenIntoPrompt } from '../making_text_safe_for_a_shell_and_a_terminal/text_written_into_a_prompt.ts';
/// ```
use crate::making_text_safe_for_a_shell_and_a_terminal::text_written_into_a_prompt::written_into_prompt;

/// Import the known-segment text builder.
/// What:
/// `text_from_known_at_once` builds the styled text of a known-at-once segment or says it is absent or slow.
/// `KnownSegmentText` holds those three outcomes.
/// Why:
/// Render checks known values first and then slow results and kept values.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { KnownSegmentText, textFromKnownAtOnce } from './starships_look_of_each_segment.ts';
/// ```
use crate::rendering_the_prompt::starships_look_of_each_segment::{
    KnownSegmentText,
    text_from_known_at_once,
};

/// Import the stored-value text builder.
/// What:
/// `text_from_stored_value` styles one slow segment's fresh result or kept last value, dimming the old one.
/// Why:
/// Render uses it for results from the folder and last values from the state file.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { textFromStoredValue } from './starships_look_of_each_segment.ts';
/// ```
use crate::rendering_the_prompt::starships_look_of_each_segment::text_from_stored_value;

/// Import the request and answer types.
/// What:
/// `PromptRenderInput` holds every input of a render, and `PromptRenderAnswer` holds the rows and needed count.
/// Why:
/// The public entry point takes and returns these records.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { PromptRenderAnswer, PromptRenderInput } from './what_render_is_given_and_gives.ts';
/// ```
use crate::rendering_the_prompt::what_render_is_given_and_gives::{
    PromptRenderAnswer,
    PromptRenderInput,
};

/// What:
/// Converts the configuration's cut setting into the layout's cut setting.
/// `ConfigurationCutEnd` is copied because it is a Copy enum (sibling: `&ConfigurationCutEnd`, borrowed).
/// `LayoutCutEnd` is the layout's matching enum.
/// Why:
/// The configuration and layout folders each define their own `CutEnd`, and the render bridges them.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function layoutCut(cut: ConfigurationCutEnd): LayoutCutEnd {
///   return cut === 'start' ? 'start' : 'end';
/// }
/// ```
fn layout_cut(cut: ConfigurationCutEnd) -> LayoutCutEnd {
    // `match cut` maps `Start` to `Start` and `End` to `End`.
    // Why:
    // Both enums name the same two ends; only their defining folders differ.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return cut === 'start' ? 'start' : 'end';
    // ```
    return match cut {
        ConfigurationCutEnd::Start => LayoutCutEnd::Start,
        ConfigurationCutEnd::End => LayoutCutEnd::End,
    };
}

/// What:
/// Chooses the styled text of one configured segment name, if it has any.
/// `name` is the borrowed configured name; `input` is the borrowed request.
/// `Option<String>` is the styled text or nothing when the segment is absent.
/// Why:
/// Known values come first; a slow segment shows a fresh result if present and otherwise its kept last value dimmed.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function segmentText(name: string, input: PromptRenderInput): string | undefined {
///   const known = textFromKnownAtOnce(name, input);
///   if (known.kind === 'text') return known.text;
///   if (known.kind === 'absent') return undefined;
///   const fresh = input.results.get(name);
///   if (fresh !== undefined) {
///     const text = textFromStoredValue(name, fresh, false);
///     if (text !== undefined) return text;
///   }
///   const last = input.lastValues.get(name);
///   return last === undefined ? undefined : textFromStoredValue(name, last, true);
/// }
/// ```
fn segment_text_for(
    name: &str,
    input: &PromptRenderInput,
) -> Option<String> {
    // What:
    // `text_from_known_at_once(name, input)` returns one of the three `KnownSegmentText` variants.
    // Why:
    // A hidden known segment must not fall through to a slow value.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const known = textFromKnownAtOnce(name, input);
    // ```
    match text_from_known_at_once(name, input) {
        // What: `KnownSegmentText::Text(text)` holds the finished styled text.
        // Why: It is the segment's whole visible value.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return known.text;
        // ```
        KnownSegmentText::Text(text) => {
            // `Some(text)` wraps the owned styled text as the present answer.
            return Some(text);
        }
        // What: `KnownSegmentText::Absent` means the known segment's condition is false.
        // Why: It takes no room and must not show a kept slow value.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return undefined;
        // ```
        KnownSegmentText::Absent => {
            // `None` means no segment text.
            return None;
        }
        // What: `KnownSegmentText::NotKnownAtOnce` means a slow or custom segment name.
        // Why: Its value is looked up in fresh results and then kept last values.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const fresh = input.results.get(name);
        // ...
        // ```
        KnownSegmentText::NotKnownAtOnce => {
            // What:
            // `input.results.get(name)` borrows the fresh result text when the folder has one.
            // Why:
            // A fresh result replaces any kept last value.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const fresh = input.results.get(name);
            // ```
            if let Some(result_text) = input.results.get(name) {
                // What:
                // `text_from_stored_value(name, result_text, false)` styles the fresh result without dimming.
                // Why:
                // A fresh value shows in the segment's own Starship style.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // const freshText = textFromStoredValue(name, fresh, false);
                // if (freshText !== undefined) return freshText;
                // ```
                if let Some(styled) = text_from_stored_value(name, result_text, false) {
                    // `Some(styled)` returns the fresh result's styled text.
                    return Some(styled);
                }
            }
            // What:
            // `input.last_values.get(name)` borrows the kept last value when no fresh result rendered.
            // Why:
            // A slow segment with no result yet shows its last value from the state file, dimmed.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const last = input.lastValues.get(name);
            // return last === undefined ? undefined : textFromStoredValue(name, last, true);
            // ```
            if let Some(last_text) = input.last_values.get(name) {
                // `text_from_stored_value(name, last_text, true)` styles the kept value with the dim attribute added.
                if let Some(styled) = text_from_stored_value(name, last_text, true) {
                    // `Some(styled)` returns the dimmed kept last value.
                    return Some(styled);
                }
            }
            // `None` means neither a fresh result nor a kept last value had text.
            return None;
        }
    }
}

/// What:
/// Renders one prompt into encoded rows and reports the row count the layout needed.
/// `input` is the borrowed request with all values and limits;
/// `PromptRenderAnswer` owns the encoded rows and the needed count.
/// Why:
/// This is the one function the command line wrapper and the tests call.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function renderThePrompt(input: PromptRenderInput): PromptRenderAnswer {
///   const lines = input.configuration.lines.map((line) => ({ start: line.start, end: line.end }));
///   const segments = new Map<string, SegmentForLayout>();
///   for (const line of lines) for (const name of [...line.start, ...line.end]) {
///     if (segments.has(name)) continue;
///     segments.set(name, {
///       text: segmentText(name, input),
///       cut: layoutCut(input.configuration.segments.get(name)?.cut ?? 'end'),
///     });
///   }
///   const laid = layOutLines(lines, segments, input.windowWidth, input.reservedRows);
///   return { rows: laid.rows.map((row) => writtenIntoPrompt(input.shell, row)), neededRows: laid.neededRows };
/// }
/// ```
pub fn render_the_prompt(input: &PromptRenderInput) -> PromptRenderAnswer {
    // What:
    // `Vec::new()` starts the owned list of layout lines.
    // Why:
    // The layout takes its own line type with only the start and end name lists.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const lines: LineOfTheConfiguration[] = [];
    // ```
    let mut lines: Vec<LineOfTheConfiguration> = Vec::new();
    // What:
    // `for line in &input.configuration.lines` borrows each configured line in order.
    // Why:
    // Each configured line becomes one layout line with its start and end segment names copied.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // for (const line of input.configuration.lines) {
    //   lines.push({ start: [...line.start], end: [...line.end] });
    // }
    // ```
    for line in &input.configuration.lines {
        // What:
        // `.clone()` copies each owned segment-name list;
        // `LineOfTheConfiguration { ... }` builds the layout's line record.
        // Why:
        // The layout and configuration are separate types, so the names are copied.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // lines.push({ start: [...line.start], end: [...line.end] });
        // ```
        lines.push(LineOfTheConfiguration {
            start: line.start.clone(),
            end: line.end.clone(),
        });
    }
    // What:
    // `BTreeMap::new()` starts the empty ordered map from segment names to layout settings.
    // Why:
    // The layout looks up every configured segment name in this map.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const segments: Map<string, SegmentForLayout> = new Map();
    // ```
    let mut segments: BTreeMap<String, SegmentForLayout> = BTreeMap::new();
    // What:
    // The loop walks every configured line and both its start and end name lists.
    // Why:
    // Each name that appears in a line gets one layout setting even if several lines repeat it.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // for (const line of lines) {
    //   for (const name of [...line.start, ...line.end]) { ... }
    // }
    // ```
    for line in &lines {
        // What:
        // `line.start.iter().chain(line.end.iter())` visits start names and then end names,
        // yielding borrowed `&String` names.
        // Why:
        // Both groups draw their segments from the same segment map.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // for (const name of [...line.start, ...line.end]) { ... }
        // ```
        for name in line.start.iter().chain(line.end.iter()) {
            // What:
            // `segments.contains_key(name)` asks whether this name already has a setting.
            // Why:
            // A name repeated by another line keeps the first setting it got.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // if (segments.has(name)) continue;
            // ```
            if segments.contains_key(name) {
                continue;
            }
            // What:
            // `segment_text_for(name, input)` returns `Option<String>`: the styled text or nothing.
            // Why:
            // The layout skips a segment whose text is `None`.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const text = segmentText(name, input);
            // ```
            let text: Option<String> = segment_text_for(name, input);
            // What:
            // `input.configuration.segments.get(name)` borrows the optional per-segment settings;
            // `.map(|settings| layout_cut(settings.cut))` converts the configured cut;
            // `.unwrap_or(LayoutCutEnd::End)` supplies the default cut when no entry exists.
            // Why:
            // A configured segment with no settings entry still gets Starship's usual end cut.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const cut = input.configuration.segments.get(name)?.cut ?? 'end';
            // ```
            let cut: LayoutCutEnd = input
                .configuration
                .segments
                .get(name)
                .map(|settings| return layout_cut(settings.cut))
                .unwrap_or(LayoutCutEnd::End);
            // What:
            // `.clone()` copies the segment name into an owned map key;
            // `SegmentForLayout { text, cut }` moves the optional text and copied cut into the map value.
            // Why:
            // The map owns its keys and values for the layout call.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // segments.set(name, { text, cut });
            // ```
            segments.insert(
                name.clone(),
                SegmentForLayout {
                    text,
                    cut,
                },
            );
        }
    }
    // What:
    // `lay_out_lines(&lines, &segments, input.window_width, input.reserved_rows)` lays out all lines;
    // its answer holds styled rows and the needed row count.
    // Why:
    // The layout fits segments to the window and cuts to the shell's reserved rows.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const laidOut = layOutLines(lines, segments, input.windowWidth, input.reservedRows);
    // ```
    let laid_out = lay_out_lines(&lines, &segments, input.window_width, input.reserved_rows);
    // What:
    // `Vec::new()` starts the owned list of encoded rows.
    // Why:
    // Each styled row gets its shell's escaping and non-printing style markers.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const rows: string[] = [];
    // ```
    let mut encoded_rows: Vec<String> = Vec::new();
    // What:
    // `for row in &laid_out.rows` borrows each styled row in order.
    // Why:
    // Each row is encoded for the shell that asked for this render.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // for (const row of laidOut.rows) { ... }
    // ```
    for row in &laid_out.rows {
        // What:
        // `written_into_prompt(input.shell, row)` escapes the row and marks its SGR bytes non-printing for that shell.
        // Why:
        // The shell receives rows whose line editor counts the same width as the visible text.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // rows.push(writtenIntoPrompt(input.shell, row));
        // ```
        encoded_rows.push(written_into_prompt(input.shell, row));
    }
    // What:
    // `PromptRenderAnswer { rows: encoded_rows, needed_rows: laid_out.needed_rows }` builds the answer record.
    // Why:
    // The caller prints the rows and records the needed count in the state file.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return { rows, neededRows: laidOut.neededRows };
    // ```
    return PromptRenderAnswer {
        rows: encoded_rows,
        needed_rows: laid_out.needed_rows,
    };
}
