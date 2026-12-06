//! What:
//! The byte span of one plan entry's `request` value,
//! read from the positions the JSONC parser reported.
//! Why:
//! The plan's text is spliced at the byte offsets the parser recorded,
//! and a span paired with the wrong value would write the new request into the middle of another entry.
//! So the tree and the positions are walked together,
//! one key span and one value span per member,
//! in the order the parser reported them,
//! and a list that does not line up with the tree is refused rather than misread.
//! Only `plan_request_rewrite` reads this module,
//! which is why every name here is `pub(super)`.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // the-span-of-the-requests-value.ts
//! export function theSpanOfTheRequestsValue(source: string, label: string, id: string): { start: number; end: number }  // throws
//! ```

/// Imports the span-reporting parser and the tree it hands back beside the positions.
use monochromatic_jsonc_edit::{
    JsoncKey,
    JsoncKind,
    JsoncSpan,
    JsoncSpanned,
    JsoncValue,
    parse_jsonc_with_spans,
    units_to_string,
};

/// Imports `ToolchainError` from `super::super::error`.
use super::super::error::ToolchainError;
/// Imports the reader of the parser's two span lists,
/// the refusal of a list that does not line up with the tree,
/// and the two walkers that consume a value's spans.
use super::super::plan_insert::plan_insert_spans::{
    SpanWalk,
    misaligned,
    skip_children,
    skip_value,
};

/// What:
/// The text of one object member's key,
/// read from the parser's units.
/// Why:
/// The walk pairs a key span with the value span that follows it,
/// so it has to know which member it is standing in front of.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function keyText(label: string, key: { units: unknown[] }): string
/// ```
fn key_text(
    label: &str,
    key: &JsoncKey,
) -> Result<String, ToolchainError> {
    return match units_to_string(&key.units) {
        Ok(text) => Ok(text),
        Err(error) => Err(ToolchainError::config(format!(
            "{label}: a key is not valid text: {error}"
        ))),
    };
}

/// What:
/// The span of the `request` value of the entry `id` holds,
/// whose own key and value spans the caller has already read.
/// Why:
/// The request is one member of the entry's own object and never a member of anything below it,
/// so only this object's members are read:
/// a `request` under `options` is another value that must not be touched.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function theRequestsValueSpan(label: string, id: string, entry: JsoncValue, walk: SpanWalk): JsoncSpan  // throws
/// ```
fn the_requests_value_span(
    label: &str,
    id: &str,
    entry: &JsoncValue,
    walk: &mut SpanWalk,
) -> Result<JsoncSpan, ToolchainError> {
    let JsoncKind::Record {
        entries,
    } = &entry.kind
    else {
        return Err(ToolchainError::config(format!(
            "{label}: the entry {id} must be an object of fields"
        )));
    };
    // What: the span of the member named `request`, and its value, which has to be a string.
    // Why: a request written as anything else is not a plan this command can rewrite,
    //  and the refusal names the entry rather than splicing over some other value.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // let found: { span: JsoncSpan; value: JsoncValue } | undefined;
    // ```
    let mut found: Option<(JsoncSpan, &JsoncValue)> = None;
    for member in entries {
        walk.key().ok_or_else(|| return misaligned(label))?;
        let span: JsoncSpan = walk.value().ok_or_else(|| return misaligned(label))?;
        if key_text(label, &member.key)? == "request" {
            found = Some((span, &member.value));
        }
        skip_children(walk, &member.value, label)?;
    }
    let Some((span, value)) = found else {
        return Err(ToolchainError::config(format!(
            "{label}: the entry {id} has no request to change"
        )));
    };
    if !matches!(value.kind, JsoncKind::Text { .. }) {
        return Err(ToolchainError::config(format!(
            "{label}: the request of {id} is not a string"
        )));
    }
    return Ok(span);
}

/// What:
/// The span of the `request` value of the plan entry `id`.
/// Why:
/// It is what `plan_request_rewrite` replaces,
/// and a span the parser did not report for that value would write the new request somewhere else.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export function theSpanOfTheRequestsValue(source: string, label: string, id: string): JsoncSpan
/// ```
pub(super) fn the_span_of_the_requests_value(
    source: &str,
    label: &str,
    id: &str,
) -> Result<JsoncSpan, ToolchainError> {
    let spanned: JsoncSpanned = match parse_jsonc_with_spans(source) {
        Ok(parsed) => parsed,
        Err(error) => {
            return Err(ToolchainError::config(format!(
                "{label} is not valid JSONC: {error}"
            )));
        }
    };
    let root: &JsoncValue = &spanned.value;
    let JsoncKind::Record {
        entries,
    } = &root.kind
    else {
        return Err(ToolchainError::config(format!(
            "{label} must hold a JSON object at its top level"
        )));
    };
    let mut walk: SpanWalk = SpanWalk {
        values: &spanned.spans.values,
        keys: &spanned.spans.keys,
        value_index: 0,
        key_index: 0,
    };
    walk.value().ok_or_else(|| return misaligned(label))?;
    for entry in entries {
        walk.key().ok_or_else(|| return misaligned(label))?;
        if key_text(label, &entry.key)? != "tools" {
            skip_value(&mut walk, &entry.value, label)?;
            continue;
        }
        walk.value().ok_or_else(|| return misaligned(label))?;
        let JsoncKind::Record {
            entries: tools,
        } = &entry.value.kind
        else {
            return Err(ToolchainError::config(format!(
                "{label}: \"tools\" must be an object keyed by tool id"
            )));
        };
        let mut answer: Option<JsoncSpan> = None;
        for tool in tools {
            walk.key().ok_or_else(|| return misaligned(label))?;
            walk.value().ok_or_else(|| return misaligned(label))?;
            if key_text(label, &tool.key)? == id {
                answer = Some(the_requests_value_span(label, id, &tool.value, &mut walk)?);
            } else {
                skip_children(&mut walk, &tool.value, label)?;
            }
        }
        return match answer {
            Some(span) => Ok(span),
            None => Err(ToolchainError::config(format!(
                "{label} holds no tool named {id}"
            ))),
        };
    }
    return Err(ToolchainError::config(format!(
        "{label} has no \"tools\" object"
    )));
}
