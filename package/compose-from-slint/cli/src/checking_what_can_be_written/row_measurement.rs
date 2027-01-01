//! Refuses images and lists whose size a layout cannot know without drawing them.
//!
//! What:
//! `refuse_unmeasurable_dynamic_rows` walks each repeated or conditional child of a layout,
//! `walk_unmeasurable_row` visits its subtree,
//! and `has_fixed_width_and_height` accepts an element that wrote both fixed lengths.
//! Why:
//! a pure layout size function that guesses smaller breaks every parent layout.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! function refuseUnmeasurableDynamicRows(layout: Element, refusals: string[]): void
//! ```

/// What:
/// `use std::cell::RefCell;` imports the interior-mutability cell compiler element records live in.
/// Why:
/// a repeated row's child is an `Rc<RefCell<Element>>` in the same element tree.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Objects are mutable references in JS; no RefCell wrapper is needed.
/// ```
use std::cell::RefCell;

/// What:
/// `use std::rc::Rc;` imports the shared pointer compiler elements live in.
/// Why:
/// walking a row follows shared child element cells without copying them.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Objects are garbage collected; no reference-count type is needed.
/// ```
use std::rc::Rc;

/// What:
/// `use super::refusal_lines_and_name_lists::Refusals;` imports the shared refusal list type.
/// Why:
/// the row walk appends one refusal line for each unmeasurable element it meets.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { Refusals } from './refusal_lines_and_name_lists';
/// ```
use super::refusal_lines_and_name_lists::Refusals;

/// What:
/// `use super::source_locations::location_of_element;` imports the element's written location.
/// Why:
/// each refusal names the file and line of the image or list inside the row.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { locationOfElement } from './source_locations';
/// ```
use super::source_locations::location_of_element;

/// What:
/// `use crate::image_source_size::natural_size;` imports the picture file header reader.
/// Why:
/// a picture whose source file header is readable already has the size Slint gives it before drawing.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { naturalSize } from '../image_source_size';
/// ```
use crate::image_source_size::natural_size;

/// What:
/// `use i_slint_compiler::expression_tree::Expression;` imports Slint's resolved expression record.
/// Why:
/// the Image source binding's expression is walked to find every written picture reference.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { Expression } from 'i-slint-compiler/expression_tree';
/// ```
use i_slint_compiler::expression_tree::Expression;

/// What:
/// `refuse_unmeasurable_dynamic_rows(layout, refusals)` refuses images and lists inside a layout's `for` or `if` child.
/// Why:
/// their size is only known after drawing,
/// and a size function that guesses smaller breaks every parent layout.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function refuseUnmeasurableDynamicRows(layout: Element, refusals: string[]): void { ... }
/// ```
pub(super) fn refuse_unmeasurable_dynamic_rows(
    layout: &i_slint_compiler::object_tree::Element,
    refusals: &mut Refusals,
) {
    // One walk per layout, with visited component roots so a cycle cannot repeat forever.
    let mut visited: Vec<usize> = Vec::new();
    for child in layout.children.iter() {
        if child.borrow().repeated.is_none() {
            continue;
        }
        walk_unmeasurable_row(child, refusals, &mut visited);
    }
}

/// What:
/// `walk_unmeasurable_row(element, refusals, visited)` walks one repeated or conditional row's subtree.
/// Why:
/// an unmeasurable element can sit at the row root or inside a nested layout or component.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function walkUnmeasurableRow(element: ElementRc, refusals: string[], visited: number[]): void { ... }
/// ```
fn walk_unmeasurable_row(
    element: &Rc<RefCell<i_slint_compiler::object_tree::Element>>,
    refusals: &mut Refusals,
    visited: &mut Vec<usize>,
) {
    // Skip an element already visited through a component reference.
    let ptr = Rc::as_ptr(element) as usize;
    if visited.contains(&ptr) {
        return;
    }
    visited.push(ptr);
    // Read the base type, children and source location before releasing the borrow.
    let (base_type, children, location) = {
        let borrowed = element.borrow();
        (
            borrowed.base_type.clone(),
            borrowed.children.clone(),
            location_of_element(&borrowed),
        )
    };
    match base_type {
        // An image with a readable source file has the source's size before drawing; an unknown picture stays refused.
        i_slint_compiler::element_type::ElementType::Builtin(builtin)
            if matches!(builtin.name.as_str(), "Image" | "ImageItem")
                && !has_fixed_width_and_height(element)
                && !image_source_is_measurable(element) =>
        {
            refusals.push(format!(
                "{location}: `{}` inside a layout's repeated or conditional child can't be written as Compose yet because its size is only known by drawing it",
                builtin.name
            ));
        }
        // A component's definition may hold the unmeasurable element.
        i_slint_compiler::element_type::ElementType::Component(component) => {
            walk_unmeasurable_row(&component.root_element, refusals, visited);
        }
        _ => {}
    }
    // Walk nested elements of this row in declaration order.
    for child in children {
        walk_unmeasurable_row(&child, refusals, visited);
    }
}

/// What:
/// `image_source_is_measurable(element)` says whether every written `@image-url` in the picture's source has a readable file size.
/// Why:
/// a picture with a readable source has its natural size before drawing,
/// while a missing or unreadable source can only be measured by drawing it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function imageSourceIsMeasurable(element: ElementRc): boolean {
///   const source = realBindings.find(([name, cell]) => name === 'source' && cell.fromSource);
///   if (source === undefined) return true;
///   let measurable = true;
///   source.expression.visitRecursive(node => { if (node is ImageReference && naturalSize(node) === undefined) measurable = false; });
///   return measurable;
/// }
/// ```
fn image_source_is_measurable(
    element: &Rc<RefCell<i_slint_compiler::object_tree::Element>>
) -> bool {
    // Find the written source binding, or accept the absent picture's zero size when none exists.
    let source_expression = {
        let borrowed = element.borrow();
        let mut found: Option<Expression> = None;
        for (name, cell) in borrowed.real_bindings() {
            if name.as_str() != "source" {
                continue;
            }
            let binding = cell.borrow();
            if binding.from_source {
                found = Some(binding.expression.clone());
            }
        }
        found
    };
    let Some(expression) = source_expression else {
        return true;
    };
    // Every written picture reference in the binding must have a readable size.
    let mut measurable = true;
    expression.visit_recursive(&mut |node| {
        if let Expression::ImageReference {
            resource_ref,
            ..
        } = node
            && natural_size(resource_ref).is_none()
        {
            measurable = false;
        }
    });
    return measurable;
}

/// What:
/// `has_fixed_width_and_height(element)` says whether both axes have an explicit non-percent length binding.
/// Why:
/// such an element's cell size is known from its constraints without drawing it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function hasFixedWidthAndHeight(element: ElementRc): boolean { ... }
/// ```
fn has_fixed_width_and_height(
    element: &Rc<RefCell<i_slint_compiler::object_tree::Element>>
) -> bool {
    // Check both axes for a source-bound fixed length.
    let borrowed = element.borrow();
    let mut fixed_width = false;
    let mut fixed_height = false;
    for (name, cell) in borrowed.real_bindings() {
        let binding = cell.borrow();
        if !binding.from_source
            || binding.expression.ty() == i_slint_compiler::langtype::Type::Percent
        {
            continue;
        }
        if name.as_str() == "width" {
            fixed_width = true;
        }
        if name.as_str() == "height" {
            fixed_height = true;
        }
    }
    return fixed_width && fixed_height;
}
