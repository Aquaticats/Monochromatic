//! What:
//!  Element-level edits:
//! replace an element,
//! append a child,
//! remove an element,
//! and set an element's text.
//! Why:
//!  A rule that manages whole `<entry>` blocks needs these beside the attribute edits;
//! each one splices a rendered fragment (or nothing) into exactly the span it owns and re-parses the result.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! doc.appendChild(map, entry); doc.replaceElement(id, spec); doc.removeElement(id); doc.setText(id, 'x');
//! ```

/// What:
/// Import the text encoder.
/// Why:
/// `set_text` escapes its input.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { encodeText } from './coding';
/// ```
use crate::coding::encode_text;
/// What:
/// Import the document and handle types.
/// Why:
/// The edits extend the document and take handles.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { XmlDocument, XmlElementId } from './document';
/// ```
use crate::document::{
    XmlDocument,
    XmlElementId,
};
/// What:
/// Import the edit failure type.
/// Why:
/// Every refusal is one of its variants.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { XmlEditError } from './error';
/// ```
use crate::error::XmlEditError;
/// What:
/// Import the layout probes.
/// Why:
/// Inserted text copies line endings and indentation.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { detectEol, lineIndent, startsOwnLine } from './layout';
/// ```
use crate::layout::{
    blank_tail_end,
    detect_eol,
    detect_indent_unit,
    line_indent,
    line_start,
    starts_own_line,
};
/// What:
/// Import the emitter and its input type.
/// Why:
/// Appended and replacement elements are rendered,
/// not pasted.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { renderElement, type Layout, type XmlElementSpec } from './render';
/// ```
use crate::render::{
    Layout,
    XmlElementSpec,
    render_element,
};

/// What:
/// Add the element edits to the document.
/// Why:
/// They are operations on one parsed document.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class XmlDocument { replaceElement(...): XmlDocument; appendChild(...): XmlDocument }
/// ```
impl XmlDocument {
    /// What:
    ///  Replace a whole element,
    /// comments inside it included,
    /// with a freshly rendered description.
    /// Why:
    ///  This is the incumbent whole-entry behavior;
    /// prefer attribute edits when comments inside must survive.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// replaceElement(id: XmlElementId, spec: XmlElementSpec): XmlDocument;
    /// ```
    pub fn replace_element(
        &self,
        id: XmlElementId,
        spec: &XmlElementSpec,
    ) -> Result<XmlDocument, XmlEditError> {
        // What: Look up the element's span, returning `UnknownElement` when the handle is unknown.
        // Why: The old element's byte range is what gets replaced.
        let Some(span) = self.span(id) else {
            return Err(XmlEditError::UnknownElement);
        };
        // What: Detect the document's own indentation step as an owned String.
        // Why: The replacement is laid out with the same width as its siblings.
        let unit: String = detect_indent_unit(&self.source);
        // What: Build a layout struct (an object of borrowed fields); `unit: &unit` lends the String,
        // and `eol` and `base_indent` are borrowed slices.
        // Why: The renderer needs the line ending, indent width and starting indent to format markup.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const layout = { eol: detectEol(source), unit, baseIndent: lineIndent(source, span.start) };
        // ```
        let layout: Layout<'_> = Layout {
            eol: detect_eol(&self.source),
            unit: &unit,
            base_indent: line_indent(&self.source, span.start),
        };
        // What: Render the spec; the trailing `?` returns a render error as an edit error.
        // Why: The replacement markup is validated and escaped before splicing.
        let rendered: String = render_element(spec, &layout)?;
        // What: Splice the rendered text over the whole old element span.
        // Why: Everything outside the element keeps its exact bytes.
        return self.splice(span.start, span.end, &rendered);
    }

    /// What:
    ///  Append a rendered child after the parent's last content,
    /// on its own line when the parent is laid out over several lines.
    /// Why:
    ///  This is "insert before the last `</map>`":
    /// the new child copies its siblings' indentation and the document's line ending,
    /// and an empty or self-closing parent is expanded to hold it.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// appendChild(parent: XmlElementId, spec: XmlElementSpec): XmlDocument;
    /// ```
    pub fn append_child(
        &self,
        parent: XmlElementId,
        spec: &XmlElementSpec,
    ) -> Result<XmlDocument, XmlEditError> {
        // What: Look up the parent's record, or return `UnknownElement`.
        // Why: Its spans and children decide where the new child goes.
        let Some(data) = self.data(parent) else {
            return Err(XmlEditError::UnknownElement);
        };
        // What: Refuse a parent that already holds non-whitespace text.
        // Why: Adding an element beside text would change how mixed content reads.
        if data.has_text {
            // What: Copy the element's name into an owned String for the error.
            // Why: The error must not borrow from the document.
            let element: String = self.source[data.name.start..data.name.end].to_string();
            return Err(XmlEditError::MixedContent {
                element,
            });
        }
        // What: Three borrowed probes read the parent's indent, the document's indent step,
        // and the document's line ending; each `&self.source` lends the source text.
        // Why: The new child copies the surrounding layout instead of imposing its own.
        let parent_indent: &str = line_indent(&self.source, data.start_tag.start);
        let unit: String = detect_indent_unit(&self.source);
        let eol: &str = detect_eol(&self.source);
        // What: `format!` concatenates the parent indent and one more step into a new String.
        // Why: That is the default indent for a child on its own line.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // let childIndent = parentIndent + unit;
        // ```
        let mut child_indent: String = format!("{parent_indent}{unit}");
        // What: If the parent has children, look at the last one's start offset.
        // Why: A sibling that starts its own line shows the exact indent to copy.
        if let Some(last) = data.children.last() {
            // What: `last.0` reaches the handle's inner index; `self.elements[...]` indexes the arena.
            // Why: We need the sibling's start-tag byte offset.
            let last_start: usize = self.elements[last.0].start_tag.start;
            // What: When the sibling begins its own line, take its indentation as the child indent.
            // Why: The new child then lines up with its siblings.
            if starts_own_line(&self.source, last_start) {
                // What: `.to_string()` copies the borrowed indent into the owned String
                // because the default String above is assigned from it.
                // Why: The layout borrows `child_indent` later, so it must own its text.
                child_indent = line_indent(&self.source, last_start).to_string();
            }
        }
        // What: Package the three layout values into one borrowed struct.
        // Why: The renderer takes them as one argument.
        let layout: Layout<'_> = Layout {
            eol,
            unit: &unit,
            base_indent: &child_indent,
        };
        // What: Render the child description with that layout, propagating errors.
        // Why: The child markup is data rendered by the crate's emitter.
        let rendered: String = render_element(spec, &layout)?;
        // What: `let Some(end_tag) = ... else` handles a self-closing parent (no end tag).
        // Why: An empty parent has to be expanded into an open/close pair.
        let Some(end_tag) = data.end_tag else {
            // What: Borrow the parent's name from the source.
            // Why: The closing tag must name the same element.
            let name: &str = &self.source[data.name.start..data.name.end];
            // What: Find the point just before the self-closing `/>`.
            // Why: The expansion replaces the end of the start tag from there.
            let point: usize = XmlDocument::attribute_insertion_point(data);
            // What: Build the new open/child/close text with the document's line endings and indents.
            // Why: Expanding the parent should read like the rest of the document.
            let opened: String =
                format!(">{eol}{child_indent}{rendered}{eol}{parent_indent}</{name}>");
            // What: Splice that text over the tail of the start tag.
            // Why: `point` through the old start-tag end is replaced by `>` plus the child and end tag.
            return self.splice(point, data.start_tag.end, &opened);
        };
        // What: `let Some(content_end) = ... else` handles a parent with no content at all.
        // Why: An empty `<a></a>` gets the child block between its tags.
        let Some(content_end) = data.last_content_end else {
            // What: Build the child block with surrounding line breaks and indents.
            // Why: The result is laid out over several lines like the parent.
            let block: String = format!("{eol}{child_indent}{rendered}{eol}{parent_indent}");
            // What: Splice the block over the empty content between start and end tags.
            // Why: That inserts the child without touching the tags.
            return self.splice(data.start_tag.end, end_tag.start, &block);
        };
        // What: Slice the whitespace between the last content and the end tag.
        // Why: Whether it contains a line break decides how the child is placed.
        let tail: &str = &self.source[content_end..end_tag.start];
        // What: If the tail spans lines, insert on a new line before the end tag.
        // Why: A multi-line parent keeps one child per line.
        if tail.contains('\n') || tail.contains('\r') {
            return self.splice(
                content_end,
                content_end,
                &format!("{eol}{child_indent}{rendered}"),
            );
        }
        // What: Otherwise insert the rendered child inline at the content end.
        // Why: A single-line parent stays on one line.
        return self.splice(content_end, content_end, &rendered);
    }

    /// What:
    ///  Remove an element;
    /// when it owns its lines,
    /// its indentation and line break go with it.
    /// Why:
    ///  Leaving a blank indented line behind would make every removal visible as stray whitespace in a diff.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// removeElement(id: XmlElementId): XmlDocument;
    /// ```
    pub fn remove_element(
        &self,
        id: XmlElementId,
    ) -> Result<XmlDocument, XmlEditError> {
        // What: Look up the element's span, or return `UnknownElement`.
        // Why: The span is the range to remove.
        let Some(span) = self.span(id) else {
            return Err(XmlEditError::UnknownElement);
        };
        // What: `id.0 == 0` checks for the root, whose handle is always index zero.
        // Why: Removing the root would leave no document.
        if id.0 == 0 {
            return Err(XmlEditError::CannotRemoveRoot);
        }
        // What: `&& let Some(tail_end) = ...` is an if-let chain: both the line-ownership test
        // and finding the trailing blank run must succeed before the block runs.
        // Why: Only a whole-line element takes its indentation and line break with it.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (startsOwnLine(source, span.start)) {
        //   const tailEnd = blankTailEnd(source, span.end);
        //   if (tailEnd !== undefined) return this.splice(lineStart(source, span.start), tailEnd, '');
        // }
        // ```
        if starts_own_line(&self.source, span.start)
            && let Some(tail_end) = blank_tail_end(&self.source, span.end)
        {
            // What: Splice from the line start through the trailing line break.
            // Why: Removing that whole range leaves no blank indented line behind.
            return self.splice(line_start(&self.source, span.start), tail_end, "");
        }
        // What: Otherwise remove only the element's own bytes.
        // Why: Text or siblings share its line, so their spacing must remain.
        return self.splice(span.start, span.end, "");
    }

    /// What:
    ///  Replace an element's character data with `text`,
    /// escaped.
    /// Why:
    ///  Text-only elements such as `<name>x</name>` are the other value-bearing shape besides attributes.
    ///  Elements with children,
    /// comments or instructions are refused because replacing their content would silently drop them.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// setText(id: XmlElementId, text: string): XmlDocument;
    /// ```
    pub fn set_text(
        &self,
        id: XmlElementId,
        text: &str,
    ) -> Result<XmlDocument, XmlEditError> {
        // What: Look up the element's record, or return `UnknownElement`.
        // Why: The record says whether the element is safe to edit as text.
        let Some(data) = self.data(id) else {
            return Err(XmlEditError::UnknownElement);
        };
        // What: Borrow the element's name from the source.
        // Why: Error messages and a self-closing expansion need it.
        let name: &str = &self.source[data.name.start..data.name.end];
        // What: Refuse an element that has child elements or other markup.
        // Why: Replacing its content would silently drop those children or comments.
        if !data.children.is_empty() || data.has_other_markup {
            // What: Copy the name into an owned String for the error.
            // Why: The error value must not borrow from the document.
            return Err(XmlEditError::MixedContent {
                element: name.to_string(),
            });
        }
        // What: Escape the new text; the trailing `?` returns an encoding error.
        // Why: Text with `&`, `<` or carriage return must be written as references.
        let encoded: String = encode_text(text)?;
        // What: `let Some(end_tag) = ... else` handles a self-closing element.
        // Why: `<a/>` has to become `<a>text</a>`.
        let Some(end_tag) = data.end_tag else {
            // What: Find where the self-closing tag's `/>` begins.
            // Why: The new open/content/close text replaces the tail from there.
            let point: usize = XmlDocument::attribute_insertion_point(data);
            // What: Build `>encoded</name>` and splice it over the old tag ending.
            // Why: The result keeps the original attributes and gains the text.
            return self.splice(point, data.start_tag.end, &format!(">{encoded}</{name}>"));
        };
        // What: Replace everything between the start tag end and the end tag start.
        // Why: That range is the element's old character data.
        return self.splice(data.start_tag.end, end_tag.start, &encoded);
    }
}
