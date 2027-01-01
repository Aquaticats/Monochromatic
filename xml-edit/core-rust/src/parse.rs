//! What:
//!  The iterative XML parser:
//! prolog,
//! one element tree built with an explicit stack,
//! then the epilog.
//! Why:
//!  A recursive-descent parser would use call-stack depth proportional to element nesting;
//! an explicit `Vec` of open elements keeps the stack constant and the whole parse one linear pass over the source.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! export function parseXml(source: string): XmlDocument;
//! ```

/// What:
/// Import the whitespace test.
/// Why:
/// Whitespace-only text is not content.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { isXmlSpace } from './chars';
/// ```
use crate::chars::is_xml_space;
/// What:
/// Import the text decoder.
/// Why:
/// Element text is validated and decoded as it is scanned.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { decodeText } from './coding';
/// ```
use crate::coding::decode_text;
/// What:
/// Import the document model types.
/// Why:
/// The parser builds them.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { ElementData, XmlDocument, XmlElementId, XmlSpan } from './document';
/// ```
use crate::document::{
    ElementData,
    XmlDocument,
    XmlElementId,
    XmlSpan,
};
/// What:
/// Import the parse failure type.
/// Why:
/// Every rejection is positioned.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { XmlParseError } from './error';
/// ```
use crate::error::XmlParseError;
/// What:
/// Import the scanner and its start-tag result.
/// Why:
/// The parser drives the scanner construct by construct.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Scanner, type StartTag } from './scan';
/// ```
use crate::scan::{
    Scanner,
    StartTag,
};

/// What:
/// Record that a non-element child node ended at `end` inside the element at the top of the stack.
/// Why:
/// Insertions place new children after the last real content,
/// so each parser branch reports where it stopped.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function noteContent(elements: ElementData[], parent: number, end: number): void;
/// ```
fn note_content(
    elements: &mut [ElementData],
    parent: usize,
    end: usize,
) {
    // What: `elements[parent]` indexes the arena mutably, and `Some(end)` wraps the offset
    // in the present variant of `Option` (TS `number | undefined`).
    // Why: Later insertions need to know where the last real content ended.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // elements[parent].lastContentEnd = end;
    // ```
    elements[parent].last_content_end = Some(end);
}

/// What:
/// Skip the prolog (BOM,
/// declaration,
/// comments,
/// processing instructions) and return the root's offset.
/// Why:
/// Before the root only those constructs and whitespace are well-formed;
/// a DOCTYPE is out of scope.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function parseProlog(scanner: Scanner): number;
/// ```
fn parse_prolog(scanner: &mut Scanner<'_>) -> Result<(), XmlParseError> {
    // What: If the document opens with a declaration, scan it; `?` propagates a failure.
    // Why: A declaration is only legal at the very start.
    if scanner.at_declaration() {
        scanner.scan_declaration()?;
    }
    loop {
        // What: Skip whitespace between prolog constructs.
        // Why: Spaces, tabs and line breaks are allowed before the root.
        scanner.skip_spaces();
        if scanner.starts_with("<!--") {
            // What: Scan a comment; `?` propagates any error.
            // Why: Comments are allowed in the prolog.
            scanner.scan_comment()?;
        } else if scanner.starts_with("<?") {
            // What: Scan a processing instruction; `?` propagates any error.
            // Why: Processing instructions other than `xml` are allowed in the prolog.
            scanner.scan_processing_instruction()?;
        } else if scanner.starts_with("<!") {
            // What: Reject a markup declaration such as `<!DOCTYPE`.
            // Why: The supported grammar excludes them.
            return Err(scanner.fail(
                scanner.offset,
                "DOCTYPE and other markup declarations are outside the supported XML grammar",
            ));
        } else if scanner.peek(0) == Some(b'<') {
            // What: A `<` that is not a comment, instruction or declaration starts the root.
            // Why: The prolog is over.
            return Ok(());
        } else if scanner.peek(0).is_none() {
            // What: No unread byte remains.
            // Why: A document with no root element is malformed.
            return Err(scanner.fail(scanner.offset, "the document has no root element"));
        } else {
            // What: Any other byte before the root is text.
            // Why: XML forbids character data outside the root.
            return Err(scanner.fail(
                scanner.offset,
                "text is not allowed before the root element",
            ));
        }
    }
}

/// What:
/// Check that only whitespace,
/// comments and processing instructions follow the root element.
/// Why:
/// A second root element or stray text after the root makes the document malformed.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function parseEpilog(scanner: Scanner): void;
/// ```
fn parse_epilog(scanner: &mut Scanner<'_>) -> Result<(), XmlParseError> {
    loop {
        // What: Skip whitespace after the root.
        // Why: Trailing spaces and line breaks are legal.
        scanner.skip_spaces();
        if scanner.peek(0).is_none() {
            // What: End of input after the root is success.
            // Why: The document is complete.
            return Ok(());
        } else if scanner.starts_with("<!--") {
            // What: Scan a trailing comment, propagating errors.
            // Why: Comments may follow the root.
            scanner.scan_comment()?;
        } else if scanner.starts_with("<?") {
            // What: Scan a trailing processing instruction, propagating errors.
            // Why: Processing instructions may follow the root.
            scanner.scan_processing_instruction()?;
        } else {
            // What: Refuse anything else, including a second root.
            // Why: Only comments, instructions and whitespace are allowed here.
            return Err(scanner.fail(
                scanner.offset,
                "only comments and whitespace may follow the root element",
            ));
        }
    }
}

/// What:
/// Append a freshly scanned start tag to the arena and link it to its parent.
/// Why:
/// Ids are the arena indices,
/// so pushing in start-tag order makes every subtree a contiguous id range.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function openElement(elements: ElementData[], stack: number[], tag: StartTag, start: number): number;
/// ```
fn open_element(
    elements: &mut Vec<ElementData>,
    stack: &[usize],
    tag: StartTag,
    start: usize,
) -> usize {
    // What: The new element's id is the current arena length.
    // Why: Push order is document order, so ids run from zero upward.
    let id: usize = elements.len();
    // What: `Option<XmlElementId>` starts as `None` (TS `undefined`); the stack may be empty for the root.
    // Why: Only the root has no parent.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // let parent: XmlElementId | undefined = undefined;
    // ```
    let mut parent: Option<XmlElementId> = None;
    // What: `stack.last()` borrows the top of the stack in `Some`; `*index` dereferences the borrowed
    // number so it can be wrapped in the handle type.
    // Why: The top open element becomes this element's parent.
    if let Some(index) = stack.last() {
        parent = Some(XmlElementId(*index));
    }
    // What: Push the new element record with almost every optional field absent:
    // `end_tag: None`, `last_content_end: None`, `Vec::new()` and `String::new()` are empty collections.
    // Why: The parser fills those in as it scans the element's content.
    elements.push(ElementData {
        name: tag.name,
        start_tag: XmlSpan {
            start,
            end: tag.end,
        },
        end_tag: None,
        parent,
        children: Vec::new(),
        attributes: tag.attributes,
        subtree_end: id,
        text: String::new(),
        has_text: false,
        has_other_markup: false,
        last_content_end: None,
    });
    // What: When a parent exists, append this new id to its children list.
    // Why: Child order in the tree follows document order.
    if let Some(parent_id) = parent {
        elements[parent_id.0].children.push(XmlElementId(id));
    }
    // What: Return the newly assigned id.
    // Why: The caller may push it onto the open-element stack.
    return id;
}

/// What:
/// Parse the element tree starting at the root's `<`,
/// using an explicit stack of open element ids.
/// Why:
/// This is the single pass that checks tag matching,
/// text,
/// comments,
/// CDATA and nesting.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function parseTree(scanner: Scanner): ElementData[];
/// ```
fn parse_tree(scanner: &mut Scanner<'_>) -> Result<Vec<ElementData>, XmlParseError> {
    // What: `Vec::new()` makes an empty growable list: one for elements and one for open ids.
    // Why: The explicit stack replaces recursion, so nesting depth does not grow the call stack.
    let mut elements: Vec<ElementData> = Vec::new();
    let mut stack: Vec<usize> = Vec::new();
    loop {
        // What: Remember the offset before reading the next construct.
        // Why: Errors report where the construct began.
        let at: usize = scanner.offset;
        // What: `stack.last().copied()` gets the top id copied out of the borrowed Option;
        // `else` runs for an empty stack.
        // Why: The first iteration has no open element.
        let Some(parent) = stack.last().copied() else {
            // No open element: this is the root's start tag.
            // What: Scan the root tag; `?` propagates errors.
            // Why: Every document opens with one root start tag.
            let tag: StartTag = scanner.scan_start_tag()?;
            let self_closing: bool = tag.self_closing;
            let id: usize = open_element(&mut elements, &stack, tag, at);
            if self_closing {
                // What: A self-closing root ends the tree immediately.
                // Why: No end tag will close it.
                return Ok(elements);
            }
            // What: Push the root id onto the open stack.
            // Why: Its content and end tag come next.
            stack.push(id);
            continue;
        };
        if scanner.peek(0).is_none() {
            // What: End of input while an element is still open.
            // Why: That element is missing its end tag.
            let open_at: usize = elements[parent].start_tag.start;
            return Err(scanner.fail(open_at, "this element is never closed by an end tag"));
        }
        if scanner.starts_with("</") {
            // What: Step past `</` and read the end-tag name, propagating errors.
            // Why: The name must match the open element.
            scanner.offset += 2;
            let name: XmlSpan = scanner.scan_name("an element name after </")?;
            scanner.skip_spaces();
            // What: Require (`!= Some(b'>')`) a closing `>` right after the name.
            // Why: End tags end with `>`.
            if scanner.peek(0) != Some(b'>') {
                return Err(scanner.fail(scanner.offset, "expected > to finish this end tag"));
            }
            scanner.offset += 1;
            // What: Borrow the open element's name span to compare against the end tag's name.
            // Why: A mismatch is malformed XML.
            let open: XmlSpan = elements[parent].name;
            if scanner.source[name.start..name.end] != scanner.source[open.start..open.end] {
                // What: Build the mismatch message with both names and the opening offset.
                // Why: The caller needs to locate the unclosed tag.
                let message: String = format!(
                    "end tag </{}> does not match the start tag <{}> opened at byte offset {}",
                    &scanner.source[name.start..name.end],
                    &scanner.source[open.start..open.end],
                    open.start - 1
                );
                return Err(scanner.fail(at, &message));
            }
            // What: Record the end-tag span wrapped in `Some`.
            // Why: The element now knows its full extent.
            elements[parent].end_tag = Some(XmlSpan {
                start: at,
                end: scanner.offset,
            });
            // What: The last element in this subtree is the most recent arena entry.
            // Why: Ids are pre-order, so the subtree is the contiguous range through that id.
            elements[parent].subtree_end = elements.len() - 1;
            // What: Pop the closed element off the open stack.
            // Why: Its parent is now the top again.
            stack.pop();
            // What: If a grandparent remains, note that a real child ended here; otherwise the root
            // just closed and the tree is complete.
            // Why: The parent needs to know where its last content ended.
            if let Some(grandparent) = stack.last().copied() {
                note_content(&mut elements, grandparent, scanner.offset);
            } else {
                return Ok(elements);
            }
        } else if scanner.starts_with("<!--") {
            // What: Scan a comment, propagating errors.
            // Why: Comments are recorded as other markup.
            scanner.scan_comment()?;
            elements[parent].has_other_markup = true;
            note_content(&mut elements, parent, scanner.offset);
        } else if scanner.starts_with("<![CDATA[") {
            // What: Scan a CDATA section; the tuple pattern ignores the whole span and binds the content span.
            // Why: CDATA is literal character data.
            let (_, content): (XmlSpan, XmlSpan) = scanner.scan_cdata()?;
            // What: Borrow the raw CDATA slice as a string, then copy it into the parent's text.
            // Why: CDATA is literal text with no entities to decode.
            let content_text: &str = &scanner.source[content.start..content.end];
            elements[parent].text.push_str(content_text);
            // What: Scan the CDATA bytes for any non-whitespace character.
            // Why: Whitespace-only CDATA is layout, not content, so the field contract stays true.
            let mut has_visible: bool = false;
            for byte in content_text.bytes() {
                if !is_xml_space(byte) {
                    has_visible = true;
                    break;
                }
            }
            // What: Record text and content end only when a visible character appeared.
            // Why: Mixed-content refusal and insertion placement depend on real content.
            if has_visible {
                elements[parent].has_text = true;
                note_content(&mut elements, parent, scanner.offset);
            }
        } else if scanner.starts_with("<?") {
            // What: Scan a processing instruction, propagating errors.
            // Why: Instructions count as other markup in the parent.
            scanner.scan_processing_instruction()?;
            elements[parent].has_other_markup = true;
            note_content(&mut elements, parent, scanner.offset);
        } else if scanner.starts_with("<!") {
            // What: Refuse any other markup declaration.
            // Why: The supported grammar excludes DOCTYPE and similar constructs.
            return Err(scanner.fail(
                at,
                "this markup declaration is outside the supported XML grammar",
            ));
        } else if scanner.peek(0) == Some(b'<') {
            // What: Scan a nested start tag, propagating errors, and open its element.
            // Why: A `<` that is not a closer or other construct starts a child.
            let tag: StartTag = scanner.scan_start_tag()?;
            let self_closing: bool = tag.self_closing;
            let end: usize = tag.end;
            let id: usize = open_element(&mut elements, &stack, tag, at);
            if self_closing {
                // What: A self-closing child counts as content ending at its start tag end.
                // Why: The parent can insert later children after it.
                note_content(&mut elements, parent, end);
            } else {
                // What: Otherwise push the child so its own content is parsed next.
                // Why: The child is now the top open element.
                stack.push(id);
            }
        } else {
            // What: Read text up to the next `<` or end of input.
            // Why: Character data runs until markup starts.
            let length: usize = scanner.source[at..]
                .find('<')
                .unwrap_or(scanner.source.len() - at);
            // What: Slice the raw text and decode references with `match`,
            // turning a decoding failure into a positioned parse error.
            // Why: Entities must be resolved and illegal characters refused.
            let raw: &str = &scanner.source[at..at + length];
            let decoded: String = match decode_text(raw) {
                Ok(text) => text,
                Err(error) => return Err(scanner.fail(at + error.offset, &error.message)),
            };
            // What: Append decoded text and advance the cursor past the raw slice.
            // Why: Text belongs to the top open element.
            elements[parent].text.push_str(&decoded);
            scanner.offset = at + length;
            // What: Look for any non-whitespace byte in the raw slice.
            // Why: Whitespace-only text is layout, not content.
            let mut has_visible: bool = false;
            for byte in raw.bytes() {
                if !is_xml_space(byte) {
                    has_visible = true;
                    break;
                }
            }
            if has_visible {
                // What: Remember that the element holds text and where it ended.
                // Why: Mixed-content checks and insertions depend on this.
                elements[parent].has_text = true;
                note_content(&mut elements, parent, scanner.offset);
            }
        }
    }
}

/// What:
///  Parse XML text into a document,
/// or explain exactly where and why it is malformed or out of scope.
/// Why:
///  This is the only constructor of [`XmlDocument`],
/// so holding one proves the text passed every check:
///  one root,
/// matching tags,
/// unique attributes,
/// resolvable references,
/// legal characters,
/// no DOCTYPE.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export function parseXml(source: string): XmlDocument; // throws XmlParseError
/// ```
pub fn parse_xml(source: &str) -> Result<XmlDocument, XmlParseError> {
    // What: Check for a leading byte order mark (U+FEFF).
    // Why: A UTF-8 BOM is three bytes and is skipped before parsing but kept in the source.
    let has_bom: bool = source.starts_with('\u{FEFF}');
    // What: Build the scanner cursor over the borrowed source; `if has_bom { 3 } else { 0 }`
    // is a conditional expression (TS ternary) giving the first offset to read.
    // Why: The parser starts after the BOM when one exists.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const scanner = { source, offset: hasBom ? 3 : 0 };
    // ```
    let mut scanner: Scanner<'_> = Scanner {
        source,
        offset: if has_bom { 3 } else { 0 },
    };
    // What: Parse prolog, tree and epilog in order; each `?` returns early on a parse error,
    // and `&mut scanner` lends the scanner mutably so its offset can advance.
    // Why: XML has these three regions in sequence.
    parse_prolog(&mut scanner)?;
    let elements: Vec<ElementData> = parse_tree(&mut scanner)?;
    parse_epilog(&mut scanner)?;
    // What: `.to_string()` allocates an owned copy of the borrowed source for the document.
    // Why: The returned document must own its text past the caller's `source`.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return new XmlDocument(source, elements, hasBom);
    // ```
    return Ok(XmlDocument {
        source: source.to_string(),
        elements,
        has_bom,
    });
}
