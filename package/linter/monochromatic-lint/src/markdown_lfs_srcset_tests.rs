//! What:
//!  The candidate URLs of one `srcset` value and the bytes each occupies.
//! Why:
//!  A fixture that splits on `,` alone misreads a URL holding a comma,
//!  a candidate whose separator is written without a space,
//!  and a descriptor that follows its URL,
//!  and a fix built from such a split replaces another candidate's bytes.

/// Import the parser under test.
use super::{
    SrcsetCandidate,
    srcset_candidates,
};

/// The URLs one value holds,
///  in written order.
fn urls(value: &str) -> Vec<String> {
    return srcset_candidates(value, 0)
        .into_iter()
        .map(|candidate: SrcsetCandidate| return candidate.url)
        .collect::<Vec<String>>();
}

/// The descriptors after each URL are not destinations,
///  and the separator comma stays outside the range a fix replaces.
#[test]
fn descriptors_and_separators_are_not_part_of_a_url() {
    let value: &str = "asset/readme/dark.png 1x, asset/readme/wide.png 2x";
    let candidates: Vec<SrcsetCandidate> = srcset_candidates(value, 0);
    assert_eq!(
        urls(value),
        vec!["asset/readme/dark.png", "asset/readme/wide.png"]
    );
    for candidate in &candidates {
        assert_eq!(&value[candidate.span.0..candidate.span.1], candidate.url);
        assert!(!candidate.url.contains(' '));
        assert!(!candidate.url.ends_with(','));
    }
    assert_eq!(candidates.len(), 2);
}

/// A separator written without a space still ends its candidate,
///  and the comma stays as written.
#[test]
fn a_separator_needs_no_space() {
    let value: &str = "a.png,b.png";
    // What: the candidates a reader of the spec collects from a run with no whitespace in it.
    // Why: the HTML grammar takes the whole run as one URL, so a split here would invent a candidate.
    let candidates: Vec<SrcsetCandidate> = srcset_candidates(value, 0);
    assert_eq!(urls(value), vec!["a.png,b.png"]);
    assert_eq!(candidates.len(), 1);

    let spaced: &str = "a.png, b.png";
    let spaced_candidates: Vec<SrcsetCandidate> = srcset_candidates(spaced, 0);
    assert_eq!(urls(spaced), vec!["a.png", "b.png"]);
    assert_eq!(
        &spaced[spaced_candidates[0].span.0..spaced_candidates[0].span.1],
        "a.png"
    );
    assert_eq!(
        &spaced[spaced_candidates[1].span.0..spaced_candidates[1].span.1],
        "b.png"
    );
}

/// A comma inside a run belongs to that run,
///  which is how a file name holding one is written.
#[test]
fn a_comma_inside_a_run_is_part_of_the_url() {
    let value: &str = "asset/readme/one,two.png 2x";
    assert_eq!(urls(value), vec!["asset/readme/one,two.png"]);
    let candidates: Vec<SrcsetCandidate> = srcset_candidates(value, 0);
    assert_eq!(
        &value[candidates[0].span.0..candidates[0].span.1],
        "asset/readme/one,two.png"
    );
}

/// Leading separators,
///  repeated commas and trailing blanks leave no candidate behind.
#[test]
fn separators_alone_write_no_candidate() {
    assert!(srcset_candidates("", 0).is_empty());
    assert!(srcset_candidates("   ", 0).is_empty());
    assert!(srcset_candidates(" , , ", 0).is_empty());
    assert_eq!(urls(",a.png"), vec!["a.png"]);
    // What: commas with blanks between them, which separate the two candidates.
    // Why: a repeated comma alone leaves no whitespace, so `a.png,,b.png` is one run and one URL.
    assert_eq!(urls("a.png, , b.png"), vec!["a.png", "b.png"]);
    assert_eq!(urls("a.png,,b.png"), vec!["a.png,,b.png"]);
    assert_eq!(urls("  a.png  2x  ,   b.png  "), vec!["a.png", "b.png"]);
    assert_eq!(urls("a.png"), vec!["a.png"]);
}

/// A value read from inside a document answers absolute byte ranges.
#[test]
fn a_base_offset_moves_every_range() {
    let value: &str = "a.png 1x, b.png 2x";
    // What: a base offset standing for the bytes before this attribute value in the document.
    // Why: the fix replaces document bytes, and a range inside the value alone would land elsewhere.
    let base: usize = 40;
    let candidates: Vec<SrcsetCandidate> = srcset_candidates(value, base);
    for candidate in &candidates {
        assert_eq!(
            candidate.span.0 - base,
            value.find(candidate.url.as_str()).expect("url is written")
        );
    }
}
