//! What:
//!  JavaScript-compatible compact and pretty JSON writers for the ordered value tree.
//! Why:
//!  Campaign keys hash compact JSON while identity and outcomes files compare pretty JSON byte for byte.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // JSON.stringify(value); JSON.stringify(value, null, 2) + '\n';
//! ```

/// What:
///  `JsValue` is the ordered JSON value tree these writers render.
/// Why:
///  The writers walk the tree in insertion order and print JavaScript spellings.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // JSON.stringify(value)
/// ```
use crate::campaign_record_json::JsValue;

/// What:
///  `stringify_compact(value: &JsValue) -> String` renders JSON without spaces,
///  like `JSON.stringify(value)`.
///       `&JsValue` borrows the tree (sibling `JsValue` would move it),
///  and `String` owns the rendered text.
/// Why:
///  The campaign key hashes the compact serialization of the image,
///  command and conditions.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// JSON.stringify(value);
/// ```
pub fn stringify_compact(value: &JsValue) -> String {
    // What: Create an empty output buffer.
    // Why:  The writer appends rendered tokens into it.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // let output = '';
    // ```
    let mut output = String::new();
    // What: `write_compact` appends the value's tokens to the buffer.
    // Why:  One writer serves every nested value.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // writeCompact(output, value);
    // ```
    write_compact(&mut output, value);
    // What: Return the owned compact JSON text.
    // Why:  Callers hash or compare the rendered string.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return output;
    // ```
    return output;
}

/// What:
///  `stringify_pretty(value: &JsValue) -> String` renders JSON with two-space indentation,
///  without the final newline.
/// Why:
///  `JSON.stringify(value, null, 2)` and `evidenceJson` use this exact layout.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// JSON.stringify(value, null, 2);
/// ```
pub fn stringify_pretty(value: &JsValue) -> String {
    // What: Create an empty output buffer.
    // Why:  The pretty writer appends indented tokens into it.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // let output = '';
    // ```
    let mut output = String::new();
    // What: `write_pretty` starts at indentation depth zero.
    // Why:  Top-level members print at two spaces.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // writePretty(output, value, 0);
    // ```
    write_pretty(&mut output, value, 0);
    // What: Return the owned pretty JSON text.
    // Why:  Evidence writers append the single trailing newline themselves.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return output;
    // ```
    return output;
}

/// What:
///  `evidence_json(value: &JsValue) -> String` renders an evidence record with two-space indentation and one final newline.
/// Why:
///  `campaign.json`,
///  `attempt-protocol.json` and `outcomes.json` all end with exactly one newline.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// `${JSON.stringify(value, null, 2)}\n`;
/// ```
pub fn evidence_json(value: &JsValue) -> String {
    // What: Render pretty JSON into a local owned string.
    // Why:  The trailing newline is appended after the closing brace.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const text = JSON.stringify(value, null, 2);
    // ```
    let text = stringify_pretty(value);
    // What: `format!` appends one newline to the pretty text.
    // Why:  Captured evidence files end in a newline.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return `${text}\n`;
    // ```
    return format!("{text}\n");
}

/// What:
///  `push_js_string(output: &mut String, text: &str)` appends one JSON string literal with JavaScript escaping.
///       `&mut String` borrows the output buffer for appending and `&str` borrows the source text.
/// Why:
///  JSON.stringify escapes quotes,
///  backslashes and control characters exactly this way.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function pushJsString(output: string, text: string): void { ... }
/// ```
fn push_js_string(
    output: &mut String,
    text: &str,
) {
    // What: Append the opening quote character.
    // Why:  A JSON string literal starts with a double quote.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // output += '"';
    // ```
    output.push('"');
    // What: Walk every Unicode scalar value of the text.
    // Why:  Each character chooses its JSON escape spelling.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // for (const character of text) { ... }
    // ```
    for character in text.chars() {
        // What: Match the characters that JavaScript escapes with a short sequence.
        // Why:  Quotes,
        //  backslash and the common control characters use two-character escapes.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // switch (character) { case '"': ... }
        // ```
        match character {
            '"' => {
                output.push_str("\\\"");
            }
            '\\' => {
                output.push_str("\\\\");
            }
            '\u{0008}' => {
                output.push_str("\\b");
            }
            '\u{000C}' => {
                output.push_str("\\f");
            }
            '\n' => {
                output.push_str("\\n");
            }
            '\r' => {
                output.push_str("\\r");
            }
            '\t' => {
                output.push_str("\\t");
            }
            other => {
                // What: Read the Unicode scalar value as a number for the control-character check.
                // Why:  Every character below U+0020 needs a `\u00xx` escape.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // const code = other.codePointAt(0);
                // ```
                let code: u32 = other as u32;
                // What: Check whether the character is an unprintable control character.
                // Why:  JSON requires escaping every code below U+0020.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // if (code < 0x20) output += '\\u' + code.toString(16).padStart(4, '0');
                // ```
                if code < 0x20 {
                    output.push_str(&format!("\\u{code:04x}"));
                } else {
                    // What: `push` appends the character unchanged.
                    // Why:  JSON.stringify leaves other text,
                    //  including non-ASCII characters and U+2028 alive as literal UTF-8.
                    //
                    // In TS you'd write (pseudocode):
                    // ```ts
                    // output += other;
                    // ```
                    output.push(other);
                }
            }
        }
    }
    // What: Append the closing quote character.
    // Why:  A JSON string literal ends with a double quote.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // output += '"';
    // ```
    output.push('"');
}

/// What:
///  `write_compact(output: &mut String, value: &JsValue)` appends the compact JSON tokens of one value.
///       `&mut String` borrows the output buffer and `&JsValue` borrows the value.
/// Why:
///  The compact serializer has no spaces after commas or colons.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function writeCompact(output: string, value: unknown): void { ... }
/// ```
fn write_compact(
    output: &mut String,
    value: &JsValue,
) {
    // What: Match each JSON value kind to its compact spelling.
    // Why:  Object members and arrays recurse into the same writer.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // switch (typeof value) { ... }
    // ```
    match value {
        JsValue::Null => {
            output.push_str("null");
        }
        JsValue::Bool(flag) => {
            // What: Choose the lowercase JSON boolean spelling.
            // Why:  JSON only allows true and false in lowercase.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // output += flag ? 'true' : 'false';
            // ```
            if *flag {
                output.push_str("true");
            } else {
                output.push_str("false");
            }
        }
        JsValue::Number(number) => {
            // What: Append the number's JavaScript text.
            // Why:  Counts and sums must print without extra decimals.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // output += JSON.stringify(number);
            // ```
            output.push_str(&number.format_js());
        }
        JsValue::String(text) => {
            // What: Append the escaped string literal.
            // Why:  Quotes and control characters need JSON escapes.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // output += JSON.stringify(text);
            // ```
            push_js_string(output, text);
        }
        JsValue::Array(items) => {
            // What: Append the opening array bracket.
            // Why:  JSON arrays start with `[`.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // output += '[';
            // ```
            output.push('[');
            // What: Walk each element in order.
            // Why:  Array order is significant in the JSON document.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // for (let index = 0; index < items.length; index++) { ... }
            // ```
            let mut index: usize = 0;
            while index < items.len() {
                // What: Separate later elements with a comma.
                // Why:  Compact JSON has no space after the comma.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // if (index > 0) output += ',';
                // ```
                if index > 0 {
                    output.push(',');
                }
                write_compact(output, &items[index]);
                index += 1;
            }
            // What: Append the closing array bracket.
            // Why:  JSON arrays end with `]`.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // output += ']';
            // ```
            output.push(']');
        }
        JsValue::Object(object) => {
            // What: Append the opening object brace.
            // Why:  JSON objects start with `{`.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // output += '{';
            // ```
            output.push('{');
            // What: Borrow the ordered object members.
            // Why:  Key order must be preserved in the output.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const entries = [...object];
            // ```
            let entries = object.entries();
            // What: Walk each member in insertion order.
            // Why:  JSON.stringify prints object properties in that order.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // for (let index = 0; index < entries.length; index++) { ... }
            // ```
            let mut index: usize = 0;
            while index < entries.len() {
                if index > 0 {
                    output.push(',');
                }
                // What: Append the member's key as a JSON string.
                // Why:  Object keys are JSON strings and need the same escaping.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // output += JSON.stringify(entries[index][0]);
                // ```
                push_js_string(output, &entries[index].0);
                // What: Append the colon separating key and value.
                // Why:  Compact JSON puts no space after the colon.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // output += ':';
                // ```
                output.push(':');
                write_compact(output, &entries[index].1);
                index += 1;
            }
            // What: Append the closing object brace.
            // Why:  JSON objects end with `}`.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // output += '}';
            // ```
            output.push('}');
        }
    }
}

/// What:
///  `write_indent(output: &mut String, depth: usize)` appends two spaces for each indentation level.
///       `usize` counts nesting levels (siblings `u32`,
///  `u8`).
/// Why:
///  Pretty output indents each nested member by two spaces.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// output += '  '.repeat(depth);
/// ```
fn write_indent(
    output: &mut String,
    depth: usize,
) {
    // What: Count indentation levels from zero up to the depth.
    // Why:  Each level contributes one two-space unit.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // for (let level = 0; level < depth; level++) output += '  ';
    // ```
    let mut level: usize = 0;
    while level < depth {
        output.push_str("  ");
        level += 1;
    }
}

/// What:
///  `write_pretty(output: &mut String, value: &JsValue, depth: usize)` appends the two-space indented JSON tokens.
/// Why:
///  Evidence files and the composed outcomes compare byte for byte.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function writePretty(output: string, value: unknown, depth: number): void { ... }
/// ```
fn write_pretty(
    output: &mut String,
    value: &JsValue,
    depth: usize,
) {
    // What: Match the value kind before deciding the layout.
    // Why:  Containers indent their members; primitives use compact spelling.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // switch (typeof value) { ... }
    // ```
    match value {
        JsValue::Null
        | JsValue::Bool(_)
        | JsValue::Number(_)
        | JsValue::String(_) => {
            // What: Reuse the compact writer for scalar values.
            // Why:  Scalars have the same spelling in both layouts.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // writeCompact(output, value);
            // ```
            write_compact(output, value);
        }
        JsValue::Array(items) => {
            // What: Check whether the array has elements.
            // Why:  An empty array prints as `[]` without a newline inside.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // if (items.length === 0) { output += '[]'; return; }
            // ```
            if items.is_empty() {
                output.push_str("[]");
                return;
            }
            output.push_str("[\n");
            // What: Walk each array element in order.
            // Why:  Each element lands on its own indented line.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // for (let index = 0; index < items.length; index++) { ... }
            // ```
            let mut index: usize = 0;
            while index < items.len() {
                // What: Indent the element one level below the array.
                // Why:  Pretty output puts two spaces per nesting depth.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // output += '  '.repeat(depth + 1);
                // ```
                write_indent(output, depth + 1);
                write_pretty(output, &items[index], depth + 1);
                // What: Separate elements that are not the last with a comma.
                // Why:  JSON requires commas between list items.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // if (index + 1 < items.length) output += ',';
                // ```
                if index + 1 < items.len() {
                    output.push(',');
                }
                output.push('\n');
                index += 1;
            }
            // What: Indent the closing bracket to the array's own depth.
            // Why:  The closing bracket aligns with its parent member.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // output += '  '.repeat(depth) + ']';
            // ```
            write_indent(output, depth);
            output.push(']');
        }
        JsValue::Object(object) => {
            // What: Borrow the ordered object members.
            // Why:  Pretty output preserves JavaScript property order.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const entries = [...object];
            // ```
            let entries = object.entries();
            // What: Check whether the object has members.
            // Why:  An empty object prints as `{}` without a newline inside.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // if (entries.length === 0) { output += '{}'; return; }
            // ```
            if entries.is_empty() {
                output.push_str("{}");
                return;
            }
            output.push_str("{\n");
            // What: Walk each member in insertion order.
            // Why:  Each key-value pair lands on its own indented line.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // for (let index = 0; index < entries.length; index++) { ... }
            // ```
            let mut index: usize = 0;
            while index < entries.len() {
                write_indent(output, depth + 1);
                push_js_string(output, &entries[index].0);
                // What: Append the colon and single space after the key.
                // Why:  JSON.stringify with an indent puts one space after the colon.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // output += ': ';
                // ```
                output.push_str(": ");
                write_pretty(output, &entries[index].1, depth + 1);
                // What: Separate members that are not the last with a comma.
                // Why:  JSON requires commas between object members.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // if (index + 1 < entries.length) output += ',';
                // ```
                if index + 1 < entries.len() {
                    output.push(',');
                }
                output.push('\n');
                index += 1;
            }
            // What: Indent the closing brace to the object's own depth.
            // Why:  The closing brace aligns with its parent member.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // output += '  '.repeat(depth) + '}';
            // ```
            write_indent(output, depth);
            output.push('}');
        }
    }
}
