//! Checks one element's kind,
//! written properties and binding expressions.
//!
//! What:
//! `check_element` refuses an unsupported element kind first,
//! then walks every source-written binding,
//! its two-way targets and its expression,
//! and asks `refuse_unmeasurable_dynamic_rows` for layout children.
//! Why:
//! every gap stops the run with the file and line of the written element.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! function checkElement(element: Element, refusals: string[]): void
//! ```

/// What:
/// `use std::rc::Rc;` imports the shared pointer compiler elements live in.
/// Why:
/// the element cell and its component base are shared `Rc` records.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Objects are garbage collected; no reference-count type is needed.
/// ```
use std::rc::Rc;

/// What:
/// `use crate::checking_expressions::check_expression;` imports the expression check.
/// Why:
/// check_element sends each binding expression to the sibling module that knows expression shapes.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { checkExpression } from './checking_expressions';
/// ```
use crate::checking_expressions::check_expression;

/// What:
/// `use super::refusal_lines_and_name_lists::{Refusals, has_name};` imports the shared refusal list and name check.
/// Why:
/// check_element appends refusal lines and compares written property names against the builtin lists.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { hasName, type Refusals } from './refusal_lines_and_name_lists';
/// ```
use super::refusal_lines_and_name_lists::{
    Refusals,
    has_name,
};

/// What:
/// `use super::source_locations::{location_of_binding, location_of_element};` imports the location text helpers.
/// Why:
/// each refused property names its binding line and each refused element names its written line.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { locationOfBinding, locationOfElement } from './source_locations';
/// ```
use super::source_locations::{
    location_of_binding,
    location_of_element,
};

/// What:
/// `use super::property_tables::{LAYOUT_CONSTRAINT_PROPERTIES, builtin_properties};` imports the builtin tables.
/// Why:
/// check_element allows each element's listed properties and the common layout constraints.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { LAYOUT_CONSTRAINT_PROPERTIES, builtinProperties } from './property_tables';
/// ```
use super::property_tables::{
    ALLOWED_ELEMENTS,
    LAYOUT_CONSTRAINT_PROPERTIES,
    builtin_properties,
};

/// What:
/// `use super::element_lookups::{is_callback_name, list_view_delegate};` imports the element lookups.
/// Why:
/// check_element accepts builtin callbacks and recognizes the one allowed ListView delegate.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { isCallbackName, listViewDelegate } from './element_lookups';
/// ```
use super::element_lookups::{
    is_callback_name,
    list_view_delegate,
};

/// What:
/// `use super::row_measurement::refuse_unmeasurable_dynamic_rows;` imports the dynamic row measurement check.
/// Why:
/// a layout's repeated or conditional children must be measurable without drawing them.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { refuseUnmeasurableDynamicRows } from './row_measurement';
/// ```
use super::row_measurement::refuse_unmeasurable_dynamic_rows;

/// What:
/// `fn check_element(element, refusals)` checks one element's kind,
/// each written binding and each expression.
/// Why:
/// an element is refused as a whole first;
/// only a known element has its properties compared.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function checkElement(element: Element, refusals: string[]): void
/// ```
pub(super) fn check_element(
    element: &i_slint_compiler::object_tree::Element,
    element_cell: &Rc<std::cell::RefCell<i_slint_compiler::object_tree::Element>>,
    app_drawn_ids: &std::collections::BTreeSet<String>,
    refusals: &mut Refusals,
) {
    // Determine the builtin class name, or the user component's name.
    let class_name: String = match &element.base_type {
        // A builtin element has the compiler's class name.
        i_slint_compiler::element_type::ElementType::Builtin(builtin) => builtin.name.to_string(),
        // A user component is named by its written id.
        i_slint_compiler::element_type::ElementType::Component(component) => {
            component.id.to_string()
        }
        // Globals and interfaces are not drawn elements.
        i_slint_compiler::element_type::ElementType::Global
        | i_slint_compiler::element_type::ElementType::Interface(_) => return,
        // An unresolved base type cannot be written.
        _ => {
            refusals.push(format!(
                "{}: an element of this kind can't be written as Compose yet",
                location_of_element(element)
            ));
            return;
        }
    };
    // A list view is written when it owns one `for` row model.
    if class_name == "ListView" && list_view_delegate(element).is_none() {
        refusals.push(format!(
            "{}: `ListView` can't be written as Compose yet without one `for` row model",
            location_of_element(element)
        ));
        return;
    }
    // Features left out for now are refused by their own written name and line.
    if matches!(class_name.as_str(), "GridLayout") {
        refusals.push(format!(
            "{}: `{class_name}` can't be written as Compose yet",
            location_of_element(element)
        ));
        return;
    }
    // A component inheriting PopupWindow would need its own window composable, which is not written yet.
    if class_name == "PopupWindow" {
        let is_component_root = element
            .enclosing_component
            .upgrade()
            .is_some_and(|component| return Rc::ptr_eq(&component.root_element, element_cell));
        if is_component_root {
            refusals.push(format!(
                "{}: a component inheriting `PopupWindow` can't be written as Compose yet",
                location_of_element(element)
            ));
            return;
        }
    }
    // A timer must name its interval; without one it could never fire.
    if class_name == "Timer" {
        let has_interval = element.real_bindings().any(|(name, cell)| {
            return name.as_str() == "interval" && cell.borrow().from_source;
        });
        if !has_interval {
            refusals.push(format!(
                "{}: a `Timer` needs an `interval`",
                location_of_element(element)
            ));
            return;
        }
    }
    // A Tooltip writes one child as its tip content; a repeated one or one with another child count is refused.
    if class_name == "Tooltip" {
        let is_conditional = element
            .repeated
            .as_ref()
            .is_some_and(|repeated| return repeated.is_conditional_element);
        let is_repeated = element.repeated.is_some() && !is_conditional;
        if is_repeated {
            refusals.push(format!(
                "{}: a repeated `Tooltip` can't be written as Compose yet",
                location_of_element(element)
            ));
            return;
        }
        if element.children.len() != 1 {
            refusals.push(format!(
                "{}: `Tooltip` without one child can't be written as Compose yet",
                location_of_element(element)
            ));
        }
    }
    // A builtin outside the supported list is refused by its own name and line.
    let builtin = matches!(
        element.base_type,
        i_slint_compiler::element_type::ElementType::Builtin(_)
    );
    if builtin && !has_name(ALLOWED_ELEMENTS, &class_name) {
        refusals.push(format!(
            "{}: `{class_name}` can't be written as Compose yet",
            location_of_element(element)
        ));
        return;
    }
    // The property table of a builtin; user components have none.
    let properties = builtin_properties(&class_name);
    // The list view's delegate child gives the one allowed model row shape.
    let list_view = list_view_delegate(element).is_some();
    // Check every source-written binding on this element.
    for (name, cell) in element.real_bindings() {
        // Borrow the binding record; the borrow ends with this loop iteration.
        let binding = cell.borrow();
        // Compiler-made default bindings are not written.
        if !binding.from_source {
            continue;
        }
        // The property or callback name as written.
        let name_text = name.as_str();
        // A list view computes its content extent, so an explicit content size is refused by its line.
        if list_view
            && matches!(
                name_text,
                "content-height" | "content-width" | "viewport-height" | "viewport-width"
            )
        {
            refusals.push(format!(
                "{}: `ListView` property `{name_text}` can't be written as Compose yet because the list measures its own content",
                location_of_binding(&binding, element)
            ));
            continue;
        }
        // A library style component's inherited bindings are not the screen's source.
        if class_name == "ScrollView"
            && location_of_binding(&binding, element).starts_with("builtin:")
        {
            continue;
        }
        // Determine whether the written name is allowed on this element.
        let allowed = match properties {
            // User components declare their own members.
            None => true,
            // Builtins compare against their list, their callbacks and their own declarations.
            Some(list) => {
                has_name(list, name_text)
                    || has_name(LAYOUT_CONSTRAINT_PROPERTIES, name_text)
                    || is_callback_name(&class_name, name_text)
                    || name_text == "init"
                    || name_text == "forward-focus"
                    || element.property_declarations.contains_key(name_text)
            }
        };
        if !allowed {
            refusals.push(format!(
                "{}: property `{name_text}` of `{class_name}` can't be written as Compose yet",
                location_of_binding(&binding, element)
            ));
            continue;
        }
        // Refuse two-way targets outside a plain property link, naming the feature at its line.
        if !binding.two_way_bindings.is_empty() {
            crate::checking_two_way_bindings::check_two_way_bindings(
                &binding,
                &location_of_binding(&binding, element),
                refusals,
            );
        }
        // A two-way binding or an animation block without a written expression leaves an Invalid placeholder,
        // which the writer links or animates over the property's default instead.
        let invalid_placeholder = (binding.animation.is_some()
            || !binding.two_way_bindings.is_empty())
            && matches!(
                binding.value_expression(),
                i_slint_compiler::expression_tree::Expression::Invalid
            );
        // A window icon is accepted and left undrawn on Android, so its picture expression needs no check.
        let is_window_icon =
            name_text == "icon" && matches!(class_name.as_str(), "Window" | "WindowItem");
        if !invalid_placeholder && !is_window_icon {
            // Walk the binding's expression tree.
            check_expression(&binding.expression, &binding, element, refusals);
        }
    }
    // Children supplied to a component that has no default slot would be silently dropped.
    if let i_slint_compiler::element_type::ElementType::Component(component) = &element.base_type
        && !element.children.is_empty()
        && crate::children_slots::accepted_default_slot(component).is_none()
    {
        refusals.push(format!(
            "{}: children of `{}` can't be written as Compose yet",
            location_of_element(element),
            component.id
        ));
    }
    // Transitions and states are written by the animation module; their expressions are checked by the writer.
    // A layout's size functions cannot know a repeated or conditional row whose content needs drawing to measure.
    if matches!(
        class_name.as_str(),
        "HorizontalLayout" | "VerticalLayout" | "FlexboxLayout"
    ) {
        refuse_unmeasurable_dynamic_rows(element, refusals, app_drawn_ids);
    }
}
