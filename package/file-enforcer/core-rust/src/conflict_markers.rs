//! What:
//!  Find unresolved Git conflict marker blocks in file text.
//! Why:
//!  A merge conflict leaves a whole file on disk with markers in it;
//! `watch` must not copy those markers into generated files while the source is unsettled.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! function hasConflictMarkers(bytes: Uint8Array): boolean
//! ```

/// What:
///  Whether file text holds one complete Git conflict marker block.
/// Why:
///  A merge conflict is a whole file on disk but an unsettled source,
/// and copying its markers into generated files hides them.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function hasConflictMarkers(bytes: Uint8Array): boolean {
///   let state = 0;
///   for (const line of lines(bytes)) {
///     if (line.startsWith("<<<<<<<")) state = 1;
///     else if (state === 1 && line.startsWith("|||||||")) continue;
///     else if (state === 1 && line.startsWith("=======")) state = 2;
///     else if (state === 2 && line.startsWith(">>>>>>>")) return true;
///   }
///   return false;
/// }
/// ```
pub fn has_conflict_markers(content: &[u8]) -> bool {
    // What: `state` is a plain integer tracking where the scan is: 0 outside a marker block,
    //       1 after its opening line, 2 after its separator line.
    // Why: A marker block is only a conflict when its three lines occur in order.
    let mut state = 0;
    // What: `content.split(is_line_break)` splits the byte slice at every LF byte and yields borrowed slices.
    // Why: Conflict markers start at line beginnings, so scanning line by line avoids matching mid-line words.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // for (const line of bytes.split(0x0a)) { ... }
    // ```
    for line in content.split(is_line_break) {
        // What: `line.strip_suffix(b"\r")` removes a trailing CR byte when present and returns the rest.
        // Why: A CRLF line still starts with the same seven marker characters.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const text = line.endsWith("\r") ? line.slice(0, -1) : line;
        // ```
        let text = line.strip_suffix(b"\r").unwrap_or(line);
        if marker_line(text, b"<<<<<<<") {
            state = 1;
        } else if state == 1 && marker_line(text, b"|||||||") {
            continue;
        } else if state == 1 && marker_line(text, b"=======") {
            state = 2;
        } else if state == 2 && marker_line(text, b">>>>>>>") {
            // What: A bare `return true;` exits early with the answer.
            // Why: One complete block is enough to call the source unsettled.
            return true;
        }
    }
    // What: `false` is the negative answer at the end of the scan.
    // Why: No complete marker block was seen.
    return false;
}

/// What:
///  Whether one byte separates lines in file text.
/// Why:
///  A named predicate lets `split` take a function path instead of a captureless closure.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function isLineBreak(byte: number): boolean { return byte === 0x0a; }
/// ```
fn is_line_break(byte: &u8) -> bool {
    // What: `*byte` reads the value the borrowed byte points at.
    // Why: `split` hands each byte by reference, and only LF starts a new line here.
    return *byte == b'\n';
}

/// What:
///  Whether a line starts with exactly seven marker characters followed by a label or line end.
/// Why:
///  Prose that happens to begin with the characters is not a marker line.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function markerLine(line: Uint8Array, marker: Uint8Array): boolean {
///   return startsWith(line, marker) && (line.length === 7 || isSpace(line[7]));
/// }
/// ```
fn marker_line(
    line: &[u8],
    marker: &[u8],
) -> bool {
    if !line.starts_with(marker) {
        return false;
    }
    if line.len() == marker.len() {
        return true;
    }
    // What: `line[marker.len()]` reads the byte right after the seven marker characters.
    // Why: Git writes a space before the branch label on the opening and closing lines.
    let next = line[marker.len()];
    return next == b' ' || next == b'\t';
}
