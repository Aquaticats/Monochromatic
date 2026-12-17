//! What:
//!  The HTML start tags written in one fragment of Markdown source,
//!  with each attribute's value and the byte range that value occupies.
//! Why:
//!  `markdown/lfs-image-url` rewrites an image destination written as `<img src="...">`,
//!  `<img srcset="...">`
//!  or `<source srcset="...">`,
//!  and the only bytes it may replace are the destination's own.
//!  Scanning for `src="` cannot find them reliably:
//!  a `>` inside a quoted value ends the tag for a scan that looks for `>`,
//!  a `src=` inside a comment or inside a `script` element is not an attribute of an element,
//!  and a value in single quotes or in no quotes at all is written differently.
//!  So a fragment is read with the states the HTML tokenizer uses,
//!  and every value keeps the byte range it was written in.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // startTags(fragment, baseOffset) -> { name, start, end, attributes: { name, value, valueSpan }[] }[]
//! ```

/// What:
///  The element names whose content is raw text or RCDATA,
///  where `<img` is text and never a tag.
/// Why:
///  `<script>const s = "<img src='a.png'>";</script>` writes no image,
///  and rewriting those bytes would corrupt the script.
///  `title` and `textarea` are RCDATA,
///  where a reader sees the bytes as text too,
///  and `iframe`,
///  `noembed`,
///  `noframes` and `xmp` are raw text for the same reason.
///  `plaintext` is handled apart,
///  because everything after it to the end of the input is text.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const RAW_TEXT_ELEMENTS = ['script', 'style', 'textarea', 'title'];
/// ```
const RAW_TEXT_ELEMENTS: &[&str] = &[
    "script", "style", "textarea", "title", "iframe", "noembed", "noframes", "xmp",
];

/// What:
///  One attribute value as written,
///  decoded by nothing.
/// Why:
///  The rule compares the written bytes against a repository path and replaces exactly them,
///  so an entity reference stays the text it looks like and a fix never re-encodes what it did not touch.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type HtmlAttributeValue = { text: string; span: { start: number; end: number } };
/// ```
#[derive(Clone, Debug, Eq, PartialEq)]
pub(crate) struct HtmlAttributeValue {
    /// Bytes between the value's delimiters,
    ///  or the whole unquoted value.
    pub(crate) text: String,
    /// Half-open byte range of `text` in the fragment's own coordinates.
    pub(crate) span: (usize, usize),
}

/// What:
///  One attribute of a start tag:
///  its ASCII-lowercased name and its value when it has one.
/// Why:
///  HTML compares attribute names without case and lets a bare name stand for an empty value,
///  so `<img SRC=x>` and `<img src>` both reach the same reading.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type HtmlAttribute = { name: string; value: HtmlAttributeValue | undefined };
/// ```
#[derive(Clone, Debug, Eq, PartialEq)]
pub(crate) struct HtmlAttribute {
    /// ASCII-lowercased name,
    /// as a browser compares it.
    pub(crate) name: String,
    /// The written value,
    ///  or nothing for an attribute written without `=`.
    pub(crate) value: Option<HtmlAttributeValue>,
}

/// What:
///  One start tag:
///  its ASCII-lowercased element name,
///  its byte range,
///  and its attributes in written order.
/// Why:
///  The rule reads `<img>` and `<source>` and anchors its finding at the tag,
///  so the element name,
///  the tag range and one value per name are all it needs.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type HtmlStartTag = { name: string; start: number; end: number; attributes: HtmlAttribute[] };
/// ```
#[derive(Clone, Debug, Eq, PartialEq)]
pub(crate) struct HtmlStartTag {
    /// ASCII-lowercased element name.
    pub(crate) name: String,
    /// Half-open byte range from the tag's `<` to the byte past its `>`.
    pub(crate) start: usize,
    /// End of the tag,
    ///  or the end of the fragment when the tag is never closed.
    pub(crate) end: usize,
    /// Attributes in written order,
    ///  each name kept once.
    pub(crate) attributes: Vec<HtmlAttribute>,
}

/// What:
///  Query one attribute by its ASCII-lowercase name.
/// Why:
///  A browser keeps the first of two attributes with the same name,
///  so a second `src` must never decide what the rule rewrites.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// tag.value('src') // first `src` only
/// ```
impl HtmlStartTag {
    /// Borrow the first value written under `name`,
    ///  or nothing when the tag writes that attribute without a value.
    pub(crate) fn value(
        &self,
        name: &str,
    ) -> Option<&HtmlAttributeValue> {
        for attribute in &self.attributes {
            if attribute.name == name {
                return attribute.value.as_ref();
            }
        }
        return None;
    }
}

/// What:
///  Whether a byte is HTML whitespace:
///  space,
///  tab,
///  line feed,
///  form feed
///  or carriage return.
/// Why:
///  HTML separates tag names,
///  attribute names and values by these five bytes,
///  and a no-break space is part of a name.
///  The `srcset` grammar separates its own parts by the same five.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const isHtmlWhitespace = (b: number) => b === 0x20 || b === 0x09 || b === 0x0a || b === 0x0c || b === 0x0d;
/// ```
pub(crate) fn is_html_whitespace(byte: u8) -> bool {
    return matches!(byte, b' ' | b'\t' | b'\n' | b'\x0c' | b'\r');
}

/// What:
///  Step past every HTML whitespace byte from `from` and answer the first other offset.
/// Why:
///  The tokenizer's states differ only by where they stopped skipping whitespace,
///  so one loop keeps them the same.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function skipWhitespace(bytes: Uint8Array, from: number): number { while (isHtmlWhitespace(bytes[from])) from++; return from; }
/// ```
fn skip_whitespace(
    bytes: &[u8],
    from: usize,
) -> usize {
    let mut at: usize = from;
    while at < bytes.len() && is_html_whitespace(bytes[at]) {
        at += 1;
    }
    return at;
}

/// What:
///  The offset of the `</name` that ends a raw text element,
///  compared without case.
/// Why:
///  Everything between `<script>` and its own end tag is code,
///  and a scan that keeps looking for tags there would read a string literal as an element.
///  `None` means the element is never closed and the fragment ends inside it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function rawTextEnd(fragment: string, from: number, name: string): number | undefined;
/// ```
fn raw_text_end(
    fragment: &str,
    from: usize,
    name: &str,
) -> Option<usize> {
    let bytes: &[u8] = fragment.as_bytes();
    let wanted: &[u8] = name.as_bytes();
    let mut at: usize = from;
    while at + 1 < bytes.len() {
        if bytes[at] == b'<' && bytes[at + 1] == b'/' {
            let after: &[u8] = &bytes[at + 2..];
            if after.len() >= wanted.len() && after[..wanted.len()].eq_ignore_ascii_case(wanted) {
                // What: the byte after the element's name, which decides whether this names that element.
                // Why: HTML ends a raw text element only at an end tag whose name ends there,
                //  so `</scriptx>` inside a script is code and not the end of the script.
                if after.get(wanted.len()).is_none_or(boundary_ends_tag) {
                    return Some(at);
                }
            }
        }
        at += 1;
    }
    return None;
}

/// What:
///  Read one start tag whose `<` and first name byte are at `at`,
///  and answer it with the offset just past it.
/// Why:
///  The caller walks a fragment once,
///  so each tag answers where the next search begins.
///  A tag the fragment never closes answers nothing:
///  HTML discards an unfinished tag at the end of the input,
///  so its attributes name no element and no fix may replace their bytes.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function readStartTag(fragment: string, baseOffset: number, at: number): [HtmlStartTag, number];
/// ```
fn read_start_tag(
    fragment: &str,
    base_offset: usize,
    at: usize,
) -> (Option<HtmlStartTag>, usize) {
    let bytes: &[u8] = fragment.as_bytes();
    // What: the first byte after `<`, which is the name's first byte.
    // Why: the tag's name is every byte up to the first byte that cannot be in one.
    let mut cursor: usize = at + 1;
    let name_start: usize = cursor;
    while cursor < bytes.len()
        && !(is_html_whitespace(bytes[cursor]) || matches!(bytes[cursor], b'/' | b'>' | b'='))
    {
        cursor += 1;
    }
    // What: the element name in the case a browser compares it.
    // Why: `<IMG>` names the same element as `<img>`, and the rule matches on that name.
    let name: String = fragment[name_start..cursor].to_ascii_lowercase();
    let mut attributes: Vec<HtmlAttribute> = Vec::<HtmlAttribute>::new();
    // What: the offset just past the tag's `>`, or nothing while the fragment has not written it yet.
    // Why: an unfinished tag at the end of the input writes no element, so the caller reports none.
    let mut tag_end: Option<usize> = None;
    while cursor < bytes.len() {
        cursor = skip_whitespace(bytes, cursor);
        if cursor >= bytes.len() {
            break;
        }
        match bytes[cursor] {
            // What: `>` ends the tag, and the caller resumes past it.
            // Why: every attribute has been read by the time the walk reaches the tag's close.
            b'>' => {
                tag_end = Some(cursor + 1);
                break;
            }
            // What: the `/` of `/>`, skipped so the `>` closes the tag the same way.
            // Why: a self-closing tag writes the same attributes as any other.
            b'/' => {
                cursor += 1;
            }
            _ => {
                // What: the offset where the attribute's name begins.
                // Why: its name runs to the first byte HTML does not allow in one.
                let attribute_name_start: usize = cursor;
                while cursor < bytes.len()
                    && !(is_html_whitespace(bytes[cursor])
                        || matches!(bytes[cursor], b'/' | b'>' | b'='))
                {
                    cursor += 1;
                }
                // What: the attribute's name as a browser compares it.
                // Why: `SRC` and `src` are one attribute, so the rule matches either spelling.
                let attribute_name: String =
                    fragment[attribute_name_start..cursor].to_ascii_lowercase();
                let name_end: usize = cursor;
                let equals: usize = skip_whitespace(bytes, cursor);
                let mut value: Option<HtmlAttributeValue> = None;
                if equals < bytes.len() && bytes[equals] == b'=' {
                    let after_equals: usize = skip_whitespace(bytes, equals + 1);
                    if after_equals < bytes.len() {
                        let (read_value, after_value): (Option<HtmlAttributeValue>, usize) =
                            read_attribute_value(fragment, base_offset, after_equals);
                        value = read_value;
                        cursor = after_value.max(name_end + 1);
                    } else {
                        cursor = bytes.len();
                    }
                } else {
                    cursor = name_end;
                }
                // What: whether this name was already written on the tag.
                // Why: a browser keeps the first of two attributes with one name,
                //  so a later duplicate must not replace the value a fix would rewrite.
                let mut duplicated: bool = false;
                for attribute in &attributes {
                    duplicated = duplicated || attribute.name == attribute_name;
                }
                if !duplicated {
                    attributes.push(HtmlAttribute {
                        name: attribute_name,
                        value,
                    });
                }
            }
        }
    }
    // What: where the caller resumes its search, which is the fragment's end for a tag that never closed.
    // Why: a fragment walked once must always move forward, or the walk would spin on the same byte.
    let Some(closed) = tag_end else {
        return (None, bytes.len());
    };
    return (
        Some(HtmlStartTag {
            name,
            start: base_offset + at,
            end: base_offset + closed,
            attributes,
        }),
        closed,
    );
}

/// What:
///  The offset just past the `>` that closes a tag whose name begins at `from`.
/// Why:
///  HTML lets an end tag carry attributes whose quoted values hold a `>` and a `<`,
///  so only the states that started each value can say where the tag ends.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function tagClose(fragment: string, from: number): number | undefined;
/// ```
fn read_tag_close(
    fragment: &str,
    from: usize,
) -> Option<usize> {
    let bytes: &[u8] = fragment.as_bytes();
    let mut cursor: usize = from;
    // What: the end of the tag's own name, which has no closing byte of its own.
    // Why: the walk starts after it, so a name holding no attributes is stepped over once.
    while cursor < bytes.len()
        && !(is_html_whitespace(bytes[cursor]) || matches!(bytes[cursor], b'/' | b'>'))
    {
        cursor += 1;
    }
    while cursor < bytes.len() {
        cursor = skip_whitespace(bytes, cursor);
        if cursor >= bytes.len() {
            return None;
        }
        match bytes[cursor] {
            b'>' => return Some(cursor + 1),
            b'/' => cursor += 1,
            _ => {
                // What: the end of this attribute's name.
                // Why: the name runs to the first byte HTML does not allow in one.
                while cursor < bytes.len()
                    && !(is_html_whitespace(bytes[cursor])
                        || matches!(bytes[cursor], b'/' | b'>' | b'='))
                {
                    cursor += 1;
                }
                // What: the offset of the `=` that may follow the name, past any blanks.
                // Why: an attribute written without a value has no value state to enter.
                let equals: usize = skip_whitespace(bytes, cursor);
                if equals < bytes.len() && bytes[equals] == b'=' {
                    // What: the first byte of the value, past the `=` and its blanks.
                    // Why: the value state depends on the byte that opens it.
                    let value_start: usize = skip_whitespace(bytes, equals + 1);
                    if value_start >= bytes.len() {
                        return None;
                    }
                    let (_value, after): (Option<HtmlAttributeValue>, usize) =
                        read_attribute_value(fragment, 0, value_start);
                    cursor = after.max(value_start + 1).min(bytes.len());
                    // The span of this value is discarded: an end tag writes no attribute a rule reads.
                    continue;
                }
            }
        }
    }
    return None;
}

/// What:
///  Read one attribute value starting at its first byte,
///  and answer it with the offset just past it.
/// Why:
///  A value is written in double quotes,
///  in single quotes
///  or without quotes,
///  and only the state that started it can say which bytes end it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function readAttributeValue(fragment: string, baseOffset: number, at: number): [HtmlAttributeValue, number];
/// ```
fn read_attribute_value(
    fragment: &str,
    base_offset: usize,
    at: usize,
) -> (Option<HtmlAttributeValue>, usize) {
    let bytes: &[u8] = fragment.as_bytes();
    let quote: u8 = bytes[at];
    if quote == b'"' || quote == b'\'' {
        // What: the first byte of the quoted value, which follows its opening quote.
        // Why: the span a fix replaces excludes both quotes, which stay as they were.
        let value_start: usize = at + 1;
        let mut value_end: usize = value_start;
        while value_end < bytes.len() && bytes[value_end] != quote {
            value_end += 1;
        }
        let value: HtmlAttributeValue = HtmlAttributeValue {
            text: String::from(&fragment[value_start..value_end]),
            span: (base_offset + value_start, base_offset + value_end),
        };
        // What: the offset past the closing quote, or the fragment's end when it is missing.
        // Why: the walk resumes after the quote, so a value holding `>` never ends the tag.
        let after: usize = if value_end < bytes.len() {
            value_end + 1
        } else {
            bytes.len()
        };
        return (Some(value), after);
    }
    // What: the first byte of an unquoted value.
    // Why: an unquoted value ends at whitespace or at the tag's `>`, whichever comes first.
    let value_start: usize = at;
    let mut value_end: usize = at;
    while value_end < bytes.len()
        && !is_html_whitespace(bytes[value_end])
        && bytes[value_end] != b'>'
    {
        value_end += 1;
    }
    let value: HtmlAttributeValue = HtmlAttributeValue {
        text: String::from(&fragment[value_start..value_end]),
        span: (base_offset + value_start, base_offset + value_end),
    };
    return (Some(value), value_end);
}

/// What:
///  Every start tag of one HTML fragment,
///  in written order.
/// Why:
///  A Markdown HTML block is one node holding several tags,
///  an inline tag is a node of its own,
///  and the rule reads both through this one function.
///  Comments,
///  doctypes,
///  processing instructions and end tags are stepped over,
///  and the content of a raw text element is skipped,
///  because none of them writes an element's attribute.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function startTags(fragment: string, baseOffset: number): HtmlStartTag[];
/// ```
pub(crate) fn start_tags(
    fragment: &str,
    base_offset: usize,
) -> Vec<HtmlStartTag> {
    let bytes: &[u8] = fragment.as_bytes();
    let mut tags: Vec<HtmlStartTag> = Vec::<HtmlStartTag>::new();
    let mut at: usize = 0;
    while at < bytes.len() {
        let Some(offset): Option<usize> = bytes[at..].iter().position(is_open_angle) else {
            break;
        };
        at += offset;
        let after: &[u8] = &bytes[at..];
        if after.starts_with(b"<!--") {
            // What: the offset of the `-->` that closes a comment, searched from its body.
            // Why: a `src=` inside a comment writes no element,
            //  and Markdown's own directive comments are written this way.
            let Some(close): Option<usize> = fragment[at + 4..].find("-->") else {
                break;
            };
            at = at + 4 + close + 3;
            continue;
        }
        if after.starts_with(b"<!") || after.starts_with(b"<?") {
            // What: the offset of the `>` that closes a doctype or processing instruction.
            // Why: neither writes an element's attribute, and both may hold `>` only at their end.
            let Some(close): Option<usize> = fragment[at..].find('>') else {
                break;
            };
            at += close + 1;
            continue;
        }
        if after.starts_with(b"</") {
            // What: the offset just past the `>` that closes this end tag, found by the same attribute states a
            // start tag uses.
            // Why: HTML lets an end tag carry attributes, whose quoted values may hold a `>`,
            //  and a search for the next `>` would resume inside such a value and read a string there as an element.
            let Some(close): Option<usize> = read_tag_close(fragment, at + 2) else {
                break;
            };
            at = close;
            continue;
        }
        // What: the byte after `<`, which decides whether a tag name follows.
        // Why: `<3` and `<=` are text a reader reads, and a name begins with a letter.
        let following: Option<&u8> = after.get(1);
        if !following.is_some_and(byte_is_ascii_alphabetic) {
            // What: a `<` that starts no tag, as in `a < b`.
            // Why: stepping one byte keeps the walk linear and finds the next real tag.
            at += 1;
            continue;
        }
        let (read, next): (Option<HtmlStartTag>, usize) = read_start_tag(fragment, base_offset, at);
        at = next;
        let Some(tag) = read else {
            continue;
        };
        // What: whether this element opens content HTML reads as text to the end of the input.
        // Why: `<plaintext>` writes no end tag at all, so every later byte is text and no tag follows it.
        let plaintext: bool = tag.name == "plaintext";
        let raw: bool = RAW_TEXT_ELEMENTS.contains(&tag.name.as_str());
        if plaintext {
            tags.push(tag);
            break;
        }
        if raw {
            // What: the offset of this element's own end tag, searched past the start tag.
            // Why: everything between them is code or text,
            //  where a `<img` is not an element and must not be rewritten.
            let Some(end): Option<usize> = raw_text_end(fragment, next, tag.name.as_str()) else {
                break;
            };
            at = end;
        }
        tags.push(tag);
    }
    return tags;
}

/// What:
///  Whether this byte ends a raw text element's name.
/// Why:
///  HTML ends such an element only at an end tag whose name ends there,
///  so `</scriptx>` inside a script is code and not the end of the script.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function boundaryEndsTag(byte: number): boolean {
///   return isHtmlWhitespace(byte) || byte === 0x2F || byte === 0x3E;
/// }
/// ```
fn boundary_ends_tag(byte: &u8) -> bool {
    return is_html_whitespace(*byte) || matches!(*byte, b'/' | b'>');
}

/// What:
///  Whether this byte is a letter that can begin an HTML tag name.
/// Why:
///  `<3` and `<=` are text a reader reads,
///  and a tag name begins with a letter.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function byteIsAsciiAlphabetic(byte: number): boolean { return /[a-z]/i.test(String.fromCharCode(byte)); }
/// ```
fn byte_is_ascii_alphabetic(byte: &u8) -> bool {
    return byte.is_ascii_alphabetic();
}

/// What:
///  Whether this byte opens an HTML tag.
/// Why:
///  A tag begins where a `<` stands,
///  so the scan steps straight to the next one.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function isOpenAngle(byte: number): boolean { return byte === 0x3C; }
/// ```
fn is_open_angle(byte: &u8) -> bool {
    return *byte == b'<';
}

/// What:
///  Tag states,
///  attribute states and raw text controls.
/// Why:
///  A `>` inside a quoted value,
///  a comment holding a tag
///  and a literal tag inside a script are each a defect a scan without states reports as an image.
#[cfg(test)]
#[path = "markdown_lfs_html_tags_tests.rs"]
mod tests;
