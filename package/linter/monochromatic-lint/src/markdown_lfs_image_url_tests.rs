//! What:
//!  The incumbent `lfs-image-url` rule cases,
//!  ported one for one,
//!  plus BOM and astral controls.
//! Why:
//!  What the rule reports and fixes is frozen by `package/cli/markdown-lint/src/rule/lfs-image-url.unit.test.ts`;
//! the added controls prove byte offsets need no astral-character correction.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! describe('lfs-image-url', () => { /* fake resolver: one tracked image, one plain image */ });
//! ```

/// Import the rule under test,
///  its context model and the production grouped-fix applier.
use super::lfs_image_url;
use crate::diagnostic::{
    Diagnostic,
    Severity,
};
use crate::edits::{
    Fix,
    apply_fixes,
};
use crate::markdown_lfs_context::{
    LfsImageContext,
    LfsImageTarget,
};
use crate::markdown_source::MarkdownSource;
use std::collections::BTreeMap;
use std::path::PathBuf;

/// Object base the fake repository declares.
const BASE: &str = "https://lfs.example";
/// Current oid of the tracked gallery image.
const CURRENT_OID: &str = "aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa";
/// An oid that no longer matches the gallery image.
const STALE_OID: &str = "bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb";
/// Repository path of the tracked gallery image.
const GALLERY: &str = "package/player/asset/readme/shot.png";
/// Repository path of an ordinary image.
const PLAIN: &str = "package/player/asset/readme/plain.svg";

/// The object URL the rule should produce for the gallery image.
fn gallery_url() -> String {
    return format!("{BASE}/{CURRENT_OID}/{GALLERY}");
}

/// Per-file context:
///  one tracked image,
///  one plain image,
///  everything else missing.
fn context() -> LfsImageContext {
    let mut targets: BTreeMap<String, LfsImageTarget> = BTreeMap::<String, LfsImageTarget>::new();
    targets.insert(
        String::from(GALLERY),
        LfsImageTarget::Lfs {
            oid: String::from(CURRENT_OID),
        },
    );
    targets.insert(String::from(PLAIN), LfsImageTarget::Plain);
    return LfsImageContext {
        file_path: PathBuf::from("/repo/package/player/README.md"),
        repo_root: PathBuf::from("/repo"),
        object_base: String::from(BASE),
        targets,
    };
}

/// Run only the rule over one source with the fixture context.
fn lint(
    source: &str,
    mdx: bool,
) -> Vec<Diagnostic> {
    let document: MarkdownSource =
        MarkdownSource::new(String::from("README.md"), String::from(source), mdx)
            .expect("fixture parses");
    return lfs_image_url(&document, Severity::Error, &context());
}

/// Run the rule and apply its fixes once through the production applier.
fn fix(source: &str) -> String {
    let mut fixes: Vec<Fix> = Vec::<Fix>::new();
    for finding in lint(source, false) {
        if let Some(group) = finding.fix {
            fixes.push(group);
        }
    }
    return apply_fixes(source, fixes.as_slice())
        .expect("fixes apply")
        .source;
}

/// Relative LFS targets become object URLs;
///  titles,
///  angle brackets and dot segments are preserved or resolved.
#[test]
fn relative_lfs_images_are_rewritten_in_place() {
    let url: String = gallery_url();
    assert_eq!(
        fix("![Wide desktop](asset/readme/shot.png)\n"),
        format!("![Wide desktop]({url})\n")
    );
    assert_eq!(
        fix("![shot](asset/readme/shot.png \"Desktop\")\n"),
        format!("![shot]({url} \"Desktop\")\n")
    );
    assert_eq!(
        fix("![shot](<asset/readme/shot.png>)\n"),
        format!("![shot](<{url}>)\n")
    );
    assert_eq!(
        fix("![shot](./asset/../asset/readme/shot.png?v=2#top)\n"),
        format!("![shot]({url})\n")
    );
}

/// Plain,
///  missing,
///  external,
///  site-absolute,
///  fragment,
///  data and repository-escaping destinations are not this rule's.
#[test]
fn destinations_outside_the_rule_are_left_alone() {
    assert!(lint("![plain](asset/readme/plain.svg)\n", false).is_empty());
    assert!(lint("![gone](asset/readme/gone.png)\n", false).is_empty());
    assert!(
        lint(
            "![a](https://example.com/a.png)\n![b](/a.png)\n![c](#a)\n![d](data:image/png;base64,AA==)\n",
            false
        )
        .is_empty()
    );
    assert!(lint("![up](../../../outside/shot.png)\n", false).is_empty());
}

/// An object URL is accepted when current,
///  refreshed when stale,
///  and ignored without a path segment.
#[test]
fn object_urls_track_the_current_oid() {
    let url: String = gallery_url();
    assert!(lint(format!("![shot]({url})\n").as_str(), false).is_empty());
    assert_eq!(
        fix(format!("![shot]({BASE}/{STALE_OID}/{GALLERY})\n").as_str()),
        format!("![shot]({url})\n")
    );
    let stale: Vec<Diagnostic> = lint(
        format!("![shot]({BASE}/{STALE_OID}/{GALLERY})\n").as_str(),
        false,
    );
    assert_eq!(
        stale[0].message,
        format!("Object URL oid is stale for {GALLERY}; update it to the file's current oid.")
    );
    assert!(lint(format!("![shot]({BASE}/{CURRENT_OID})\n").as_str(), false).is_empty());
}

/// A vanished path is reported without a fix;
///  a path that left LFS returns to a relative link.
#[test]
fn object_urls_follow_missing_and_untracked_targets() {
    let gone: Vec<Diagnostic> = lint(
        format!("![shot]({BASE}/{CURRENT_OID}/package/player/asset/readme/gone.png)\n").as_str(),
        false,
    );
    assert_eq!(gone.len(), 1);
    assert!(gone[0].fix.is_none());
    assert_eq!(
        gone[0].message,
        "Object URL names package/player/asset/readme/gone.png, which no longer exists in the repository."
    );
    assert_eq!(
        fix(format!("![plain]({BASE}/{CURRENT_OID}/{PLAIN})\n").as_str()),
        "![plain](asset/readme/plain.svg)\n"
    );
    let untracked: Vec<Diagnostic> = lint(
        format!("![plain]({BASE}/{CURRENT_OID}/{PLAIN})\n").as_str(),
        false,
    );
    assert_eq!(
        untracked[0].message,
        format!("Object URL names {PLAIN}, which is no longer LFS-tracked; link it relatively.")
    );
}

/// Only definitions an image reference resolves to are rewritten.
#[test]
fn definitions_are_rewritten_only_for_image_references() {
    assert_eq!(
        fix("![shot][gallery]\n\n[gallery]: asset/readme/shot.png\n"),
        format!("![shot][gallery]\n\n[gallery]: {}\n", gallery_url())
    );
    assert!(
        lint(
            "[download][gallery]\n\n[gallery]: asset/readme/shot.png\n",
            false
        )
        .is_empty()
    );
    assert_eq!(
        fix("![shot][gallery]\n\n[gallery]: <asset/readme/shot.png> \"Title\"\n"),
        format!(
            "![shot][gallery]\n\n[gallery]: <{}> \"Title\"\n",
            gallery_url()
        )
    );
}

/// MDX documents are checked outside their JSX,
///  expression and ESM subtrees.
#[test]
fn mdx_documents_are_rewritten_outside_mdx_subtrees() {
    let findings: Vec<Diagnostic> = lint(
        "import X from \"./x\";\n\n![shot](asset/readme/shot.png)\n",
        true,
    );
    assert_eq!(findings.len(), 1);
    let group: &Fix = findings[0].fix.as_ref().expect("fix");
    assert_eq!(group.edits.len(), 1);
    assert_eq!(group.edits[0].replacement, gallery_url());
}

/// The finding is anchored at the image,
///  with the rule id and the incumbent message.
#[test]
fn findings_are_anchored_at_the_image() {
    let findings: Vec<Diagnostic> = lint(
        "# Title\n\nSee ![shot](asset/readme/shot.png) here.\n",
        false,
    );
    assert_eq!(findings.len(), 1);
    assert_eq!(findings[0].labels[0].span.line, 3);
    assert_eq!(findings[0].labels[0].span.column, 5);
    assert_eq!(findings[0].code, "markdown/lfs-image-url");
    assert_eq!(findings[0].severity, Severity::Error);
    assert_eq!(
        findings[0].message,
        "Image targets an LFS-tracked file, which GitHub renders from the pointer as broken; use the object URL."
    );
}

/// One fix pass reaches a fixed point.
#[test]
fn one_fix_pass_is_idempotent() {
    let once: String = fix("![shot](asset/readme/shot.png)\n");
    assert_eq!(fix(once.as_str()), once);
    assert!(lint(once.as_str(), false).is_empty());
}

/// A destination written with an escape or entity differs from the parsed URL and is reported without a fix.
#[test]
fn unlocatable_destinations_are_reported_without_a_fix() {
    let findings: Vec<Diagnostic> = lint("![shot](asset/readme/sh&#111;t.png)\n", false);
    assert_eq!(findings.len(), 1);
    assert!(findings[0].fix.is_none());
    assert!(
        findings[0]
            .message
            .ends_with(" (written URL not located; edit by hand)")
    );
}

/// A leading BOM and astral characters before,
///  inside and after the image leave every other byte identical.
#[test]
fn bom_and_astral_text_keep_exact_byte_edits() {
    let url: String = gallery_url();
    assert_eq!(
        fix("\u{feff}![shot](asset/readme/shot.png)\n"),
        format!("\u{feff}![shot]({url})\n")
    );
    let source: &str = "🚀🚀 ![🚀 alt 🚀](asset/readme/shot.png \"🚀\") 🚀\n\n![🚀][🚀]\n\n[🚀]: asset/readme/shot.png\n";
    assert_eq!(
        fix(source),
        format!("🚀🚀 ![🚀 alt 🚀]({url} \"🚀\") 🚀\n\n![🚀][🚀]\n\n[🚀]: {url}\n")
    );
    let findings: Vec<Diagnostic> = lint(source, false);
    assert_eq!(findings.len(), 2);
    // Two rockets are 8 bytes and 4 UTF-16 units; the image starts after them and one space.
    assert_eq!(findings[0].labels[0].span.offset, 9);
    assert_eq!(findings[0].labels[0].span.column, 6);
    let edit = &findings[0].fix.as_ref().expect("fix").edits[0];
    assert_eq!(&source[edit.start..edit.end], "asset/readme/shot.png");
    let with_bom: String = format!("\u{feff}{source}");
    let shifted: Vec<Diagnostic> = lint(with_bom.as_str(), false);
    assert_eq!(shifted[0].labels[0].span.offset, 12);
    assert_eq!(shifted[0].labels[0].span.column, 6);
}

/// Alt text containing the destination marker does not move the located destination.
#[test]
fn alt_text_markers_do_not_capture_the_destination() {
    assert_eq!(
        fix("![a \\](b) c](asset/readme/shot.png)\n"),
        format!("![a \\](b) c]({})\n", gallery_url())
    );
}

/// The positive control of this round's change:
///  every HTML form below is reported and rewritten,
///  and each one answered nothing before the attributes were tokenized.
///  Measured on 2026-12-02:
///  the same relative `<img src>` on the same page was neither reported nor rewritten twice,
///  while the Markdown image beside it was.
#[test]
fn relative_lfs_html_attributes_are_rewritten_in_place() {
    let url: String = gallery_url();
    assert_eq!(
        fix("<img src=\"asset/readme/shot.png\" width=\"400\">\n"),
        format!("<img src=\"{url}\" width=\"400\">\n")
    );
    assert_eq!(
        fix("<img alt=\"Shot\" src='asset/readme/shot.png'>\n"),
        format!("<img alt=\"Shot\" src='{url}'>\n")
    );
    assert_eq!(
        fix("<IMG SRC=\"asset/readme/shot.png\">\n"),
        format!("<IMG SRC=\"{url}\">\n")
    );
    assert_eq!(
        fix(
            "<picture>\n  <source media=\"(prefers-color-scheme: dark)\" srcset=\"asset/readme/shot.png\">\n  <img src=\"asset/readme/shot.png\">\n</picture>\n"
        ),
        format!(
            "<picture>\n  <source media=\"(prefers-color-scheme: dark)\" srcset=\"{url}\">\n  <img src=\"{url}\">\n</picture>\n"
        )
    );
    assert_eq!(
        fix("Inline <img src=\"asset/readme/shot.png\"> in a sentence.\n"),
        format!("Inline <img src=\"{url}\"> in a sentence.\n")
    );
}

/// A `srcset` writes several destinations in one attribute:
///  each LFS-tracked one is rewritten,
///  and every descriptor,
///  separator and other candidate stays as written.
#[test]
fn srcset_keeps_descriptors_and_other_candidates() {
    let url: String = gallery_url();
    assert_eq!(
        fix(
            "<img srcset=\"asset/readme/shot.png 1x, asset/readme/plain.svg 2x\" src=\"asset/readme/plain.svg\">\n"
        ),
        format!(
            "<img srcset=\"{url} 1x, asset/readme/plain.svg 2x\" src=\"asset/readme/plain.svg\">\n"
        )
    );
    assert_eq!(
        fix("<source srcset=\"asset/readme/shot.png, asset/readme/shot.png\">\n"),
        format!("<source srcset=\"{url}, {url}\">\n")
    );
    assert_eq!(
        fix("<source srcset=\"asset/readme/shot.png 640w, asset/readme/shot.png 1280w\">\n"),
        format!("<source srcset=\"{url} 640w, {url} 1280w\">\n")
    );
    let findings: Vec<Diagnostic> = lint(
        "<source srcset=\"asset/readme/shot.png 1x, asset/readme/shot.png 2x\">\n",
        false,
    );
    assert_eq!(findings.len(), 2);
}

/// An HTML destination that names a plain,
///  a missing,
///  an external,
///  a site-absolute,
///  a fragment or a data URL is left to other rules,
///  and a `>` inside another attribute's value does not hide the destination after it.
#[test]
fn html_destinations_outside_the_rule_are_left_alone() {
    assert!(
        lint(
            "<img src=\"asset/readme/plain.svg\">\n<img src=\"asset/readme/gone.png\">\n<img src=\"https://example.com/a.png\">\n<img src=\"/a.png\">\n<img src=\"#a\">\n<img src=\"data:image/png;base64,AA==\">\n<img src=\"../../../outside/shot.png\">\n",
            false
        )
        .is_empty()
    );
    assert_eq!(
        fix("<img alt=\"wide > tall\" src=\"asset/readme/shot.png\">\n"),
        format!("<img alt=\"wide > tall\" src=\"{}\">\n", gallery_url())
    );
}

/// An attribute written twice reaches only its first value,
///  and a tag written in a comment or in a script is not rewritten.
#[test]
fn only_the_first_attribute_and_only_real_tags_are_rewritten() {
    assert_eq!(
        fix("<img src=\"asset/readme/shot.png\" src=\"asset/readme/plain.svg\">\n"),
        format!(
            "<img src=\"{}\" src=\"asset/readme/plain.svg\">\n",
            gallery_url()
        )
    );
    assert!(lint("<!-- <img src=\"asset/readme/shot.png\"> -->\n", false).is_empty());
    assert!(
        lint(
            "<script>const s = \"<img src='asset/readme/shot.png'>\";</script>\n",
            false
        )
        .is_empty()
    );
}

/// An object URL written in an attribute is accepted when current,
///  refreshed when stale,
///  reported when its file is gone,
///  and returned to a relative link when its file left LFS.
#[test]
fn html_object_urls_track_the_current_oid() {
    let url: String = gallery_url();
    assert!(lint(format!("<img src=\"{url}\">\n").as_str(), false).is_empty());
    assert_eq!(
        fix(format!("<source srcset=\"{BASE}/{STALE_OID}/{GALLERY} 2x\">\n").as_str()),
        format!("<source srcset=\"{url} 2x\">\n")
    );
    let gone: Vec<Diagnostic> = lint(
        format!("<img src=\"{BASE}/{CURRENT_OID}/package/player/asset/readme/gone.png\">\n")
            .as_str(),
        false,
    );
    assert_eq!(gone.len(), 1);
    assert!(gone[0].fix.is_none());
    assert_eq!(
        gone[0].message,
        "Object URL names package/player/asset/readme/gone.png, which no longer exists in the repository."
    );
    assert_eq!(
        fix(format!("<img src=\"{BASE}/{CURRENT_OID}/{PLAIN}\">\n").as_str()),
        "<img src=\"asset/readme/plain.svg\">\n"
    );
}

/// One fix pass reaches a fixed point in HTML too,
///  and a finding is anchored at the tag that writes the attribute.
#[test]
fn html_fixes_settle_and_anchor_at_the_tag() {
    let once: String = fix("<img src=\"asset/readme/shot.png\">\n");
    assert_eq!(fix(once.as_str()), once);
    assert!(lint(once.as_str(), false).is_empty());

    let findings: Vec<Diagnostic> = lint(
        "# Title\n\n<picture>\n  <img src=\"asset/readme/shot.png\">\n</picture>\n",
        false,
    );
    assert_eq!(findings.len(), 1);
    assert_eq!(findings[0].labels[0].span.line, 4);
    assert_eq!(findings[0].labels[0].span.column, 3);
    assert_eq!(findings[0].code, "markdown/lfs-image-url");
}

/// A leading BOM and astral characters before and after an HTML tag leave every other byte identical.
#[test]
fn html_bom_and_astral_text_keep_exact_byte_edits() {
    let url: String = gallery_url();
    let source: &str = "🚀 <img alt=\"🚀\" src=\"asset/readme/shot.png\"> 🚀\n";
    assert_eq!(
        fix(source),
        format!("🚀 <img alt=\"🚀\" src=\"{url}\"> 🚀\n")
    );
    let findings: Vec<Diagnostic> = lint(source, false);
    assert_eq!(findings.len(), 1);
    let edit = &findings[0].fix.as_ref().expect("fix").edits[0];
    assert_eq!(&source[edit.start..edit.end], "asset/readme/shot.png");
    let with_bom: String = format!("\u{feff}{source}");
    let shifted: Vec<Diagnostic> = lint(with_bom.as_str(), false);
    let shifted_edit = &shifted[0].fix.as_ref().expect("fix").edits[0];
    assert_eq!(
        &with_bom[shifted_edit.start..shifted_edit.end],
        "asset/readme/shot.png"
    );
}
