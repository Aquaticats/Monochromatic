//! Formats a syntax span or a declaration's written place as `file:line`.
//!
//! What:
//! `format_location`,
//! `location_of_element`,
//! `location_of_property_declaration` and
//! `location_of_binding` build the location prefix every refusal and writer message carries.
//! Why:
//! one formatter keeps the `file:line` text the same for the checker and the writer.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // location text helpers
//! ```

/// What:
/// `use i_slint_compiler::diagnostics::Spanned` brings `to_source_location()` for syntax nodes.
/// Why:
/// a refusal must carry the line of the element a person edits.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// interface Spanned { toSourceLocation(): SourceLocation }
/// ```
use i_slint_compiler::diagnostics::Spanned;

/// What:
/// `location_of_element(element)` formats the first source location of an element as `file:line`.
/// Why:
/// every refusal names the file and line in the `.slint` source a person edits.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function locationOfElement(element: Element): string
/// ```
pub fn location_of_element(element: &i_slint_compiler::object_tree::Element) -> String {
    // Read the first debug entry, which carries the written syntax node.
    match element.debug.first() {
        // Format the syntax node's source location.
        Some(debug) => return format_location(&debug.node.to_source_location()),
        // A compiler-made element has no written line.
        None => return "<compiler-made element>".to_string(),
    }
}

/// What:
/// `location_of_property_declaration(declaration, element)` formats the declaration's own span,
/// or the element's line when absent.
/// Why:
/// a refused function or property declaration must name the line where it is written,
/// not the component's first line.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function locationOfPropertyDeclaration(declaration: PropertyDeclaration, element: Element): string {
///   return declaration.node ? formatLocation(declaration.node.toSourceLocation()) : locationOfElement(element);
/// }
/// ```
pub fn location_of_property_declaration(
    declaration: &i_slint_compiler::object_tree::PropertyDeclaration,
    element: &i_slint_compiler::object_tree::Element,
) -> String {
    // Use the declaration's own syntax node when the compiler recorded one.
    match declaration.node.as_ref() {
        // This node carries the written declaration line.
        Some(node) => return format_location(&node.to_source_location()),
        // Without a node the element's line stands in.
        None => return location_of_element(element),
    }
}

/// What:
/// `location_of_binding(binding, element)` formats the binding's own span,
/// or the element's line when absent.
/// Why:
/// a property refusal should point at the written property,
/// not the whole element.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function locationOfBinding(binding, element): string
/// ```
pub fn location_of_binding(
    binding: &i_slint_compiler::expression_tree::BindingExpression,
    element: &i_slint_compiler::object_tree::Element,
) -> String {
    // Use the binding's own span when the compiler recorded one.
    match binding.span.as_ref() {
        // The binding wrote this span.
        Some(span) => return format_location(span),
        // Without one the element's line stands in.
        None => return location_of_element(element),
    }
}

/// What:
/// `format_location(span)` renders a source location as `path:line`.
/// Why:
/// one function keeps every refusal's location text the same shape.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function formatLocation(span: SourceLocation): string { return `${span.file}:${span.line}`; }
/// ```
pub fn format_location(span: &i_slint_compiler::diagnostics::SourceLocation) -> String {
    // The byte offset of the span in its source file.
    let offset = span.span.offset;
    // Ask the source file for the one-based line at that offset.
    let (line, _column) = match &span.source_file {
        // A file record knows its line and column at the offset.
        Some(file) => file.line_column(offset, i_slint_compiler::diagnostics::ByteFormat::Utf8),
        // Without a file record the line is unknown.
        None => (0, 0),
    };
    // The file path, or empty when the span has none.
    let file = span
        .source_file
        .as_ref()
        .map_or(String::new(), |source_file| {
            return source_file.path().as_native_path().map_or_else(
                || return source_file.path().to_string(),
                |path| return path.display().to_string(),
            );
        });
    // Build `file:line`.
    return format!("{file}:{line}");
}
