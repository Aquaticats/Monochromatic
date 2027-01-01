//! What:
//!  Where a Markdown text may be cut so that each part still reads by itself.
//! Why:
//!  A blank line outside a fenced code block ends a paragraph;
//! a cut anywhere else tears a rule or a code block in two.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! function overflowStartOffset(source: string, skipBytes: number): number | undefined
//! ```

/// What:
///  Check whether a single line opens or closes a Markdown fenced code block.
///  `&str` is a borrowed read-only UTF-8 slice (sibling:
/// owned `String`).
/// Why:
///  Blank lines inside a code fence are not paragraph boundaries and must not split a block.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function isFenceDelimiter(line: string): boolean {
///   const trimmed = line.trimStart();
///   return trimmed.startsWith('```') || trimmed.startsWith('~~~');
/// }
/// ```
pub(crate) fn is_fence_delimiter(line: &str) -> bool {
    let trimmed = line.trim_start();
    return trimmed.starts_with("```") || trimmed.starts_with("~~~");
}

/// What:
///  Check whether a line holds only whitespace and line endings.
/// Why:
///  Blank lines outside code fences mark clean paragraph breaks for chunk boundaries.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function isBlankLine(line: string): boolean { return line.trim().length === 0; }
/// ```
pub(crate) fn is_blank_line(line: &str) -> bool {
    return line.trim().is_empty();
}

/// What:
///  Find the byte offset in `source` where emitted chunks begin,
/// or `None` when `source` already fits within `skip_bytes`.
///  `Option<usize>` is "a byte offset or nothing" (TS:
/// `number | undefined`).
/// Why:
///  When `skip_bytes` falls inside a multi-line paragraph (for example a rule truncated at 24,000 bytes),
/// backing up to the start of that paragraph keeps the split rule intact in the first overflow file.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function overflowStartOffset(source: string, skipBytes: number): number | undefined
/// ```
pub(crate) fn overflow_start_offset(
    source: &str,
    skip_bytes: usize,
) -> Option<usize> {
    if skip_bytes == 0 {
        return Some(0);
    }
    if source.len() <= skip_bytes {
        return None;
    }
    // What: `&source.as_bytes()[..skip_bytes]` borrows the first `skip_bytes` raw UTF-8 bytes as a slice `&[u8]`.
    // Why: We scan for the last newline byte at or before `skip_bytes`, matching line-boundary truncation.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const prefixBytes = Buffer.from(source, 'utf8').subarray(0, skipBytes);
    // ```
    let bytes = source.as_bytes();
    let mut cut_newline: Option<usize> = None;
    let mut scan = skip_bytes;
    while scan > 0 {
        scan -= 1;
        if bytes[scan] == b'\n' {
            cut_newline = Some(scan);
            break;
        }
    }
    let Some(cut_pos) = cut_newline else {
        return Some(0);
    };
    let mut offset: usize = 0;
    let mut in_fence = false;
    let mut has_blank_before_cut = false;
    let mut last_was_blank = false;
    let mut paragraph_start: usize = 0;
    for line in source[..=cut_pos].split_inclusive('\n') {
        if is_fence_delimiter(line) {
            in_fence = !in_fence;
        }
        if !in_fence && is_blank_line(line) {
            has_blank_before_cut = true;
            last_was_blank = true;
            paragraph_start = offset + line.len();
        } else {
            last_was_blank = false;
        }
        offset += line.len();
    }
    if last_was_blank || !has_blank_before_cut {
        return Some(cut_pos + 1);
    }
    return Some(paragraph_start);
}
