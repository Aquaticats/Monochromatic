//! Refuses every element kind,
//! property,
//! function or expression the writer cannot write.
//!
//! What:
//! this folder is the checking stage:
//! `property_tables.rs` holds the builtin property lists,
//! `source_locations.rs` spells a source span as `file:line`,
//! `refusal_lines_and_name_lists.rs` holds the refusal list and name check,
//! `element_lookups.rs` finds a ListView delegate and a builtin callback,
//! `row_measurement.rs` refuses images and lists a layout cannot measure,
//! `element_checks.rs` checks one element and its bindings,
//! and `checking_components.rs` walks each selected component.
//! Why:
//! the plan says a gap stops the run with file and line,
//! with no mode that continues without it.
//!
//! Files in this folder,
//! each using only files listed before it:
//!
//! - `property_tables.rs`
//! - `source_locations.rs`
//! - `refusal_lines_and_name_lists.rs`
//! - `element_lookups.rs`
//! - `row_measurement.rs`
//! - `element_checks.rs`
//! - `checking_components.rs`
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! export * from './checking_components';
//! export * from './source_locations';
//! export * from './property_tables';
//! export * from './refusal_lines_and_name_lists';
//! export * from './element_lookups';
//! ```

/// What:
/// `mod property_tables;` declares the sibling file with the builtin element and property lists.
/// Why:
/// `builtin_properties` answers which written properties each builtin accepts.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // import './property_tables';
/// ```
mod property_tables;

/// What:
/// `mod source_locations;` declares the sibling file that formats source locations.
/// Why:
/// every refusal names the file and line in the `.slint` source a person edits.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // import './source_locations';
/// ```
mod source_locations;

/// What:
/// `mod refusal_lines_and_name_lists;` declares the sibling file with the refusal list type and `has_name`.
/// Why:
/// checker modules share one list type and one whitespace-list lookup.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // import './refusal_lines_and_name_lists';
/// ```
mod refusal_lines_and_name_lists;

/// What:
/// `mod element_lookups;` declares the sibling file that finds ListView delegates and callback names.
/// Why:
/// the checker and the writer both ask which child is a ListView delegate.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // import './element_lookups';
/// ```
mod element_lookups;

/// What:
/// `mod row_measurement;` declares the sibling file that refuses unmeasurable dynamic layout rows.
/// Why:
/// a layout size function cannot know the size of an image or list that needs drawing.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // import './row_measurement';
/// ```
mod row_measurement;

/// What:
/// `mod element_checks;` declares the sibling file that checks one element and its bindings.
/// Why:
/// every element kind,
/// property,
/// callback and expression is checked there.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // import './element_checks';
/// ```
mod element_checks;

/// What:
/// `mod checking_components;` declares the sibling file with the public check entry points.
/// Why:
/// one walk collects a refusal for every unsupported shape before the writer runs.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // import './checking_components';
/// ```
mod checking_components;

/// What:
/// `pub use checking_components::{check_document, check_components, collect_refusals};` exposes the checker entry points.
/// Why:
/// the library calls `check_components` and `collect_refusals` by the module's public path.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export { checkDocument, checkComponents, collectRefusals } from './checking_components';
/// ```
pub use self::checking_components::{
    check_components,
    check_components_with_app_drawn,
    check_document,
    collect_refusals,
};

/// What:
/// `pub(crate) use refusal_lines_and_name_lists::{Refusals, has_name};` exposes the shared refusal list and name check.
/// Why:
/// expression checks take the same refusal list and whitespace-separated name list.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export type { Refusals } from './refusal_lines_and_name_lists';
/// export { hasName } from './refusal_lines_and_name_lists';
/// ```
pub(crate) use self::refusal_lines_and_name_lists::{
    Refusals,
    has_name,
};

/// What:
/// `pub use source_locations::{format_location, location_of_binding, location_of_element, location_of_property_declaration};`
/// exposes the location text helpers.
/// Why:
/// children slot checks and writer refusals name the same `file:line` shape.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export { formatLocation, locationOfBinding, locationOfElement, locationOfPropertyDeclaration } from './source_locations';
/// ```
pub use self::source_locations::{
    format_location,
    location_of_binding,
    location_of_element,
    location_of_property_declaration,
};

/// What:
/// `pub(crate) use element_lookups::list_view_delegate;` exposes the ListView delegate lookup.
/// Why:
/// the writer and the animation helpers use the same delegate child the checker accepted.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export { listViewDelegate } from './element_lookups';
/// ```
pub(crate) use self::element_lookups::list_view_delegate;

/// What:
/// `pub use property_tables::{ALLOWED_ELEMENTS, SUPPORTED_FUNCTIONS};` exposes the builtin element and function lists.
/// Why:
/// expression checks compare function names against the same list the element checker uses.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export { ALLOWED_ELEMENTS, SUPPORTED_FUNCTIONS } from './property_tables';
/// ```
pub use self::property_tables::{
    ALLOWED_ELEMENTS,
    SUPPORTED_FUNCTIONS,
};

/// What:
/// `pub(crate) use property_tables::UNSUPPORTED_TEXT_INPUT_PROPERTIES;` exposes the left-out TextInput properties.
/// Why:
/// expression checks refuse a read of one of those properties by name and line.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export { UNSUPPORTED_TEXT_INPUT_PROPERTIES } from './property_tables';
/// ```
pub(crate) use self::property_tables::UNSUPPORTED_TEXT_INPUT_PROPERTIES;
