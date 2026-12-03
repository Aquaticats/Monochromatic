//! What:
//!  The destinations one Markdown file writes,
//!  in the forms a reader sees as an image.
//! Why:
//!  The context builder and the rule read this one list,
//!  so a form missing here is a broken image neither of them checks,
//!  and a range computed wrongly here is a fix that replaces another attribute's bytes.
//!  Each fixture is a Markdown file as a writer types it.

/// Import the list under test and the parsed document it reads.
use super::{
    WrittenImageUrl,
    image_urls,
};
use crate::markdown_source::MarkdownSource;

/// Read one Markdown file and answer its written image destinations.
fn destinations(source: &str) -> Vec<WrittenImageUrl> {
    let document: MarkdownSource =
        MarkdownSource::new(String::from("README.md"), String::from(source), false)
            .expect("fixture parses");
    return image_urls(&document);
}

/// Answer each destination's URL and the bytes its fix replaces,
///  which the caller compares with what the fixture writes.
fn url_and_edit_span(
    source: &str,
    destination: &WrittenImageUrl,
) -> (String, String) {
    // What: the bytes this destination's fix would replace, or a failure for a destination without one.
    // Why: the fixture's relation is that the replaced bytes are the URL it wrote.
    let Some((start, end)): Option<(usize, usize)> = destination.edit_span else {
        panic!("{} has no located destination", destination.url);
    };
    return (
        String::from(destination.url.as_str()),
        String::from(&source[start..end]),
    );
}

/// A Markdown image and the definition an image reference resolves to are destinations,
///  and a definition used only by a link is not.
#[test]
fn markdown_images_and_image_definitions_are_destinations() {
    let image: &str = "See ![shot](asset/readme/shot.png) here.\n";
    let found: Vec<WrittenImageUrl> = destinations(image);
    assert_eq!(found.len(), 1);
    assert_eq!(
        url_and_edit_span(image, &found[0]),
        (
            String::from("asset/readme/shot.png"),
            String::from("asset/readme/shot.png")
        )
    );
    assert_eq!(
        &image[found[0].anchor.0..found[0].anchor.1],
        "![shot](asset/readme/shot.png)"
    );

    let referenced: &str = "![shot][gallery]\n\n[gallery]: asset/readme/shot.png\n";
    let referenced_found: Vec<WrittenImageUrl> = destinations(referenced);
    assert_eq!(referenced_found.len(), 1);
    assert_eq!(
        url_and_edit_span(referenced, &referenced_found[0]).1,
        "asset/readme/shot.png"
    );

    let angled: &str = "![shot][gallery]\n\n[gallery]: <asset/readme/shot.png> \"Title\"\n";
    let angled_found: Vec<WrittenImageUrl> = destinations(angled);
    assert_eq!(angled_found.len(), 1);
    assert_eq!(
        url_and_edit_span(angled, &angled_found[0]).1,
        "asset/readme/shot.png"
    );
    assert!(angled_found[0].url.starts_with("asset/"));

    let link_only: &str = "[download][gallery]\n\n[gallery]: asset/readme/shot.png\n";
    assert!(destinations(link_only).is_empty());
}

/// A destination written with an escape or an entity is reported without a range to replace.
#[test]
fn an_unlocatable_destination_has_no_edit_span() {
    let source: &str = "![shot](asset/readme/sh&#111;t.png)\n";
    let found: Vec<WrittenImageUrl> = destinations(source);
    assert_eq!(found.len(), 1);
    assert!(found[0].edit_span.is_none());
}

/// An HTML block holding a picture writes one destination per URL it names,
///  and each one's range is that URL's own bytes.
#[test]
fn an_html_block_writes_one_destination_per_url() {
    let source: &str = "<picture>\n  <source media=\"(prefers-color-scheme: dark)\" srcset=\"asset/readme/dark.png 1x, asset/readme/darker.png 2x\">\n  <img src=\"asset/readme/shot.png\" width=\"400\">\n</picture>\n";
    let found: Vec<WrittenImageUrl> = destinations(source);
    assert_eq!(
        found
            .iter()
            .map(|destination: &WrittenImageUrl| return destination.url.as_str())
            .collect::<Vec<&str>>(),
        vec![
            "asset/readme/dark.png",
            "asset/readme/darker.png",
            "asset/readme/shot.png"
        ]
    );
    for destination in &found {
        assert_eq!(
            url_and_edit_span(source, destination),
            (
                String::from(destination.url.as_str()),
                String::from(destination.url.as_str())
            )
        );
        assert_eq!(&source[destination.anchor.0..destination.anchor.0 + 1], "<");
    }
}

/// An inline tag,
///  a `srcset` on an `img`,
///  and a `>` written inside another attribute's value are read the same way.
#[test]
fn inline_tags_and_quoted_greater_than_signs_are_read() {
    let source: &str = "Text <img alt=\"wide > tall\" srcset=\"asset/readme/one.png 1x, asset/readme/two.png 2x\"> tail.\n";
    let found: Vec<WrittenImageUrl> = destinations(source);
    assert_eq!(found.len(), 2);
    assert_eq!(found[0].url, "asset/readme/one.png");
    assert_eq!(found[1].url, "asset/readme/two.png");
    for destination in &found {
        assert_eq!(
            &source[destination.edit_span.expect("located").0
                ..destination.edit_span.expect("located").1],
            destination.url
        );
        assert_eq!(
            &source[destination.anchor.0..destination.anchor.1],
            "<img alt=\"wide > tall\" srcset=\"asset/readme/one.png 1x, asset/readme/two.png 2x\">"
        );
    }
}

/// An element that names no picture,
///  a comment holding a tag and a script holding one write no destination.
#[test]
fn only_picture_elements_and_real_tags_write_destinations() {
    // What: a tag whose unquoted value holds a slash, which the micromark-compatible parser reads as text.
    // Why: the rule rewrites what the parser reports as HTML,
    //  and this spelling is documented as one it leaves alone.
    let unquoted_slash: &str = "<img src=asset/readme/shot.png>\n";
    assert!(destinations(unquoted_slash).is_empty());

    let other_element: &str = "<video poster=\"asset/readme/shot.png\"></video>\n";
    assert!(destinations(other_element).is_empty());

    let commented: &str = "<!-- <img src=\"asset/readme/shot.png\"> -->\n";
    assert!(destinations(commented).is_empty());

    // What: a tag the file never closes, which a browser discards at the end of its input.
    // Why: its bytes name no element, so no fix may replace the value written in it.
    let unfinished: &str = "<img src=\"asset/readme/shot.png\"\n";
    assert!(destinations(unfinished).is_empty());

    let scripted: &str = "<script>const s = \"<img src='asset/readme/shot.png'>\";</script>\n";
    assert!(destinations(scripted).is_empty());

    let plain: &str = "Nothing here but ![a](https://example.com/a.png).\n";
    let found: Vec<WrittenImageUrl> = destinations(plain);
    assert_eq!(found.len(), 1);
    assert_eq!(found[0].url, "https://example.com/a.png");
}
