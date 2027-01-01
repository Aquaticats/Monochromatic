//! Walks every selected component and collects its unsupported shapes.
//!
//! What:
//! `check_document`,
//! `collect_refusals` and `check_components` start from the selected components,
//! follow their base component chains and visit each root element through `check_element`.
//! Why:
//! one complete refusal list stops the run before the writer sees an unwritable element.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! export function collectRefusals(components: Component[]): string[]
//! ```

/// What:
/// `use std::rc::Rc;` imports the shared pointer of a compiler component.
/// Why:
/// selected components are handed around as `Rc<Component>`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Objects are garbage collected; no reference-count type is needed.
/// ```
use std::rc::Rc;

/// What:
/// `use super::element_checks::check_element;` imports the per-element checker.
/// Why:
/// the component walk sends each visited element to the one place that knows its supported shapes.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { checkElement } from './element_checks';
/// ```
use super::element_checks::check_element;

/// What:
/// `use super::refusal_lines_and_name_lists::Refusals;` imports the shared refusal list type.
/// Why:
/// one collected list holds every refusal from every selected component.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { Refusals } from './refusal_lines_and_name_lists';
/// ```
use super::refusal_lines_and_name_lists::Refusals;

/// What:
/// `Document` is one `.slint` file's early document.
/// Why:
/// the check visits every component and element before the writer runs.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { Document } from 'i-slint-compiler/object_tree';
/// ```
use i_slint_compiler::object_tree::Document;

/// What:
/// `use i_slint_compiler::object_tree::Component;` imports one component record.
/// Why:
/// check_components walks selected components and their base chains.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { Component } from 'i-slint-compiler/object_tree';
/// ```
use i_slint_compiler::object_tree::Component;

/// What:
/// `pub fn check_document(document: &Document)` is kept for callers that hold only one document.
/// Why:
/// a caller walking a document directly still gets the same refusals.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export function checkDocument(document: Document): void { ... }
/// ```
pub fn check_document(document: &Document) -> Result<(), String> {
    // Check every component the document declares, including globals and private helpers.
    return check_components(document.inner_components.as_slice());
}

/// What:
/// `pub fn collect_refusals(components)` walks each selected component,
/// its element tree and its
/// base components,
/// returning one refusal line for every unsupported shape it finds.
/// Why:
/// both the normal run and the listing mode need the same complete set of checker refusals.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export function collectRefusals(components: Component[]): string[] { ... }
/// ```
pub fn collect_refusals(
    components: &[Rc<Component>],
    app_drawn_ids: &std::collections::BTreeSet<String>,
) -> Refusals {
    // One collected refusal line per gap.
    let mut refusals: Refusals = Vec::new();
    // Walk each selected component and its inherited base components.
    for component in components {
        // Start with the component and follow its base component chain.
        let mut current: Option<Rc<Component>> = Some(component.clone());
        // Track visited roots so cyclic inheritance cannot repeat forever.
        let mut visited: Vec<usize> = Vec::new();
        while let Some(current_component) = current {
            // An app-drawn component's body is not written, so its elements are not checked.
            if app_drawn_ids.contains(current_component.id.as_str()) {
                break;
            }
            // Identify this root by address to avoid repeating it.
            let address = Rc::as_ptr(&current_component.root_element) as usize;
            if visited.contains(&address) {
                break;
            }
            visited.push(address);
            // Refuse named slots and forwarding that the writer does not place.
            crate::children_slots::collect_slot_refusals(&current_component, &mut refusals);
            // Visit the root element and every element beneath it.
            i_slint_compiler::object_tree::recurse_elem(
                &current_component.root_element,
                &(),
                &mut |element_cell, _parent| {
                    // Borrow the shared element cell for this visit.
                    let element = element_cell.borrow();
                    // Check this element's kind, written properties and expressions.
                    check_element(&element, element_cell, app_drawn_ids, &mut refusals);
                },
            );
            // Follow a component base to check inherited bindings too.
            let base = current_component.root_element.borrow().base_type.clone();
            current = match base {
                i_slint_compiler::element_type::ElementType::Component(parent) => Some(parent),
                _ => None,
            };
        }
    }
    // Hand back every collected refusal line.
    return refusals;
}

/// What:
/// `pub fn check_components(components: &[Rc<Component>]) -> Result<(), String>` walks each selected
/// component,
/// its element tree and its base components,
/// collecting a refusal for every unsupported shape.
/// Why:
/// calling this once before writing makes every gap stop the run with the file and line where it is.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export function checkComponents(components: Component[]): void { ... }
/// ```
pub fn check_components(components: &[Rc<Component>]) -> Result<(), String> {
    // No component is app-drawn in the plain document entry point.
    return check_components_with_app_drawn(components, &std::collections::BTreeSet::new());
}

/// What:
/// `check_components_with_app_drawn(components, app_drawn_ids)` checks selected components leaving drawn bodies alone.
/// Why:
/// an app-drawn component's body is never written,
/// so its elements must not refuse the run.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export function checkComponentsWithAppDrawn(components: Component[], appDrawnIds: Set<string>): void { ... }
/// ```
pub fn check_components_with_app_drawn(
    components: &[Rc<Component>],
    app_drawn_ids: &std::collections::BTreeSet<String>,
) -> Result<(), String> {
    // Collect every refusal the checker finds.
    let refusals = collect_refusals(components, app_drawn_ids);
    // Any gap returns the whole block of refusal lines.
    if !refusals.is_empty() {
        return Err(refusals.join("\n"));
    }
    // A clean document lets the writer run.
    return Ok(());
}
