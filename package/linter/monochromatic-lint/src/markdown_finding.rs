//! What:
//!  Shared construction for node-anchored Markdown findings.
//! Why:
//!  Rule ports share the same byte coordinates,
//!  optional single-edit fix,
//!  and wire defaults.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // diagnose({ node, ruleId, message, fix })
//! ```

/// Import the common finding and edit models and the native parse interface.
use crate::diagnostic::{
    Diagnostic,
    Severity,
    Span,
};
/// Import the edit and fix types that every finding constructor attaches to a diagnostic.
use crate::edits::{
    Edit,
    Fix,
    FixClass,
};
/// Import the parse error and source model that structure failures are built from.
use crate::markdown_source::{
    MarkdownError,
    MarkdownSource,
};
/// What:
///  Import the shared constructor of `core/processing-failure` findings.
/// Why:
///  A rule that cannot finish must report incomplete processing the same way the engine does.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { processingFailure } from './run-failure';
/// ```
use crate::run_failure::processing_failure;

/// What:
///  Build an owned diagnostic from a rule-visible node.
/// Why:
///  The parser arena can be released after all findings and edits have been collected.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function finding(context, id, rule, severity, message, edit): Diagnostic;
/// ```
pub(crate) fn finding(
    context: &MarkdownSource,
    id: u32,
    rule: &str,
    severity: Severity,
    message: String,
    edit: Option<Edit>,
) -> Diagnostic {
    return finding_at(
        context,
        context.node_span(id),
        rule,
        severity,
        message,
        edit,
    );
}

/// What:
///  Build an owned diagnostic at an explicit source range.
/// Why:
///  A rule can point at bytes inside a node:
///  an HTML attribute's destination sits in a tag whose own start is where the node begins,
///  and a reader looking for the finding should land on the tag it belongs to
///  rather than on the start of a whole HTML block.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function findingAt({ context, span, rule, severity, message, edit }): Diagnostic;
/// ```
pub(crate) fn finding_at(
    context: &MarkdownSource,
    span: Span,
    rule: &str,
    severity: Severity,
    message: String,
    edit: Option<Edit>,
) -> Diagnostic {
    // What: the finding as the wire carries it, before any fix is attached.
    // Why: every rule of this crate builds one through this function,
    //  so filename, severity and code are settled in one place.
    let mut diagnostic: Diagnostic =
        Diagnostic::new(rule, severity, message, context.filename.clone(), span);
    if let Some(source_edit) = edit {
        // Every rule built through this constructor rewrites a token or deletes one;
        //  the line-break rule builds its own whitespace fix.
        diagnostic.fix = Some(Fix {
            class: FixClass::Content,
            edits: vec![source_edit],
        });
    }
    return diagnostic;
}

/// What:
///  Turn a failed ancestor or descendant walk into a processing-failure finding that names the rule which stopped.
/// Why:
///  A rule that cannot read the document's structure has not checked the file.
///  A processing failure
/// makes the run exit with status 2 and stops the fixer,
///  where an empty or partial list would look clean.
/// The zero-width position is the node whose walk failed,
///  in this document's own coordinates;
/// for a virtual document the processor maps it to the host like any other finding.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function structureFailure(context: MarkdownSource, rule: string, error: MarkdownError): Diagnostic;
/// ```
pub(crate) fn structure_failure(
    context: &MarkdownSource,
    rule: &str,
    error: MarkdownError,
) -> Diagnostic {
    return processing_failure(
        context.filename.as_str(),
        context.span(error.offset, 0),
        format!("{rule} could not check this file: {}", error.message),
    );
}
