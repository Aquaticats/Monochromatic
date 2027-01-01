//! Declares an element's Kotlin fields and installs every written binding of one element.
//!
//! What:
//! `emit_declared_fields` writes one Prop or Cb per written property and callback,
//! and `emit_bindings_for_field` writes handlers,
//! property bindings,
//! two-way links,
//! state machines,
//! test tags and layout cells for one element.
//! Why:
//! a component state class holds all written members and installs its bindings once at construction.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // methods on Writer declaring fields and emitting bindings
//! ```

/// What:
/// `use super::support::binding_field_name;` imports the shared callback field mapping.
/// Why:
/// callback bindings target the support item state's handler field names.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { bindingFieldName } from './support';
/// ```
use super::support::binding_field_name;

/// What:
/// `use super::super::writer_state::Writer;` imports the writer state whose expression and binding writers render values.
/// Why:
/// each binding's expression and property target become Kotlin through the writer.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Writer } from '../mod';
/// ```
use super::super::writer_state::Writer;

/// What:
/// `use super::super::element::{ComponentCtx, callback_signature, is_popup_window};` imports the scope table and element checks.
/// Why:
/// a binding becomes a callback handler when its name declares one,
/// and popup bindings wait for the popup's content scope.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { callbackSignature, isPopupWindow, type ComponentCtx } from '../element';
/// ```
use super::super::element::{
    ComponentCtx,
    callback_signature,
    is_popup_window,
};

/// What:
/// `use super::super::names;` imports Kotlin name helpers.
/// Why:
/// declared fields and test tags spell written names as Kotlin identifiers.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as names from '../names';
/// ```
use super::super::names;

/// What:
/// `use i_slint_compiler::native_class::PropertyVisibility;` imports which declarations are private.
/// Why:
/// an app-drawn state exposes only the component's public properties,
/// callbacks and functions.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { PropertyVisibility } from 'i-slint-compiler/native_class';
/// ```
use i_slint_compiler::native_class::PropertyVisibility;

/// What:
/// `use super::super::literals::kotlin_string;` escapes a written id for a Kotlin string literal.
/// Why:
/// a written element id becomes a quoted test tag.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { kotlinString } from '../literals';
/// ```
use super::super::literals::kotlin_string;

/// What:
/// `use super::super::{element_ptr, source_binding_is_percent};` imports the address helper and percent binding check.
/// Why:
/// layout cell lambdas match elements by address and percent preferred sizes are refused by name.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { elementPtr, sourceBindingIsPercent } from '../mod';
/// ```
use super::super::element_sizes_and_addresses::{
    element_is_layout,
    element_ptr,
    fills_parent_cross_axis,
    source_binding_is_percent,
};

/// What:
/// `use crate::checking_what_can_be_written::{location_of_binding, location_of_element, location_of_property_declaration};`
/// imports location text helpers.
/// Why:
/// a refused declaration,
/// binding or element names its written `.slint` line.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { locationOfBinding, locationOfElement, locationOfPropertyDeclaration } from '../checking_what_can_be_written';
/// ```
use crate::checking_what_can_be_written::{
    location_of_binding,
    location_of_element,
    location_of_property_declaration,
};

/// What:
/// `use i_slint_compiler::element_type::ElementType;` imports the base-kind enum.
/// Why:
/// the window icon,
/// Path elements and layout cells depend on whether an element is a builtin,
/// a component or a global.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { ElementType } from 'i-slint-compiler/element_type';
/// ```
use i_slint_compiler::element_type::ElementType;

/// What:
/// `use i_slint_compiler::langtype::Type;` imports Slint's resolved type enum.
/// Why:
/// declared callbacks,
/// functions and properties are typed by their Slint type.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { Type } from 'i-slint-compiler/langtype';
/// ```
use i_slint_compiler::langtype::Type;

/// What:
/// `use std::fmt::Write;` brings `writeln!` for building field and binding lines in a String.
/// Why:
/// declarations and bindings are appended to the state class text.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // template literals
/// ```
use std::fmt::Write;

/// What:
/// `use std::rc::Rc;` imports the shared pointer component records live in.
/// Why:
/// the selected root test compares the owning component's address.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Objects are garbage collected; no reference-count type is needed.
/// ```
use std::rc::Rc;

/// What:
/// `impl Writer` here declares an element's fields and writes every source binding of one element.
/// Why:
/// properties become Prop fields,
/// callbacks become handler lambdas and state-only properties still get a binding.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // methods on Writer declaring fields and emitting bindings
/// ```
impl Writer {
    /// What:
    /// `emit_declared_fields(component, out, indent)` writes one `Prop` or `Cb` field per written member.
    /// Why:
    /// properties and callbacks declared in the `.slint` file become fields under their written names.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// emitDeclaredFields(component: Component, out: string, indent: string): void
    /// ```
    pub(crate) fn emit_declared_fields(
        &mut self,
        element: &i_slint_compiler::object_tree::Element,
        out: &mut String,
        indent: &str,
        include_private: bool,
    ) {
        // Read declarations from the element.
        let declarations = element.property_declarations.clone();
        for (name, declaration) in declarations {
            // Skip compiler-internal layout-info properties.
            if name.contains("layoutinfo") || name.contains("layout-info") {
                continue;
            }
            // An app-drawn state exposes only the component's public members.
            if !include_private && declaration.visibility == PropertyVisibility::Private {
                continue;
            }
            // Set the refusal location to the declared member's written line.
            self.current_location = location_of_property_declaration(&declaration, element);
            // Kotlin field name of this written member.
            let field = names::property_field(&name);
            match &declaration.property_type {
                // A callback becomes a `Cb` handler field with its function type.
                Type::Callback(signature) => {
                    let callback_type = self.callback_type(signature);
                    writeln!(out, "{indent}val {field} = Cb<{callback_type}>()")
                        .expect("writing into a String cannot fail");
                }
                // A user function is written as a method on its state class or global object.
                Type::Function(_) => {}
                // A property becomes a `Prop` field with its Kotlin type and default.
                property_type => {
                    let kotlin_type = self.ty(property_type);
                    let default = self.default_value(property_type);
                    writeln!(out, "{indent}val {field} = Prop<{kotlin_type}>({default})")
                        .expect("writing into a String cannot fail");
                }
            }
        }
    }

    /// What:
    /// `emit_absolute_position_readers(ctx, scope_index, out, indent)` marks the states that record their window place.
    /// Why:
    /// only an element whose written code reads or watches `absolute-position` needs its place on every layout pass.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// emitAbsolutePositionReaders(ctx, scopeIndex, out, indent): void { ... }
    /// ```
    pub(crate) fn emit_absolute_position_readers(
        &self,
        ctx: &ComponentCtx,
        scope_index: usize,
        out: &mut String,
        indent: &str,
    ) {
        for field in &ctx.scopes[scope_index].fields {
            // Leave elements no written expression reads at their default zero place.
            if !self
                .absolute_position_readers
                .contains(&super::super::element_sizes_and_addresses::element_ptr(&field.element))
            {
                continue;
            }
            // The state path whose flag the layout modifier reads.
            let prefix = if field.is_root {
                String::new()
            } else {
                format!("{}.", field.field)
            };
            writeln!(out, "{indent}{prefix}tracksAbsolutePosition = true")
                .expect("writing into a String cannot fail");
        }
    }

    /// What:
    /// `emit_bindings_for_field(ctx, index, out, indent)` writes every source binding of one element.
    /// Why:
    /// a binding becomes a `Prop.bind { ... }` or a callback handler assignment on the target state.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// emitBindingsForField(ctx: ComponentCtx, index: number, out: string, indent: string): void
    /// ```
    pub(crate) fn emit_bindings_for_field(
        &mut self,
        ctx: &ComponentCtx,
        scope_index: usize,
        index: usize,
        out: &mut String,
        indent: &str,
    ) {
        // Clone the field and its source bindings so no borrow spans writer calls.
        let Some(field) = ctx.scopes[scope_index].fields.get(index).cloned() else {
            return;
        };
        let element = field.element.clone();
        // A PopupWindow's bindings are installed in its content scope when it opens.
        if is_popup_window(&element) {
            return;
        }
        // The target field prefix: empty for the root or a global, `field.` for a child.
        let prefix = if field.is_root {
            String::new()
        } else {
            format!("{bold}.", bold = field.field)
        };
        // An element with states initializes its state machine before any property binding reads it.
        if self.has_states_or_transitions(&element) {
            self.current_location = location_of_element(&element.borrow());
            self.refuse_foreign_state_changes(&element);
            let machine_field = self.state_machine_state_path(&element, ctx);
            let selection = self.state_selection_expression(&element, ctx);
            writeln!(
                out,
                "{indent}{machine_field} = SlintStateSelection {{ {selection} }}"
            )
            .expect("writing into a String cannot fail");
        }
        let bindings: Vec<(String, i_slint_compiler::expression_tree::BindingExpression)> = {
            let borrowed = element.borrow();
            let mut collected = Vec::new();
            for (name, cell) in borrowed.real_bindings() {
                let binding = cell.borrow().clone();
                if binding.from_source {
                    collected.push((name.to_string(), binding));
                }
            }
            collected
        };
        // Mark a child filled on the parent layout's cross axis so its binding does not cap the parent's size.
        for name in ["width", "height"] {
            if fills_parent_cross_axis(&element, name, None) {
                let flag = if name == "width" {
                    "widthFillsParent"
                } else {
                    "heightFillsParent"
                };
                writeln!(out, "{indent}{prefix}{flag} = true")
                    .expect("writing into a String cannot fail");
            }
        }
        // Remember which properties got a binding from the source so state-only ones are not emitted twice.
        let mut emitted_properties: Vec<String> = Vec::new();
        // Render each binding in declaration order.
        for (name, binding) in bindings {
            // The refusal location is the binding's own source line.
            self.current_location = location_of_binding(&binding, &element.borrow());
            // A library style component's inherited bindings are not the screen's source.
            if field.state_class == "ScrollViewElementState"
                && self.current_location.starts_with("builtin:")
            {
                continue;
            }
            // An Android window has no icon of its own, so its written icon stays undrawn.
            let is_window_icon = name == "icon"
                && matches!(
                    &element.borrow().base_type,
                    ElementType::Builtin(builtin)
                        if builtin.name == "Window" || builtin.name == "WindowItem"
                );
            if is_window_icon {
                continue;
            }
            // A declared function's body is written as a method, not as a property binding.
            let is_declared_function = {
                let declared = element.borrow();
                matches!(
                    declared
                        .property_declarations
                        .get(name.as_str())
                        .map(|declaration| return &declaration.property_type),
                    Some(Type::Function(_))
                )
            };
            if is_declared_function {
                // A function on a child element has no generated state class of its own to hold a method.
                if !field.is_root {
                    self.current_location = location_of_binding(&binding, &element.borrow());
                    self.refuse(format!(
                        "function `{name}` on a child element can't be written as Compose yet"
                    ));
                }
                continue;
            }
            // An `init` callback runs in the state's init block after the bindings, not here.
            if name == "init" {
                continue;
            }
            // A two-way placeholder is written as a link in the scope init, not as a property binding.
            if !super::super::two_way::has_ordinary_expression(&binding) {
                continue;
            }
            // A percent preferred size is allowed by Slint but has no percent cell bound in the support yet.
            if source_binding_is_percent(&element, &name)
                && matches!(name.as_str(), "preferred-width" | "preferred-height")
            {
                self.refuse(format!(
                    "percentage `{name}` can't be written as Compose yet"
                ));
                continue;
            }
            // A callback target becomes a handler lambda; a property target becomes a Prop binding.
            if let Some(signature) = callback_signature(&element, &name) {
                let target_field = binding_field_name(&name);
                let target = format!("{prefix}{target_field}");
                let lambda = self.render_handler_lambda(&binding.expression, &signature, ctx);
                writeln!(out, "{indent}{target}.f = {lambda}")
                    .expect("writing into a String cannot fail");
            } else {
                emitted_properties.push(name.clone());
                self.emit_property_binding(
                    out,
                    indent,
                    &prefix,
                    &element,
                    &name,
                    Some(&binding),
                    ctx,
                );
            }
        }
        // Slint's border-radius default fills each corner that has no binding of its own.
        let is_rectangle = matches!(
            &element.borrow().base_type,
            ElementType::Builtin(builtin)
                if matches!(
                    builtin.name.as_str(),
                    "Rectangle" | "BasicBorderRectangle" | "BorderRectangle"
                )
        );
        // A rectangle only needs corner bindings when it writes a common border radius.
        let has_common_radius = {
            let borrowed = element.borrow();
            borrowed.real_bindings().any(|(name, cell)| {
                return name == "border-radius" && cell.borrow().from_source;
            })
        };
        if is_rectangle && has_common_radius {
            // The corner names and their Kotlin field spellings.
            let corner_radii = [
                ("border-top-left-radius", "borderTopLeftRadius"),
                ("border-top-right-radius", "borderTopRightRadius"),
                ("border-bottom-right-radius", "borderBottomRightRadius"),
                ("border-bottom-left-radius", "borderBottomLeftRadius"),
            ];
            // A corner changed by a state already gets its own binding below.
            let state_overrides = self.state_property_names(&element);
            for (corner_name, corner_field) in corner_radii {
                // A written corner or a state override keeps its own value.
                let has_own_source = {
                    let borrowed = element.borrow();
                    borrowed.real_bindings().any(|(name, cell)| {
                        return name == corner_name && cell.borrow().from_source;
                    })
                };
                let has_state_override = state_overrides
                    .iter()
                    .any(|name| return name == corner_name);
                if has_own_source || has_state_override {
                    continue;
                }
                // A missing corner follows the common border radius, as Slint's border-radius pass lowers it.
                writeln!(
                    out,
                    "{indent}{prefix}{corner_field}.bind {{ {prefix}borderRadius.value }}"
                )
                .expect("writing into a String cannot fail");
            }
        }
        // A property changed only by states still needs a binding, with the written default as its base.
        for name in self.state_property_names(&element) {
            if emitted_properties.contains(&name) {
                continue;
            }
            let base_binding = element
                .borrow()
                .binding(&name)
                .map(|binding| return binding.clone());
            self.emit_property_binding(
                out,
                indent,
                &prefix,
                &element,
                &name,
                base_binding.as_ref(),
                ctx,
            );
        }
        // A Path with child command elements binds them into its elements list.
        let is_path = matches!(
            &element.borrow().base_type,
            ElementType::Builtin(builtin) if builtin.name == "Path"
        );
        if is_path {
            // The target prefix is empty for a root Path and `field.` for a child Path.
            let elements_target = if field.is_root {
                String::new()
            } else {
                format!("{}.elements", field.field)
            };
            self.emit_path_elements_binding(&element, &elements_target, ctx, out, indent);
        }
        // A written element id becomes a test tag on the drawn element.
        let written_id = element.borrow().id.to_string();
        let base_type = element.borrow().base_type.clone();
        // A nested `if` or `for` scope has its own root field, but only the window's own root is named root.
        let enclosing_component = element.borrow().enclosing_component.upgrade();
        let is_component_root = enclosing_component
            .as_ref()
            .is_some_and(|component| return Rc::ptr_eq(&component.root_element, &element));
        if field.is_root && is_component_root {
            // Only the selected window's root is named root in Slint's debug tree.
            let is_global = matches!(base_type, ElementType::Global);
            let is_window = matches!(
                &base_type,
                ElementType::Builtin(builtin)
                    if builtin.name == "Window" || builtin.name == "WindowItem"
            );
            let owner_ptr = enclosing_component
                .as_ref()
                .map(|component| return Rc::as_ptr(component) as usize);
            let is_selected_root = owner_ptr == self.root_component;
            if is_selected_root && !is_global && !is_window {
                writeln!(out, "{indent}slintTestId.init(\"root\")")
                    .expect("writing into a String cannot fail");
            }
        } else if !written_id.is_empty() {
            // A scope root's state class inherits `slintTestId`; a child reaches it through its field name.
            let test_id_target = if field.field.is_empty() {
                "slintTestId".to_string()
            } else {
                format!("{}.slintTestId", field.field)
            };
            writeln!(
                out,
                "{indent}{test_id_target}.init({})",
                kotlin_string(&written_id)
            )
            .expect("writing into a String cannot fail");
        }
        // A component instance whose slot is inside a layout tells that layout about its direct cell children.
        if let ElementType::Component(child_component) = &base_type {
            let slot_in_layout = matches!(
                crate::children_slots::accepted_default_slot(child_component),
                Some(slot) if slot.in_layout
            );
            let children = element.borrow().children.clone();
            if slot_in_layout && !children.is_empty() {
                let body =
                    self.layout_cells_lambda_body(ctx, scope_index, &element, &children, None);
                let content_prefix = if field.is_root {
                    String::new()
                } else {
                    format!("{}.", field.field)
                };
                writeln!(
                    out,
                    "{indent}{content_prefix}slintContentCells = {{ {body} }}"
                )
                .expect("writing into a String cannot fail");
            }
        }
        // A layout state holds the cells its pure info functions and its composable solve.
        let is_layout = matches!(
            &base_type,
            ElementType::Builtin(builtin)
                if matches!(
                    builtin.name.as_str(),
                    "HorizontalLayout" | "VerticalLayout" | "FlexboxLayout"
                )
        );
        if is_layout {
            let children = element.borrow().children.clone();
            let slot_insertion = self
                .current_slot
                .as_ref()
                .filter(|slot| return slot.parent_ptr == element_ptr(&element))
                .map(|slot| return slot.insertion_index);
            let body = self.layout_cells_lambda_body(
                ctx,
                scope_index,
                &element,
                &children,
                slot_insertion,
            );
            let target = if field.is_root {
                "cells".to_string()
            } else {
                format!("{}.cells", field.field)
            };
            writeln!(out, "{indent}{target} = {{ {body} }}")
                .expect("writing into a String cannot fail");
        }
        // A non-layout element merges the unplaced children that contribute layout info into its own info.
        if !element_is_layout(&element) {
            for (horizontal, method) in
                [(true, "addLayoutChildrenH"), (false, "addLayoutChildrenV")]
            {
                if let Some(body) =
                    self.layout_children_lambda_body(ctx, scope_index, &element, horizontal)
                {
                    writeln!(out, "{indent}{prefix}{method} {{ {body} }}")
                        .expect("writing into a String cannot fail");
                }
            }
        }
    }
}
