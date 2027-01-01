//! What:
//!  How many following lines a value continues over after its key's line.
//! Why:
//!  A flow collection,
//!  a block scalar and a multi-line scalar or quoted value continue over lines that carry no key,
//!  so the walk skips them before it reads the next `key: value` line.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! function skipValue(lines: Line[], index: number, column: number, value: string): number;
//! ```

/// Import one physical line of a workflow file.
use crate::workflow_lines::Line;
/// Import the comment stripper the value extent reads.
use crate::workflow_lines::without_comment;
/// Import the walk state whose lines this step advances over.
use crate::workflow_walk_frames::Walker;

/// Value extents of one walk.
impl Walker<'_> {
    /// What:
    ///  Skip the lines a value continues over,
    ///  and return the index of the next line to read.
    /// Why:
    ///  A key that holds a flow collection or a scalar spanning several lines must not have its continuation lines
    ///  read as keys of their own.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// function skipValue(index: number, column: number, value: string): number;
    /// ```
    pub(crate) fn skip_value(
        &self,
        index: usize,
        column: usize,
        value: &str,
    ) -> usize {
        let visible: &str = without_comment(value);
        let mut next: usize = index + 1;
        if visible.is_empty() {
            return next;
        }
        let first: u8 = visible.as_bytes()[0];
        if first == b'[' || first == b'{' {
            let mut depth: i64 = 0;
            let mut cursor: usize = index;
            let mut text: &str = visible;
            loop {
                for byte in text.bytes() {
                    if byte == b'[' || byte == b'{' {
                        depth += 1;
                    } else if byte == b']' || byte == b'}' {
                        depth -= 1;
                    }
                }
                if depth <= 0 || cursor + 1 >= self.lines.len() {
                    break;
                }
                cursor += 1;
                text = self.lines[cursor].text;
            }
            return cursor + 1;
        }
        // Block scalars, multi-line plain scalars and multi-line quoted scalars all continue
        // over lines indented deeper than the key.
        while next < self.lines.len() {
            let line: &Line<'_> = &self.lines[next];
            if !line.is_skippable() && line.indent <= column {
                break;
            }
            next += 1;
        }
        return next;
    }
}
