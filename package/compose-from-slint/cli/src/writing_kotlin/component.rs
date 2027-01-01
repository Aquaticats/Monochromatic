//! Writes one component's state class,
//! init bindings and composable.
//!
//! What:
//! the state class holds every written property,
//! callback and element state under its written name,
//! its init block installs the written bindings once,
//! and the composable draws the written tree in declaration order.
//! Why:
//! one state class and one composable per written component keeps the written names readable,
//! and installing bindings in the state keeps Compose composition free of property writes.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // methods on Writer emitting a component and a global object
//! ```

// What: `use super::element::{ComponentCtx, callback_signature};` imports the field table and callback lookup.
// Why: fields and bindings need the element state class and declared callback signatures.
//
// In TS you'd write (pseudocode):
// ```ts
// import { ComponentCtx, callbackSignature } from './element';
// ```
use super::element::{
    ComponentCtx,
    callback_signature,
};

// What: `use super::{Writer, names};` imports the writer state and naming helpers.
// Why: class, composable and property names follow one naming rule.
//
// In TS you'd write (pseudocode):
// ```ts
// import { Writer, names } from './mod';
// ```
use super::{
    Writer,
    literals::kotlin_string,
    names,
};

// What: `use crate::checking_what_can_be_written::{location_of_binding, location_of_element};` imports location text.
// Why: a refusal inside a component or binding names the `.slint` file and line.
//
// In TS you'd write (pseudocode):
// ```ts
// import { locationOfBinding, locationOfElement } from '../checking_what_can_be_written';
// ```
use crate::checking_what_can_be_written::{
    location_of_binding,
    location_of_element,
};

// What: `use i_slint_compiler::element_type::ElementType;` imports the base-kind enum.
// Why: a component extending a builtin inherits the root state class; one extending a component extends its class.
//
// In TS you'd write (pseudocode):
// ```ts
// import type { ElementType } from 'i-slint-compiler/element_type';
// ```
use i_slint_compiler::element_type::ElementType;

// What: `use i_slint_compiler::langtype::Type;` imports Slint's type enum.
// Why: declared properties and callbacks are told apart by their type.
//
// In TS you'd write (pseudocode):
// ```ts
// import type { Type } from 'i-slint-compiler/langtype';
// ```
use i_slint_compiler::langtype::Type;

// What: `use i_slint_compiler::object_tree::Component;` imports one written component's early record.
// Why: emitting a component reads its root element, declarations and bindings.
//
// In TS you'd write (pseudocode):
// ```ts
// import type { Component } from 'i-slint-compiler/object_tree';
// ```
use i_slint_compiler::object_tree::Component;

// What: `use std::fmt::Write;` brings `writeln!` for building strings.
// Why: the writer appends Kotlin lines into `String` buffers with formatting.
//
// In TS you'd write (pseudocode):
// ```ts
// // template literals
// ```
use std::fmt::Write;

// What: `use std::rc::Rc;` imports the shared pointer of a compiler component.
// Why: component records are passed around as `Rc<Component>`.
//
// In TS you'd write (pseudocode):
// ```ts
// // Objects are garbage collected; no reference-count type is needed.
// ```
use std::rc::Rc;

impl Writer {
    // What: `emit_global(component, out)` writes one global component as a Kotlin object with `Prop` fields.
    // Why: `Theme.labelLarge` in generated expressions reads this object's property.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // emitGlobal(component: Component, out: string): void
    // ```
    pub(super) fn emit_global(
        &mut self,
        component: &Rc<Component>,
        out: &mut String,
    ) {
        // The Kotlin object name from the written global name.
        let object_name = names::type_name(&component.id);
        // Build the component's field table; globals have only their root field.
        let ctx = ComponentCtx::new(component, self);
        // Set the refusal location to the global's written line.
        self.current_location = location_of_element(&component.root_element.borrow());
        // Open the object declaration.
        writeln!(out, "@Stable\nobject {object_name} {{")
            .expect("writing into a String cannot fail");
        // Declare every written property and callback of the global.
        self.emit_declared_fields(component, &mut *out, "    ");
        // Install the written bindings once when the object is made.
        out.push_str("    init {\n");
        self.emit_bindings_for_field(&ctx, 0, out, "        ");
        out.push_str("    }\n");
        // Close the object.
        out.push_str("}\n\n");
    }

    // What: `emit_component(component, out)` writes one drawn component's state class and composable.
    // Why: every written component gets one state class under its name and one composable of the same name.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // emitComponent(component: Component, out: string): void
    // ```
    pub(super) fn emit_component(
        &mut self,
        component: &Rc<Component>,
        out: &mut String,
    ) {
        // Collect the component's fields and element lookup table.
        let ctx = ComponentCtx::new(component, self);
        // Refusal location for component-level declarations.
        self.current_location = location_of_element(&component.root_element.borrow());
        // The composable name from the written component name.
        let compose_name = names::compose_name(&component.id);
        // The state class name from the written component name.
        let state_class = names::state_class(&component.id);
        // Whether the root inherits a builtin element or another written component.
        let base_type = component.root_element.borrow().base_type.clone();
        // Open the state class, marked stable for Compose.
        writeln!(
            out,
            "@Stable\nopen class {state_class} : {}() {{",
            ctx.base_class
        )
        .expect("writing into a String cannot fail");
        // Declare the component's own written properties and callbacks.
        self.emit_declared_fields(component, &mut *out, "    ");
        // Declare one state field per written child element.
        for field in ctx.fields.iter().skip(1) {
            writeln!(out, "    val {} = {}()", field.field, field.state_class)
                .expect("writing into a String cannot fail");
        }
        // Install every written binding once when the state is made.
        out.push_str("\n    init {\n");
        for index in 0..ctx.fields.len() {
            self.emit_bindings_for_field(&ctx, index, out, "        ");
        }
        out.push_str("    }\n");
        // Close the state class.
        out.push_str("}\n\n");
        // Write the composable.
        writeln!(
            out,
            "@Composable\nfun {compose_name}(state: {state_class}, modifier: Modifier = Modifier) {{"
        )
        .expect("writing into a String cannot fail");
        // Text states measure with the same font and density the composable draws with.
        let text_fields: Vec<String> = ctx
            .fields
            .iter()
            .skip(1)
            .filter(|field| field.state_class == "TextState")
            .map(|field| field.field.clone())
            .collect();
        if !text_fields.is_empty() {
            writeln!(out, "    val metrics = rememberSlintTextMetrics()")
                .expect("writing into a String cannot fail");
            for field in text_fields {
                writeln!(out, "    state.{field}.metrics = metrics")
                    .expect("writing into a String cannot fail");
            }
        }
        match &base_type {
            // A component inheriting another component delegates to that component's composable.
            ElementType::Component(parent) => {
                let parent_name = names::compose_name(&parent.id);
                writeln!(out, "    {parent_name}(state, modifier)")
                    .expect("writing into a String cannot fail");
            }
            // A drawn root draws its background and every written child inside SlintComponent.
            _ => {
                let children = self.render_children(&component.root_element, &ctx);
                writeln!(
                    out,
                    "    SlintComponent(state = state, modifier = modifier) {{\n{children}\n    }}"
                )
                .expect("writing into a String cannot fail");
            }
        }
        // Close the composable.
        out.push_str("}\n\n");
    }

    // What: `emit_declared_fields(component, out, indent)` writes one `Prop` or `Cb` field per written member.
    // Why: properties and callbacks declared in the `.slint` file become fields under their written names.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // emitDeclaredFields(component: Component, out: string, indent: string): void
    // ```
    fn emit_declared_fields(
        &mut self,
        component: &Rc<Component>,
        out: &mut String,
        indent: &str,
    ) {
        // Read declarations from the root element.
        let declarations = component
            .root_element
            .borrow()
            .property_declarations
            .clone();
        for (name, declaration) in declarations {
            // Skip compiler-internal layout-info properties.
            if name.contains("layoutinfo") || name.contains("layout-info") {
                continue;
            }
            // Set the refusal location to the component's written line.
            self.current_location = location_of_element(&component.root_element.borrow());
            // Kotlin field name of this written member.
            let field = names::property_field(&name);
            match &declaration.property_type {
                // A callback becomes a `Cb` handler field with its function type.
                Type::Callback(signature) => {
                    let callback_type = self.callback_type(signature);
                    writeln!(out, "{indent}val {field} = Cb<{callback_type}>()")
                        .expect("writing into a String cannot fail");
                }
                // A user function is not written as a method yet.
                Type::Function(_) => {
                    self.refuse(format!("function `{name}` can't be written as Compose yet"));
                }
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

    // What: `emit_bindings_for_field(ctx, index, out, indent)` writes every source binding of one element.
    // Why: a binding becomes a `Prop.bind { ... }` or a callback handler assignment on the target state.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // emitBindingsForField(ctx: ComponentCtx, index: number, out: string, indent: string): void
    // ```
    fn emit_bindings_for_field(
        &mut self,
        ctx: &ComponentCtx,
        index: usize,
        out: &mut String,
        indent: &str,
    ) {
        // Clone the field and its source bindings so no borrow spans writer calls.
        let Some(field) = ctx.fields.get(index).cloned() else {
            return;
        };
        let element = field.element.clone();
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
        // Render each binding in declaration order.
        for (name, binding) in bindings {
            // The refusal location is the binding's own source line.
            self.current_location = location_of_binding(&binding, &element.borrow());
            // The target field prefix: empty for the root or a global, `field.` for a child.
            let prefix = if field.is_root {
                String::new()
            } else {
                format!("{}.", field.field)
            };
            // An element's `init` callback runs its statements in the state's init block.
            if name == "init" {
                let body = self.statements(&binding.expression, ctx);
                writeln!(out, "{indent}{body}").expect("writing into a String cannot fail");
                continue;
            }
            // A callback target becomes a handler lambda; a property target becomes a Prop binding.
            if let Some(signature) = callback_signature(&element, &name) {
                let target_field = match name.as_str() {
                    "accessible-action-default" => "actionDefault",
                    "accessible-action-increment" => "actionIncrement",
                    "accessible-action-decrement" => "actionDecrement",
                    "accessible-action-set-value" => "actionSetValue",
                    other => return_binding_field(other),
                };
                let target = format!("{prefix}{target_field}");
                // Kotlin parameter names a0, a1, ... for the callback's arguments.
                let parameters = (0..signature.args.len())
                    .map(|position| return format!("a{position}"))
                    .collect::<Vec<String>>()
                    .join(", ");
                let arrow = if parameters.is_empty() {
                    String::new()
                } else {
                    format!("{parameters} -> ")
                };
                let body = self.statements(&binding.expression, ctx);
                writeln!(out, "{indent}{target}.f = {{ {arrow}{body} }}")
                    .expect("writing into a String cannot fail");
            } else {
                let target = format!("{prefix}{}", names::property_field(&name));
                let value = self.ex(&binding.expression, ctx);
                writeln!(out, "{indent}{target}.bind {{ {value} }}")
                    .expect("writing into a String cannot fail");
            }
        }
        // A written element id becomes a test tag on the drawn element.
        let written_id = element.borrow().id.to_string();
        let base_type = element.borrow().base_type.clone();
        if field.is_root {
            // Only the selected window's root is named root in Slint's debug tree.
            let is_global = matches!(base_type, ElementType::Global);
            let is_window = matches!(
                &base_type,
                ElementType::Builtin(builtin)
                    if builtin.name == "Window" || builtin.name == "WindowItem"
            );
            let owner_ptr = element
                .borrow()
                .enclosing_component
                .upgrade()
                .map(|component| return Rc::as_ptr(&component) as usize);
            let is_selected_root = owner_ptr == self.root_component;
            if is_selected_root && !is_global && !is_window {
                writeln!(out, "{indent}slintTestId.init(\"root\")")
                    .expect("writing into a String cannot fail");
            }
        } else if !written_id.is_empty() {
            writeln!(
                out,
                "{indent}{}.slintTestId.init({})",
                field.field,
                kotlin_string(&written_id)
            )
            .expect("writing into a String cannot fail");
        }
        // A layout state holds the cells its pure info functions and its composable solve.
        let is_layout = matches!(
            &base_type,
            ElementType::Builtin(builtin)
                if builtin.name == "HorizontalLayout" || builtin.name == "VerticalLayout"
        );
        if is_layout && !field.is_root {
            let children = element.borrow().children.clone();
            let mut cell_infos: Vec<String> = Vec::new();
            for child in children {
                if let Some(child_field) = ctx.lookup(&child) {
                    cell_infos.push(format!("SlintBoxCell(source = {})", child_field.field));
                }
            }
            writeln!(
                out,
                "{indent}{}.cells = {{ listOf({}) }}",
                field.field,
                cell_infos.join(", ")
            )
            .expect("writing into a String cannot fail");
        }
    }
}

// What: `return_binding_field(name)` keeps an ordinary callback binding on the field of its written name.
// Why: a callback such as `clicked` or `activated` lives under its own camelCase name.
//
// In TS you'd write (pseudocode):
// ```ts
// function returnBindingField(name: string): string { return name; }
// ```
fn return_binding_field(name: &str) -> &str {
    // The callback field name is the written name without separators.
    return match name {
        "clicked" => "clicked",
        "pressed" => "pressedCallback",
        "released" => "releasedCallback",
        "init" => "init",
        _ => name,
    };
}
