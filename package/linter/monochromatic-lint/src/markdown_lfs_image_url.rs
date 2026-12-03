//! What:
//!  `markdown/lfs-image-url`,
//!  object URLs for images whose target is LFS-tracked.
//! Why:
//!  GitHub renders a relative link to an LFS-tracked image from its pointer,
//!  as a broken image.
//! The rule rewrites such destinations to `<objectBase>/<oid>/<repo path>`,
//!  refreshes a stale oid,
//!  and returns an object URL to a relative link when its target leaves LFS.
//! It reads every form a reader sees as an image in a Markdown file:
//!  a Markdown image,
//!  a definition an image reference resolves to,
//!  and the `src` of an `img` element or
//!  the `srcset` URLs of an `img` or `source` element written as HTML.
//! Edits replace only the written destination;
//!  byte offsets are used directly,
//!  with no
//! UTF-16 or astral-character correction.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // for (const written of imageUrls(document)) classify(written.url) and report with a localized fix
//! ```

/// Import the shared finding model and a single localized replacement.
/// Import the common finding builder and the parsed document.
/// Import the one list of written image destinations.
use crate::{
    diagnostic::{
        Diagnostic,
        Severity,
        Span,
    },
    edits::Edit,
    markdown_finding::finding_at,
    markdown_lfs_context::{
        LfsImageContext,
        LfsImageTarget,
    },
    markdown_lfs_destinations::{
        WrittenImageUrl,
        image_urls,
    },
    markdown_lfs_target::{
        ObjectUrlParts,
        apply_segments,
        object_url_parts,
        relative_link,
        relative_target_path,
    },
    markdown_source::MarkdownSource,
};
/// Import the owned path types of a repository target.
use std::path::{
    Path,
    PathBuf,
};

/// What:
///  This rule's identifier in configuration and JSONL `code`.
/// Why:
///  One spelling is shared by every finding the rule emits.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const ID = 'markdown/lfs-image-url';
/// ```
const ID: &str = "markdown/lfs-image-url";

/// What:
///  Build a finding at one written destination,
///  with the fix its replacement names,
///  or without a fix when no replacement is asked for.
/// Why:
///  A finding points at the image or the HTML tag a reader can see,
///  while its fix replaces the destination's own bytes,
///  and a destination this rule cannot find byte-exactly is left for a person to edit.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function imageFinding({ context, written, severity, message, replacement }): Diagnostic;
/// ```
fn image_finding(
    context: &MarkdownSource,
    written: &WrittenImageUrl,
    severity: Severity,
    message: String,
    replacement: Option<String>,
) -> Diagnostic {
    // What: the span a reader sees the finding at, which is the image or the tag.
    // Why: the anchor is a byte range, and a span also carries the line and column a report prints.
    let anchor: Span = context.span(written.anchor.0, written.anchor.1 - written.anchor.0);
    // What: the replacement to write, or the report-only finding a caller without one gets.
    // Why: a missing file is reported without a fix, and every other outcome rewrites the destination's bytes.
    let Some(written_replacement) = replacement else {
        return finding_at(context, anchor, ID, severity, message, None);
    };
    let Some((start, end)): Option<(usize, usize)> = written.edit_span else {
        return finding_at(
            context,
            anchor,
            ID,
            severity,
            format!("{message} (written URL not located; edit by hand)"),
            None,
        );
    };
    return finding_at(
        context,
        anchor,
        ID,
        severity,
        message,
        Some(Edit {
            start,
            end,
            replacement: written_replacement,
        }),
    );
}

/// What:
///  Check a destination already under the object base.
/// Why:
///  The embedded oid must match the file's current oid,
///  the path must still exist,
///  and a
/// target that stopped being LFS-tracked returns to a relative link.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function checkObjectUrl({ context, written, lfs }): Diagnostic | undefined;
/// ```
fn check_object_url(
    context: &MarkdownSource,
    written: &WrittenImageUrl,
    severity: Severity,
    lfs: &LfsImageContext,
) -> Option<Diagnostic> {
    let parts: ObjectUrlParts = object_url_parts(written.url.as_str(), lfs.object_base.as_str())?;
    let path: &str = parts.repo_relative_path.as_str();
    match lfs.resolve_target(path) {
        LfsImageTarget::Missing => {
            return Some(image_finding(
                context,
                written,
                severity,
                format!("Object URL names {path}, which no longer exists in the repository."),
                None,
            ));
        }
        LfsImageTarget::Plain => {
            let directory: &Path = lfs.file_path.parent()?;
            let target: PathBuf = apply_segments(&lfs.repo_root, path);
            return Some(image_finding(
                context,
                written,
                severity,
                format!(
                    "Object URL names {path}, which is no longer LFS-tracked; link it relatively."
                ),
                Some(relative_link(directory, &target)),
            ));
        }
        LfsImageTarget::Lfs {
            oid,
        } => {
            if oid == parts.oid {
                return None;
            }
            return Some(image_finding(
                context,
                written,
                severity,
                format!("Object URL oid is stale for {path}; update it to the file's current oid."),
                Some(format!("{}/{oid}/{path}", lfs.object_base)),
            ));
        }
    }
}

/// What:
///  Check a relative destination.
/// Why:
///  An LFS-tracked target gets an object URL;
///  anything else is left to other rules.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function checkRelativeUrl({ context, written, lfs }): Diagnostic | undefined;
/// ```
fn check_relative_url(
    context: &MarkdownSource,
    written: &WrittenImageUrl,
    severity: Severity,
    lfs: &LfsImageContext,
) -> Option<Diagnostic> {
    let path: String = relative_target_path(written.url.as_str(), &lfs.file_path, &lfs.repo_root)?;
    let LfsImageTarget::Lfs {
        oid,
    } = lfs.resolve_target(path.as_str())
    else {
        return None;
    };
    return Some(image_finding(
        context,
        written,
        severity,
        String::from(
            "Image targets an LFS-tracked file, which GitHub renders from the pointer as broken; use the object URL.",
        ),
        Some(format!("{}/{oid}/{path}", lfs.object_base)),
    ));
}

/// What:
///  Report every image destination whose written URL needs a change.
/// Why:
///  A relative LFS target and a stale object URL are rewritten,
///  an object URL whose file is gone is reported without a fix,
///  and everything else is left to other rules.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function lfsImageUrl(context, severity, lfs): Diagnostic[];
/// ```
pub fn lfs_image_url(
    context: &MarkdownSource,
    severity: Severity,
    lfs: &LfsImageContext,
) -> Vec<Diagnostic> {
    // What: the prefix every object URL of this repository starts with.
    // Why: a destination under it is checked for its oid, and any other one is checked as a relative path.
    let object_prefix: String = format!("{}/", lfs.object_base);
    let mut findings: Vec<Diagnostic> = Vec::<Diagnostic>::new();
    for written in image_urls(context) {
        let checked: Option<Diagnostic> = if written.url.starts_with(object_prefix.as_str()) {
            check_object_url(context, &written, severity, lfs)
        } else {
            check_relative_url(context, &written, severity, lfs)
        };
        if let Some(diagnostic) = checked {
            findings.push(diagnostic);
        }
    }
    return findings;
}

/// Ported incumbent rule cases plus BOM and astral-offset controls stay outside release artifacts.
#[cfg(test)]
#[path = "markdown_lfs_image_url_tests.rs"]
mod tests;
