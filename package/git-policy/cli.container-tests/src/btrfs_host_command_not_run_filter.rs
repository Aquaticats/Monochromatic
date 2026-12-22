//! What:
//!  The real-time line filter that collects `CONTROL NOT RUN` lines from a
//!  child's output chunks without changing the bytes teed to the caller.
//! Why:
//!  The TypeScript wrapper appends each chunk's lossy UTF-8 text to a pending
//!  line buffer and keeps every complete line holding the marker, then checks
//!  the unfinished tail at end of stream.
//!  This module holds that state machine so tests can feed split chunks,
//!  invalid UTF-8 and unfinished lines without starting a child.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const buffer = { pending: '' };
//! for await (const chunk of stream) {
//!   buffer.pending += String(chunk);
//!   while ((newlineAt = buffer.pending.indexOf('\n')) !== -1) {
//!     const line = buffer.pending.slice(0, newlineAt);
//!     buffer.pending = buffer.pending.slice(newlineAt + 1);
//!     if (line.includes(CONTROL_NOT_RUN_MARK)) keep(line);
//!   }
//! }
//! if (buffer.pending.includes(CONTROL_NOT_RUN_MARK)) keep(buffer.pending);
//! ```

/// Import the shared marker constant every control line carries.
///
/// What:
///  `CONTROL_NOT_RUN_MARK` is the same literal the summary reader uses;
///  the sibling local literal could drift from the reader.
/// Why:
///  the filter and summary must agree on what names a control not run.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { CONTROL_NOT_RUN_MARK } from './native-rented-gate-summary.ts';
/// ```
use crate::rented_options_not_run_controls::CONTROL_NOT_RUN_MARK;

/// The pending text of one child stream and the marker lines completed from it.
///
/// What:
///  `BtrfsHostCommandNotRunFilter` owns the unfinished line text as a `String`
///  because a chunk can split a line between two reads;
///  the sibling a stateless function could not keep that split tail.
/// Why:
///  each stream has its own pending line while both streams are teed together.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class NotRunFilter { pending = ''; pushChunk(chunk): string[]; finish(): string | undefined; }
/// ```
#[derive(Debug, Default)]
pub struct BtrfsHostCommandNotRunFilter {
    /// The tail after the last newline seen so far.
    pending: String,
}

/// Methods that feed chunks and close one stream's filter.
///
/// What:
///  `new` starts an empty pending buffer,
///  `push_chunk` adds one chunk's text and returns completed marker lines,
///  `finish` returns the unfinished tail when it holds the marker;
///  the sibling `push_text` would duplicate the byte decoding rule.
/// Why:
///  the runner calls one method per read and one at end of stream.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const filter = new NotRunFilter();
/// const lines = filter.pushChunk(chunk);
/// const tail = filter.finish();
/// ```
impl BtrfsHostCommandNotRunFilter {
    /// Build a filter whose pending line is empty.
    ///
    /// What:
    ///  returns a struct with `String::new()`,
    ///  the sibling `Default::default()` is the same but less explicit in callers.
    /// Why:
    ///  each stream starts its own empty pending line.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// const filter = { pending: '' };
    /// ```
    pub fn new() -> Self {
        // What: create the empty pending text.
        // Why:  no chunk has arrived yet.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return { pending: '' };
        // ```
        return Self {
            pending: String::new(),
        };
    }

    /// Add one chunk's bytes and answer the complete marker lines.
    ///
    /// What:
    ///  `chunk` is borrowed because the bytes are also written to the caller's
    ///  target unchanged;
    ///  the sibling taking `Vec<u8>` would consume what the tee still needs.
    ///  Decoding uses lossy UTF-8 per chunk as Node's `String(chunk)` does,
    ///  and every newline completes one line.
    /// Why:
    ///  the TypeScript scans complete lines as each chunk arrives and leaves the
    ///  tail pending for the next chunk.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// filter.pending += String(chunk);
    /// const lines = [];
    /// while ((newlineAt = filter.pending.indexOf('\n')) !== -1) {
    ///   const line = filter.pending.slice(0, newlineAt);
    ///   filter.pending = filter.pending.slice(newlineAt + 1);
    ///   if (line.includes(CONTROL_NOT_RUN_MARK)) lines.push(line);
    /// }
    /// return lines;
    /// ```
    pub fn push_chunk(
        &mut self,
        chunk: &[u8],
    ) -> Vec<String> {
        // What: decode this chunk lossily and append it to the unfinished line.
        // Why:  Node converts each Buffer chunk to text with UTF-8 replacement
        //       before appending it to the same pending string.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const text = String(chunk);
        // this.pending += text;
        // ```
        let text: std::borrow::Cow<'_, str> = String::from_utf8_lossy(chunk);
        self.pending.push_str(text.as_ref());
        // What: collect every complete marker line and advance past its newline.
        // Why:  a chunk may hold several lines and a newline may sit mid-line.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const found = [];
        // let start = 0;
        // while ((newlineAt = this.pending.indexOf('\n', start)) !== -1) {
        //   const line = this.pending.slice(start, newlineAt);
        //   if (line.includes(CONTROL_NOT_RUN_MARK)) found.push(line);
        //   start = newlineAt + 1;
        // }
        // ```
        let mut found: Vec<String> = Vec::new();
        let mut start: usize = 0;
        // What: find each newline in the pending buffer from the last cut.
        // Why:  advancing start keeps the scan linear over this chunk's text.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // while (this.pending.indexOf('\n', start) !== -1) { ... }
        // ```
        while let Some(relative) = self.pending[start..].find('\n') {
            let end: usize = start.saturating_add(relative);
            // What: read one line without its newline.
            // Why:  the marker check reads the line text only.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const line = this.pending.slice(start, end);
            // ```
            let line: &str = &self.pending[start..end];
            // What: keep the line when it holds the not-run marker.
            // Why:  the summary later parses marker kind and control name.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // if (line.includes(CONTROL_NOT_RUN_MARK)) found.push(line);
            // ```
            if line.contains(CONTROL_NOT_RUN_MARK) {
                found.push(line.to_owned());
            }
            // What: continue scanning after this line's newline.
            // Why:  the newline itself belongs to no line.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // start = end + 1;
            // ```
            start = end.saturating_add(1);
        }
        // What: remove the consumed prefix, keeping the unfinished tail.
        // Why:  the next chunk appends to that tail without rescanning old lines.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // this.pending = this.pending.slice(start);
        // ```
        if start > 0 {
            self.pending.drain(..start);
        }
        // What: return the complete marker lines found in this chunk.
        // Why:  the runner appends them to the shared not-run line list.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return found;
        // ```
        return found;
    }

    /// Close the stream and answer its unfinished marker line when it has one.
    ///
    /// What:
    ///  returns `Option<String>` because the tail may hold no marker;
    ///  the sibling returning `Vec<String>` would wrap zero or one value.
    ///  The pending buffer is cleared in both cases after the call.
    /// Why:
    ///  the TypeScript checks the remaining pending text once at stream end.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// if (filter.pending.includes(CONTROL_NOT_RUN_MARK)) keep(filter.pending);
    /// filter.pending = '';
    /// ```
    pub fn finish(&mut self) -> Option<String> {
        // What: report the unfinished tail when it contains the marker.
        // Why:  a child can end without a trailing newline.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (this.pending.includes(CONTROL_NOT_RUN_MARK)) return this.pending;
        // ```
        if self.pending.contains(CONTROL_NOT_RUN_MARK) {
            // What: move the pending text out so a second finish sees nothing.
            // Why:  the runner calls finish once per stream.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const tail = this.pending; this.pending = ''; return tail;
            // ```
            return Some(std::mem::take(&mut self.pending));
        }
        // What: drop a tail that names no control.
        // Why:  the filter has no more bytes to receive.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // this.pending = ''; return undefined;
        // ```
        self.pending.clear();
        return None;
    }
}
