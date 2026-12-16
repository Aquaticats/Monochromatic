//! What:
//!  Every image destination one Markdown document writes,
//!  in source order,
//!  each with the bytes a fix may replace.
//! Why:
//!  Two callers need the same list:
//!  `prepare_lfs_image_context` resolves every candidate path before the rule runs,
//!  and `lfs_image_url` decides a fix for each one.
//!  Read as two separate walks,
//!  the two could disagree about which destinations exist,
//!  and a destination the rule reports but the preparation never resolved reads as missing.
//!  The list holds the three forms a reader sees as an image:
//!  a Markdown image,
//!  the definition an image reference resolves to,
//!  and an HTML `src` or `srcset` URL of an `img`
//!  or `source` element written in the Markdown.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // imageUrls(document) -> { anchor, url, editSpan }[]
//! ```

/// Import the parsed document and its node kinds.
use crate::{
    markdown_lfs_html_tags::start_tags,
    markdown_lfs_srcset::{
        SrcsetCandidate,
        srcset_candidates,
    },
    markdown_source::MarkdownSource,
    markdown_trim_space::trim_space,
};
/// Import the typed payload decoders of the three nodes that carry a destination.
use satteri_ast::mdast::{
    DefinitionData,
    MdastNodeType,
    decode_definition_data,
    decode_image_data,
    decode_reference_data,
};
/// Import the ordered set of reference identifiers used by an image.
use std::collections::BTreeSet;

/// What:
///  One destination as the document writes it.
/// Why:
///  The rule needs the written text to classify,
///  the range a finding points at,
///  and the range its fix replaces,
///  which differ:
///  a finding sits at the image or the tag,
///  while a fix replaces the destination alone.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type WrittenImageUrl = { anchor: { start: number; end: number }; url: string; editSpan: { start: number; end: number } | undefined };
/// ```
#[derive(Clone, Debug, Eq, PartialEq)]
pub(crate) struct WrittenImageUrl {
    /// Half-open byte range a finding points at:
    ///  the image node,
    ///  or the HTML tag the attribute belongs to.
    pub(crate) anchor: (usize, usize),
    /// The destination exactly as written.
    pub(crate) url: String,
    /// Half-open byte range of `url`,
    ///  or nothing when the written form differs from the parsed one.
    ///  A destination that cannot be located byte for byte is reported without a fix.
    pub(crate) edit_span: Option<(usize, usize)>,
}

/// What:
///  The identifiers every image reference in the document names.
/// Why:
///  A definition used only by links keeps its target,
///  so only a definition some image reference resolves to is an image destination.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function imageReferenceIdentifiers(document): Set<string>;
/// ```
fn image_reference_identifiers(context: &MarkdownSource) -> BTreeSet<String> {
    let mut identifiers: BTreeSet<String> = BTreeSet::<String>::new();
    for id in context.visible_nodes() {
        if context.kind(*id) == MdastNodeType::ImageReference {
            // Borrow the reference's own identifier,
            //  which the parser has already normalized for matching.
            let identifier: &str =
                context.text(decode_reference_data(context.data(*id)).identifier);
            identifiers.insert(String::from(identifier));
        }
    }
    return identifiers;
}

/// What:
///  Locate a Markdown destination inside its node's source,
///  as absolute byte offsets.
/// Why:
///  The fix replaces only those bytes.
///  A destination follows `](` in an image,
///  searched from the end because alt text may hold `](`,
///  or `]:` in a definition,
///  written bare or in angle brackets.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function markdownUrlSpan(context, id, image, url): { start, end } | undefined;
/// ```
fn markdown_url_span(
    context: &MarkdownSource,
    id: u32,
    image: bool,
    url: &str,
) -> Option<(usize, usize)> {
    let (start, _end): (usize, usize) = context.offsets(id);
    let written: &str = context.slice(id);
    let marker_at: usize = if image {
        written.rfind("](")?
    } else {
        written.find("]:")?
    };
    let after_marker: &str = &written[marker_at + 2..];
    let padding: usize = after_marker.len() - after_marker.trim_start_matches(trim_space).len();
    let url_start: usize = marker_at + 2 + padding;
    let rest: &str = &written[url_start..];
    if rest.starts_with(url) {
        return Some((start + url_start, start + url_start + url.len()));
    }
    if let Some(inner) = rest.strip_prefix('<')
        && let Some(after_url) = inner.strip_prefix(url)
        && after_url.starts_with('>')
    {
        return Some((start + url_start + 1, start + url_start + 1 + url.len()));
    }
    return None;
}

/// What:
///  Wrap one Markdown image or image-used definition as a written destination.
/// Why:
///  Both forms anchor at their node and locate their destination the same way.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function markdownDestination(context, id, image, url): WrittenImageUrl;
/// ```
fn markdown_destination(
    context: &MarkdownSource,
    id: u32,
    image: bool,
    url: &str,
) -> WrittenImageUrl {
    return WrittenImageUrl {
        anchor: context.offsets(id),
        url: String::from(url),
        edit_span: markdown_url_span(context, id, image, url),
    };
}

/// What:
///  The `src` and `srcset` destinations of one HTML node,
///  in written order.
/// Why:
///  A Markdown HTML block is one node holding several tags,
///  an inline tag is a node of its own,
///  and the URLs are written in attributes the tokenizer reads.
///  Only the three forms a reader sees as a picture are read:
///  `img`'s `src`,
///  `img`'s `srcset`,
///  and `source`'s `srcset`,
///  which is how a `<picture>` offers one image per condition.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function htmlDestinations(context, id): WrittenImageUrl[];
/// ```
fn html_destinations(
    context: &MarkdownSource,
    id: u32,
) -> Vec<WrittenImageUrl> {
    let (start, _end): (usize, usize) = context.offsets(id);
    let fragment: &str = context.slice(id);
    let mut found: Vec<WrittenImageUrl> = Vec::<WrittenImageUrl>::new();
    for tag in start_tags(fragment, start) {
        // What: the attributes of this element that name a picture, or none when it names no picture.
        // Why: `src` on an `img` is one destination,
        //  and `srcset` writes one per condition on both elements.
        let attribute_names: &[&str] = match tag.name.as_str() {
            "img" => &["src", "srcset"],
            "source" => &["srcset"],
            _ => continue,
        };
        for attribute_name in attribute_names {
            let Some(value) = tag.value(attribute_name) else {
                continue;
            };
            if *attribute_name == "src" {
                found.push(WrittenImageUrl {
                    anchor: (tag.start, tag.end),
                    url: value.text.clone(),
                    edit_span: Some(value.span),
                });
                continue;
            }
            for candidate in srcset_candidates(value.text.as_str(), value.span.0) {
                // What: the candidate's URL and the bytes a fix replaces.
                // Why: each candidate is one destination, and its descriptor stays as written.
                let SrcsetCandidate {
                    url,
                    span,
                }: SrcsetCandidate = candidate;
                found.push(WrittenImageUrl {
                    anchor: (tag.start, tag.end),
                    url,
                    edit_span: Some(span),
                });
            }
        }
    }
    return found;
}

/// What:
///  Every image destination the document writes,
///  in source order.
/// Why:
///  One list lets the preparation and the rule read the same traversal,
///  and a form this function does not name is a form neither of them checks.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function imageUrls(document: MarkdownSource): WrittenImageUrl[];
/// ```
pub(crate) fn image_urls(context: &MarkdownSource) -> Vec<WrittenImageUrl> {
    let identifiers: BTreeSet<String> = image_reference_identifiers(context);
    let mut found: Vec<WrittenImageUrl> = Vec::<WrittenImageUrl>::new();
    for id in context.visible_nodes() {
        let kind: MdastNodeType = context.kind(*id);
        if kind == MdastNodeType::Image {
            found.push(markdown_destination(
                context,
                *id,
                true,
                context.text(decode_image_data(context.data(*id)).url),
            ));
            continue;
        }
        if kind == MdastNodeType::Definition {
            // What: the definition's parsed payload, which holds its identifier and destination.
            // Why: only a definition an image reference names is an image destination.
            let data: DefinitionData = decode_definition_data(context.data(*id));
            if !identifiers.contains(context.text(data.identifier)) {
                continue;
            }
            found.push(markdown_destination(
                context,
                *id,
                false,
                context.text(data.url),
            ));
            continue;
        }
        if kind == MdastNodeType::Html {
            found.extend(html_destinations(context, *id));
        }
    }
    return found;
}

/// What:
///  Which node forms carry a destination,
///  and where each one's destination bytes are,
///  including a `>` inside a quoted attribute and a `srcset` holding several URLs.
/// Why:
///  A form missed here is a broken image on GitHub the rule leaves alone.
#[cfg(test)]
#[path = "markdown_lfs_destinations_tests.rs"]
mod tests;
