//! What:
//! Finds one ANSI style sequence at the start of prompt text.
//! Why:
//! The renderer writes colour and boldness as ANSI SGR escape sequences,
//! and both layout and each shell must treat those bytes as covering no columns.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // style_sequence_in_prompt_text.ts
//! export function styleSequenceLength(text: string): number | undefined;
//! ```

/// What:
/// `fn style_sequence_length(text: &str) -> Option<usize>` returns the byte length
/// of one Select Graphic Rendition (SGR) sequence that starts at byte 0 of `text`,
/// or `None` when `text` does not start with one.
/// `&str` is a borrowed text slice (sibling:
/// `String`,
/// which owns its bytes);
/// it is borrowed because only the length of a prefix is asked for.
/// `Option<usize>` is either a byte count or nothing;
/// `usize` is used because slicing text takes a byte index (siblings:
/// `u32`,
/// `u64`);
/// its sibling `Option<u32>` would need a conversion at every slice.
/// Why:
/// The renderer's only raw escape bytes are SGR styles it wrote itself:
/// everything untrusted passed `visible` first.
/// Layout measures the characters between these sequences,
/// and each shell's encoder marks exactly these sequences as non-printing.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function styleSequenceLength(text: string): number | undefined {
///   if (!text.startsWith('\x1b[')) return undefined;
///   let index = 2;
///   while (index < text.length) {
///     const c = text[index];
///     if (c === 'm') return index + 1;
///     if (!/[0-9;:]/.test(c)) return undefined;
///     index += 1;
///   }
///   return undefined;
/// }
/// ```
pub fn style_sequence_length(text: &str) -> Option<usize> {
    // `text.as_bytes()` borrows the text's UTF-8 bytes without copying them.
    let bytes: &[u8] = text.as_bytes();
    // `bytes.first()` borrows the first byte; `matches!` asks whether it is ESC (0x1b).
    // Why:
    // Every ANSI escape sequence starts with ESC, so any other text needs no scan.
    if !matches!(bytes.first(), Some(0x1b)) {
        // What: `None` is the absent result of `Option`.
        // Why: Text that does not start with ESC is not one of our style sequences.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return undefined;
        // ```
        return None;
    }
    // `bytes.get(1)` borrows the second byte; `matches!` asks whether it is `[`.
    // Why:
    // Our renderer writes only CSI SGR sequences, whose second byte is `[`.
    if !matches!(bytes.get(1), Some(b'[')) {
        // `None` means this ESC starts no sequence this function knows.
        return None;
    }
    // `2` is the index just after the two-byte `ESC [` introducer.
    // `usize` is the type byte indices use (siblings: `u32`, `u64`).
    // Why:
    // The loop reads parameter bytes from here to the final `m`.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // let index = 2;
    // ```
    let mut index: usize = 2;
    // `while index < bytes.len()` walks the bytes after the introducer.
    // Why:
    // Digits, semicolons and colons are parameter bytes; the first `m` ends the sequence.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // while (index < text.length) { ... }
    // ```
    while index < bytes.len() {
        // What:
        // `match bytes[index]` picks one byte at the current index.
        // `b'm'` ends an SGR sequence;
        // `b'0'..=b'9'`, `b';'` and `b':'` continue its parameters.
        // Why:
        // Only a complete SGR sequence is treated as non-printing;
        // any other byte means this is not one.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // switch (bytes[index]) {
        //   case 0x6d: return index + 1;
        //   case ...digits: case 0x3b: case 0x3a: index++; continue;
        //   default: return undefined;
        // }
        // ```
        match bytes[index] {
            b'm' => {
                // What:
                // `index + 1` is the byte count through `m`;
                // `Some(...)` wraps it as the present case of `Option`.
                // Why:
                // `&text[..length]` then gives the whole style sequence.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // return index + 1;
                // ```
                return Some(index + 1);
            }
            b'0'..=b'9' | b';' | b':' => {
                // What: `index += 1` moves to the next byte of the parameters.
                // Why: This byte belongs to the sequence and is not its end.
                index += 1;
            }
            _other => {
                // What: `None` means this ESC is not an SGR sequence.
                // Why: Unrecognized sequences must not be skipped as zero-width.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // return undefined;
                // ```
                return None;
            }
        }
    }
    // What: `None` means the text ended before a final `m`.
    // Why: An incomplete sequence is not one the renderer wrote.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return undefined;
    // ```
    return None;
}
