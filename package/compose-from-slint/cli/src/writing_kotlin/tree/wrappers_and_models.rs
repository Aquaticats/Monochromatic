//! Place and layout wrappers,
//! model classification and count helpers for the element tree writer.
//!
//! What:
//! `ModelLoop` and `model_loop` classify a `for` model as a count or list,
//! `count_rows_expression` spells a non-negative Int row count,
//! `wrap_layout_semantics` and `wrap_in_place` place elements and layout accessibility,
//! and the place helpers decide sizes,
//! written places and implicit-size centering.
//! Why:
//! the tree,
//! list view and scope writers share one place,
//! model and count rule.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! type ModelLoop = { kind: 'count', expression: Expression } | { kind: 'list', expression: Expression };
//! function modelLoop(expression: Expression): ModelLoop | undefined
//! ```

/// What:
/// `use super::super::writer_state::Writer;` imports the writer state whose expression renderer renders count and place values.
/// Why:
/// row counts and Slint place expressions are rendered through the writer.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Writer } from '../mod';
/// ```
use super::super::writer_state::Writer;

/// What:
/// `use super::super::element::ComponentCtx;` imports the component scope table.
/// Why:
/// count expressions resolve property references through their component context.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { ComponentCtx } from '../element';
/// ```
use super::super::element::ComponentCtx;

/// What:
/// `use super::super::element_sizes_and_addresses::{element_has_content_size, fills_parent_size};` imports the
/// parent-fill and content-size checks.
/// Why:
/// a full-parent child fills its parent's final box,
/// and a full-parent overlay with no content must match that box
/// rather than measure to zero height.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { elementHasContentSize, fillsParentSize } from '../element_sizes_and_addresses';
/// ```
use super::super::element_sizes_and_addresses::{
    element_has_content_size,
    fills_parent_size,
};

/// What:
/// `use super::super::expressions::is_float_model_type;` imports the float model check.
/// Why:
/// a Float count needs no Float conversion while an Int count does before the ceiling.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { isFloatModelType } from '../expressions/mod';
/// ```
use super::super::expressions::is_float_model_type;

/// What:
/// `use i_slint_compiler::element_type::ElementType;` imports the base-kind enum.
/// Why:
/// length lookups follow component inheritance and implicit-size checks inspect builtin kinds.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { ElementType } from 'i-slint-compiler/element_type';
/// ```
use i_slint_compiler::element_type::ElementType;

/// What:
/// `use i_slint_compiler::expression_tree::Expression;` imports Slint's expression record.
/// Why:
/// model classification unwraps casts and matches expression variants.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { Expression } from 'i-slint-compiler/expression_tree';
/// ```
use i_slint_compiler::expression_tree::Expression;

/// What:
/// `use i_slint_compiler::langtype::Type;` imports Slint's resolved type enum.
/// Why:
/// a number model becomes a count and an array or model type becomes a list.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { Type } from 'i-slint-compiler/langtype';
/// ```
use i_slint_compiler::langtype::Type;

/// What:
/// `use i_slint_compiler::object_tree::ElementRc;` imports one element's shared compiler cell.
/// Why:
/// place helpers inspect the element's source bindings and base type.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { ElementRc } from 'i-slint-compiler/object_tree';
/// ```
use i_slint_compiler::object_tree::ElementRc;

/// What:
/// `enum ModelLoop<'a>` says how one `for` model is turned into a Kotlin loop.
/// Why:
/// a count model is a number of rows while an array or untyped model is a Kotlin list.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type ModelLoop = { kind: 'count', expression: Expression } | { kind: 'list', expression: Expression };
/// ```
pub(crate) enum ModelLoop<'a> {
    /// What:
    /// `Count` holds the number expression repeated as this many rows.
    /// Why:
    /// each row of a number model holds its index and needs no list value.
    Count(
        /// What:
        /// the Slint number expression whose value is the row count.
        /// Why:
        /// `count_rows_expression` renders it into a non-negative Int count.
        &'a Expression,
    ),
    /// What:
    /// `List` holds the model expression walked with its index and item.
    /// Why:
    /// each row reads its item from the list at its row index.
    List(
        /// What:
        /// the Slint array or model expression walked once per row.
        /// Why:
        /// the ListView or repeated scope renders it into one Kotlin list snapshot.
        &'a Expression,
    ),
}

/// What:
/// `impl Writer` here writes a count model's row count expression.
/// Why:
/// both a ListView and a repeated scope count rows the same way.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // method on Writer spelling a count model row count
/// ```
impl Writer {
    /// What:
    /// `count_rows_expression` builds the Kotlin row count for one number model.
    /// Why:
    /// both a ListView and a repeated scope count rows the same way.
    pub(crate) fn count_rows_expression(
        &mut self,
        expression: &Expression,
        ctx: &ComponentCtx,
    ) -> String {
        // The rendered count value before the non-negative ceiling.
        let value = self.ex(expression, ctx);
        // A Float count is already a Float; an Int count converts before the ceiling.
        if is_float_model_type(&expression.ty()) {
            return format!("maxOf(0f, {value}).toInt()");
        }
        return format!("maxOf(0f, ({value}).toFloat()).toInt()");
    }
}

/// What:
/// `impl Writer` here wraps a layout in semantics and places an element in SlintPlace.
/// Why:
/// authored layout accessibility and written x,
/// y,
/// width and height wrap a view call without changing the element itself.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // methods on Writer wrapping layout semantics and element places
/// ```
impl Writer {
    /// What:
    /// `wrap_layout_semantics(element, receiver, call)` puts a layout's authored accessibility on its own node.
    /// Why:
    /// a layout element's role,
    /// label and item count must be spoken above its children,
    /// not dropped with the layout.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// wrapLayoutSemantics(element: ElementRc, receiver: string, call: string): string {
    ///   return hasAccessibilityBindings(element) ? `SlintSemantics(${receiver}) { ${call} }` : call;
    /// }
    /// ```
    pub(crate) fn wrap_layout_semantics(
        &self,
        element: &ElementRc,
        receiver: &str,
        call: String,
    ) -> String {
        // Only a layout that writes an accessibility property needs a semantics wrapper node.
        if !has_accessibility_bindings(element) {
            return call;
        }
        // The wrapper applies the layout state's authored semantics to a Box around the layout.
        return format!("SlintSemantics({receiver}) {{\n{call}\n}}");
    }

    /// What:
    /// `wrap_in_place(field_name, call)` wraps a view call in `SlintPlace` reading the state's bounds.
    /// Why:
    /// Slint's x,
    /// y,
    /// width and height place an element inside its parent's box.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// wrapInPlace(statePath: string, call: string): string {
    ///   return `SlintPlace(${statePath}.x.value, ${statePath}.y.value, ${statePath}.width.value, ${statePath}.height.value) { ${call} }`;
    /// }
    /// ```
    pub(crate) fn wrap_in_place(
        &self,
        element: &ElementRc,
        field_name: &str,
        call: &str,
    ) -> String {
        // The state path is the root state or one child field on it.
        let state_path = if field_name.is_empty() {
            "state".to_string()
        } else {
            format!("state.{field_name}")
        };
        if self.use_deferred_place(element) {
            return format!(
                "SlintPlaced({{ {state_path}.x.value }}, {{ {state_path}.y.value }}, {{ {state_path}.width.value }}, {{ {state_path}.height.value }}) {{\n{call}\n}}"
            );
        }
        let (width, height, fill_arguments) = slint_place_size_arguments(&state_path, element);
        return format!(
            "SlintPlace({state_path}.x.value, {state_path}.y.value, {width}, {height}, widthPercent = {state_path}.widthPercent.value, heightPercent = {state_path}.heightPercent.value{fill_arguments}) {{\n{call}\n}}"
        );
    }
}

/// What:
/// `model_loop(expression)` classifies a `for` model expression as a count or a list.
/// Why:
/// a number source repeats rows while an array,
/// model property or conditional list is walked as a Kotlin list.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function modelLoop(expression: Expression): ModelLoop | undefined
/// ```
pub(crate) fn model_loop(expression: &Expression) -> Option<ModelLoop<'_>> {
    // A cast to the model type carries the real source expression inside it.
    if let Expression::Cast {
        from,
        to: Type::Model,
        ..
    } = expression
    {
        return model_loop(from);
    }
    // Inspect the resolved type of the model expression.
    match expression.ty() {
        // A number model repeats its row count times.
        Type::Float32 | Type::Int32 => return Some(ModelLoop::Count(expression)),
        // An array or untyped model is a Kotlin list of rows.
        Type::Array(_) | Type::Model => return Some(ModelLoop::List(expression)),
        // Any other model shape is refused by the writer.
        _ => return None,
    }
}

/// What:
/// `has_accessibility_bindings(element)` says whether an element writes any accessible property or action.
/// Why:
/// only a layout with written accessibility needs the SlintSemantics wrapper around its layout call.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function hasAccessibilityBindings(element: ElementRc): boolean { return realBindings.some(([name, cell]) => name.startsWith('accessible-') && cell.borrow().from_source); }
/// ```
fn has_accessibility_bindings(element: &ElementRc) -> bool {
    // Inspect each source-written binding for an accessibility name.
    let borrowed = element.borrow();
    for (name, cell) in borrowed.real_bindings() {
        // A source-written `accessible-*` property or action needs the semantics wrapper.
        if name.as_str().starts_with("accessible-") && cell.borrow().from_source {
            return true;
        }
    }
    return false;
}

/// What:
/// `has_place_bindings(element)` says whether an element writes x,
/// y,
/// width or height.
/// Why:
/// only an element with a written place is wrapped in SlintPlace;
/// an unplaced text still draws.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function hasPlaceBindings(element: ElementRc): boolean { return ['x','y','width','height'].some(n => sourceBinding(element, n)); }
/// ```
pub(crate) fn has_place_bindings(element: &ElementRc) -> bool {
    // Inspect each binding name for a source-written place property.
    let borrowed = element.borrow();
    for (name, cell) in borrowed.real_bindings() {
        if matches!(name.as_str(), "x" | "y" | "width" | "height") && cell.borrow().from_source {
            return true;
        }
    }
    return false;
}

/// What:
/// `element_has_length_binding(element, property)` says whether an element or an inherited component root writes a length binding.
/// Why:
/// only a written length fixes a placed element's size;
/// an unset or percent axis still fills the parent.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function elementHasLengthBinding(element: ElementRc, property: string): boolean { ... }
/// ```
pub(crate) fn element_has_length_binding(
    element: &ElementRc,
    property: &str,
) -> bool {
    // Walk the element and its component base roots for a source binding on the axis.
    let mut current = element.clone();
    loop {
        let borrowed = current.borrow();
        for (name, cell) in borrowed.real_bindings() {
            if name.as_str() == property {
                let binding = cell.borrow();
                if binding.from_source {
                    return true;
                }
            }
        }
        let base = borrowed.base_type.clone();
        drop(borrowed);
        // A component instance inherits its root element's written size.
        match base {
            ElementType::Component(component) => {
                current = component.root_element.clone();
            }
            _ => return false,
        }
    }
}

/// What:
/// `slint_place_size_arguments(state_path, element)` spells the width,
/// height and fill arguments of SlintPlace.
/// Why:
/// a written zero length must draw at zero,
/// an unset or percent axis must still fill the parent,
/// and an axis written as the parent's own size fills the parent's final box rather than pinning a fixed length.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function placeSizeArgs(statePath: string, element: ElementRc): [string, string, string] { ... }
/// ```
pub(crate) fn slint_place_size_arguments(
    state_path: &str,
    element: &ElementRc,
) -> (String, String, String) {
    // An axis that follows the parent's size fills that box instead of taking a fixed length.
    let fills_width = fills_parent_size(element, "width", None);
    let fills_height = fills_parent_size(element, "height", None);
    // A written fixed length reads the element's Prop; a filled, unset or percent axis passes NaN.
    let width = if !fills_width && element_has_length_binding(element, "width") {
        format!("{state_path}.width.value")
    } else {
        "Float.NaN".to_string()
    };
    let height = if !fills_height && element_has_length_binding(element, "height") {
        format!("{state_path}.height.value")
    } else {
        "Float.NaN".to_string()
    };
    // Named arguments SlintPlace takes after the size and percent arguments for each filled axis.
    let mut fill_arguments = String::new();
    if fills_width {
        fill_arguments.push_str(", fillWidth = true");
    }
    if fills_height {
        fill_arguments.push_str(", fillHeight = true");
    }
    // A full-parent overlay without content fills its parent's final box through Compose's matchParentSize.
    if fills_width && fills_height && !element_has_content_size(element) {
        fill_arguments.push_str(", matchParent = true");
    }
    return (width, height, fill_arguments);
}

/// What:
/// `is_implicit_size_element(element)` says whether an element sizes itself from its content.
/// Why:
/// Slint centers an unplaced text or picture with implicit size in its parent.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function isImplicitSizeElement(element: ElementRc): boolean { return ['Text', 'SimpleText', 'ComplexText', 'Image', 'ImageItem'].includes(element.baseType); }
/// ```
pub(crate) fn is_implicit_size_element(element: &ElementRc) -> bool {
    // Inspect the element's base kind for an implicit-size builtin.
    let borrowed = element.borrow();
    return matches!(
        &borrowed.base_type,
        ElementType::Builtin(builtin)
            if matches!(
                builtin.name.as_str(),
                "Text" | "SimpleText" | "ComplexText" | "Image" | "ImageItem"
            )
    );
}
