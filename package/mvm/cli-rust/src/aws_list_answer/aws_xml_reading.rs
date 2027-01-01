//! What:
//!     Parses Amazon Query XML answers into a bounded tree of elements,
//!     decodes only the five XML entities and numeric references,
//!     and reads an error's code and message out of a refusal body.
//! Why:
//!     The listing reads regions and instances from XML and keeps today's XML refusal words
//!     without expanding document-type entities.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // package/mvm/cli/src/backend/aws/aws-answer-text.ts and aws-refusal-parser.ts
//! ```

/// Import quick-xml's reader and event types.
/// What:
///     `Reader` walks one XML document and `Event` names each start,
/// end,
/// empty element or text run.
///     Its sibling the DOM keeps the whole tree in memory while parsing.
/// Why:
///     The answer is built into the small element tree the listing reads,
/// with a depth bound.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { XMLParser, XMLValidator } from 'fast-xml-parser';
/// ```
use quick_xml::{
    Reader,
    events::Event,
};

/// Deepest element nesting one answer may have.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const DEEPEST_ELEMENT_LEVEL = 64;
/// ```
const DEEPEST_ELEMENT_LEVEL: usize = 64;

/// Highest Unicode code point a numeric reference may name.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const MAX_UNICODE_CODE_POINT = 1_114_111;
/// ```
const MAX_UNICODE_CODE_POINT: u32 = 1_114_111;

/// One parsed XML element with its direct text and child elements.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type XmlElement = { tag: string; text: string; children: XmlElement[] };
/// ```
pub(crate) struct XmlElement {
    /// Element tag name without attributes.
    pub(crate) tag: String,
    /// Direct text of this element,
    /// entities decoded,
    /// not its children's text.
    pub(crate) text: String,
    /// Child elements in document order.
    pub(crate) children: Vec<XmlElement>,
}

/// One element being collected while its closing tag is still ahead.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type OpenElement = { tag: string; text: string; children: XmlElement[] };
/// ```
struct OpenElement {
    /// Element tag name.
    tag: String,
    /// Direct text collected so far.
    text: String,
    /// Child elements collected so far.
    children: Vec<XmlElement>,
}

/// The error sentence for an answer that is not the XML expected.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const notXml = (what) => `aws ${what} printed something that is not XML`;
/// ```
pub(crate) fn not_xml(what: &str) -> String {
    return format!("aws {what} printed something that is not XML");
}

/// Decode the five XML entities and numeric references,
/// refusing any other.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function decodeXmlEntities({ text, what }): string { ... }
/// ```
fn decode_xml_entities(
    text: &str,
    what: &str,
) -> Result<String, String> {
    let mut out: String = String::new();
    let mut rest: &str = text;
    loop {
        let Some(start) = rest.find('&') else {
            out.push_str(rest);
            return Ok(out);
        };
        out.push_str(&rest[..start]);
        let after: &str = &rest[start + 1..];
        let Some(end) = after.find(';') else {
            return Err(not_xml(what));
        };
        let body: &str = &after[..end];
        if let Some(number) = body.strip_prefix('#') {
            let (digits, radix): (&str, u32) = if let Some(hex) = number.strip_prefix('x') {
                (hex, 16)
            } else if let Some(hex) = number.strip_prefix('X') {
                (hex, 16)
            } else {
                (number, 10)
            };
            let Ok(code) = u32::from_str_radix(digits, radix) else {
                return Err(not_xml(what));
            };
            if code > MAX_UNICODE_CODE_POINT {
                return Err(not_xml(what));
            }
            let Some(character) = char::from_u32(code) else {
                return Err(not_xml(what));
            };
            out.push(character);
        } else {
            let replacement: &str = match body {
                "amp" => "&",
                "apos" => "'",
                "gt" => ">",
                "lt" => "<",
                "quot" => "\"",
                _ => return Err(not_xml(what)),
            };
            out.push_str(replacement);
        }
        rest = &after[end + 1..];
    }
}

/// Attach one completed element to its parent or as the root.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function attachElement(element, stack, root) { ... }
/// ```
fn attach_element(
    element: XmlElement,
    stack: &mut [OpenElement],
    root: &mut Option<XmlElement>,
) -> Result<(), String> {
    if let Some(parent) = stack.last_mut() {
        parent.children.push(element);
        return Ok(());
    }
    if root.is_some() {
        return Err(String::new());
    }
    *root = Some(element);
    return Ok(());
}

/// Parse one XML document and return its root element.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function parseXmlRoot({ what, xml }): XmlElement
/// ```
pub(crate) fn parse_xml_root(
    xml: &str,
    what: &str,
) -> Result<XmlElement, String> {
    let mut reader = Reader::from_str(xml);
    let mut stack: Vec<OpenElement> = Vec::new();
    let mut root: Option<XmlElement> = None;
    loop {
        let event: Event<'_> = match reader.read_event() {
            Ok(found) => found,
            Err(_) => return Err(not_xml(what)),
        };
        match event {
            Event::Start(start) => {
                let tag: String = start.name().as_ref().to_owned();
                if stack.len() >= DEEPEST_ELEMENT_LEVEL {
                    return Err(not_xml(what));
                }
                stack.push(OpenElement {
                    tag,
                    text: String::new(),
                    children: Vec::new(),
                });
            }
            Event::Empty(empty) => {
                let tag: String = empty.name().as_ref().to_owned();
                let element: XmlElement = XmlElement {
                    tag,
                    text: String::new(),
                    children: Vec::new(),
                };
                if attach_element(element, &mut stack, &mut root).is_err() {
                    return Err(not_xml(what));
                }
            }
            Event::End(end) => {
                let end_tag: String = end.name().as_ref().to_owned();
                let Some(opened) = stack.pop() else {
                    return Err(not_xml(what));
                };
                if opened.tag != end_tag {
                    return Err(not_xml(what));
                }
                let element: XmlElement = XmlElement {
                    tag: opened.tag,
                    text: opened.text,
                    children: opened.children,
                };
                if attach_element(element, &mut stack, &mut root).is_err() {
                    return Err(not_xml(what));
                }
            }
            Event::Text(text) => {
                if let Some(opened) = stack.last_mut() {
                    let raw: &str = text.as_ref();
                    let decoded: String = decode_xml_entities(raw, what)?;
                    opened.text.push_str(decoded.as_str());
                }
            }
            Event::CData(data) => {
                if let Some(opened) = stack.last_mut() {
                    let raw: &str = data.as_ref();
                    opened.text.push_str(raw);
                }
            }
            Event::GeneralRef(reference) => {
                if let Some(opened) = stack.last_mut() {
                    let body: &str = reference.as_ref();
                    let wrapped: String = format!("&{body};");
                    let decoded: String = decode_xml_entities(wrapped.as_str(), what)?;
                    opened.text.push_str(decoded.as_str());
                }
            }
            Event::DocType(_) => return Err(not_xml(what)),
            Event::Comment(_) | Event::Decl(_) | Event::PI(_) => {}
            Event::Eof => break,
        }
    }
    if !stack.is_empty() {
        return Err(not_xml(what));
    }
    return match root {
        Some(element) => Ok(element),
        None => Err(not_xml(what)),
    };
}

/// Answer the first child element with one tag.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const childOf = (parent, tag) => parent.children.find(c => c.tag === tag);
/// ```
pub(crate) fn child_of<'a>(
    parent: &'a XmlElement,
    tag: &str,
) -> Option<&'a XmlElement> {
    return parent.children.iter().find(|child| {
        return child.tag == tag;
    });
}

/// Answer the first child element carrying any of the given tags,
/// and its direct text.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const childText = (parent, tags) => { for (const tag of tags) { const c = parent.children.find(c => c.tag === tag); if (c) return c.text; } return ''; };
/// ```
fn child_text(
    parent: &XmlElement,
    tags: &[&str],
) -> String {
    for tag in tags {
        if let Some(child) = child_of(parent, tag) {
            return child.text.clone();
        }
    }
    return String::new();
}

/// Find the first element with one tag in a bounded walk.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function firstElementNamed(root, tag) { ... }
/// ```
fn first_element_named<'a>(
    root: &'a XmlElement,
    tag: &str,
) -> Option<&'a XmlElement> {
    let mut stack: Vec<&XmlElement> = vec![root];
    while let Some(current) = stack.pop() {
        if current.tag == tag {
            return Some(current);
        }
        for child in &current.children {
            stack.push(child);
        }
    }
    return None;
}

/// Read Amazon's error code and message out of one Query XML refusal body.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function refusalWords({ body }): { code: string; message: string } { ... }
/// ```
pub(crate) fn refusal_words(body: &str) -> (String, String) {
    let Ok(root) = parse_xml_root(body, "refusal body") else {
        return (String::new(), String::new());
    };
    let error: &XmlElement = if root.tag == "Error" {
        &root
    } else {
        match first_element_named(&root, "Error") {
            Some(found) => found,
            None => return (String::new(), String::new()),
        }
    };
    let code: String = child_text(error, &["Code", "code"]);
    let message: String = child_text(error, &["Message", "message"]);
    return (code, message);
}
