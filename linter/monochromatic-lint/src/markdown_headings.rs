//! What:
//!  Heading-level,
//!  single-title and emphasis-heading checks.
//! Why:
//!  Read levels and distinguish inline emphasis from section titles on the same native tree.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // Inspect headings and misplaced section titles without parsing the file again.
//! ```

/// Import the diagnostic and severity types that heading findings are reported with.
use crate::diagnostic::{
    Diagnostic,
    Severity,
};
/// Import node findings and the processing failure reported when the document's structure cannot be walked.
use crate::markdown_finding::{
    finding,
    structure_failure,
};
/// Import the parsed Markdown source whose heading structure is inspected.
use crate::markdown_source::{
    MarkdownError,
    MarkdownSource,
};
/// Import native heading data and shared finding construction.
use satteri_ast::mdast::{
    MdastNodeType,
    decode_heading_data,
};

/// Report heading-depth increases larger than one after the first heading.
pub fn heading_increment(
    context: &MarkdownSource,
    severity: Severity,
) -> Vec<Diagnostic> {
    let mut findings = Vec::new();
    let mut previous = 0_u8;
    for id in context.visible_nodes() {
        if context.kind(*id) != MdastNodeType::Heading {
            continue;
        }
        let depth = decode_heading_data(context.data(*id)).depth;
        if previous != 0 && depth > previous + 1 {
            findings.push(finding(
                context,
                *id,
                "markdown/heading-increment",
                severity,
                format!("Heading level jumps from {previous} to {depth}; increment by one."),
                None,
            ));
        }
        previous = depth;
    }
    return findings;
}

/// Report every h1 after the first;
///  frontmatter titles are not headings.
pub fn single_h1(
    context: &MarkdownSource,
    severity: Severity,
) -> Vec<Diagnostic> {
    let mut findings = Vec::new();
    let mut count = 0;
    for id in context.visible_nodes() {
        if context.kind(*id) != MdastNodeType::Heading {
            continue;
        }
        if decode_heading_data(context.data(*id)).depth != 1 {
            continue;
        }
        count += 1;
        if count > 1 {
            findings.push(finding(
                context,
                *id,
                "markdown/single-h1",
                severity,
                String::from("Multiple top-level headings; a document should have a single h1."),
                None,
            ));
        }
    }
    return findings;
}

/// Identify misplaced titles and the paragraphs that own them.
#[path = "markdown_section_labels.rs"]
mod section_labels;

/// Build content edits only when the original section gives them a clear boundary.
#[path = "markdown_section_repairs.rs"]
mod section_repairs;

/// What:
///  Detect section titles in prose and lists through the existing heading rule.
/// Why:
///  A bold title paragraph can also be a list label.
///  A single check owns the diagnostic and the complete sibling edit.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function check(doc: MarkdownSource, severity: Severity): Diagnostic[];
/// ```
fn check_labels(
    doc: &MarkdownSource,
    severity: Severity,
) -> Result<Vec<Diagnostic>, MarkdownError> {
    // Collect reports before deciding which labels can safely move together.
    let mut out = Vec::new();
    let positions = section_labels::collect(doc, severity, &mut out)?;
    if !positions.is_empty() {
        section_repairs::attach_repairs(doc, &positions, &mut out)?;
    }
    return Ok(out);
}

/// Preserve the diagnostic for a failed bounded walk instead of returning partial findings.
pub fn no_emphasis_as_heading(
    doc: &MarkdownSource,
    severity: Severity,
) -> Vec<Diagnostic> {
    // The failure has the source offset of the damaged index.
    match check_labels(doc, severity) {
        Ok(found) => return found,
        Err(error) => return vec![structure_failure(doc, section_labels::RULE, error)],
    }
}
