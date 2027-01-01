//! Writes an app-drawn component's public state,
//! app interface methods and wrapper composable.
//!
//! What:
//! `emit_app_drawn_component` writes the state class and wrapper for a component the app draws,
//! `app_drawn_interface_text` writes the interface that component's app implementation follows,
//! and the other methods write public function forwarding and root bindings.
//! Why:
//! the app draws the component's body,
//! while the generator keeps the state,
//! size,
//! visibility,
//! focus scope and
//! public API the window around it uses.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // methods on Writer emitting an app-drawn component
//! ```

/// What:
/// `use super::super::app_drawn::{app_interface_name, app_param_name};` imports app-drawn Kotlin names.
/// Why:
/// the state constructor,
/// wrapper and interface use the same generated interface names.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { appInterfaceName, appParamName } from '../app_drawn';
/// ```
use super::super::app_drawn::{
    app_interface_name,
    app_param_name,
};

/// What:
/// `use super::super::writer_state::Writer;` imports the writer state whose expression and binding writers render values.
/// Why:
/// app-drawn root bindings and function forwarding are methods on the shared writer state.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Writer } from '../writer_state';
/// ```
use super::super::writer_state::Writer;

/// What:
/// `use super::super::element::{ComponentCtx, callback_signature};` imports the scope table and callback lookup.
/// Why:
/// an app-drawn state uses its root-only scope table and renders root callback handlers.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { ComponentCtx, callbackSignature } from '../element';
/// ```
use super::super::element::{
    ComponentCtx,
    callback_signature,
};

/// What:
/// `use super::super::element_sizes_and_addresses::source_binding_is_percent;` tests percent root bindings.
/// Why:
/// a percent preferred size remains refused with its written line.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { sourceBindingIsPercent } from '../element_sizes_and_addresses';
/// ```
use super::super::element_sizes_and_addresses::source_binding_is_percent;

/// What:
/// `use i_slint_compiler::element_type::ElementType;` imports the base-kind enum.
/// Why:
/// the wrapper finds the builtin class at the bottom of the component's base chain.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { ElementType } from 'i-slint-compiler/element_type';
/// ```
use i_slint_compiler::element_type::ElementType;

/// What:
/// `use super::super::names;` imports Kotlin name helpers.
/// Why:
/// state,
/// wrapper and interface names come from the written component id.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as names from '../names';
/// ```
use super::super::names;

/// What:
/// `use super::support::{binding_field_name, component_reaches_focus_scope};` imports component shared helpers.
/// Why:
/// root callback bindings use the shared handler field names and the wrapper opens a focus host when needed.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { bindingFieldName, componentReachesFocusScope } from './support';
/// ```
use super::support::{
    binding_field_name,
    component_reaches_focus_scope,
};

/// What:
/// `use crate::checking_what_can_be_written::{location_of_binding, location_of_element, location_of_property_declaration};`
/// imports source location formatters.
/// Why:
/// a refused app-drawn binding or function body names its written file and line.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { locationOfBinding, locationOfElement, locationOfPropertyDeclaration } from '../../checking_what_can_be_written';
/// ```
use crate::checking_what_can_be_written::{
    location_of_binding,
    location_of_element,
    location_of_property_declaration,
};

/// What:
/// `use i_slint_compiler::langtype::Type;` imports Slint's type enum.
/// Why:
/// app-drawn public functions and properties are told apart by their declared type.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { Type } from 'i-slint-compiler/langtype';
/// ```
use i_slint_compiler::langtype::Type;

/// What:
/// `use i_slint_compiler::native_class::PropertyVisibility;` imports which declarations are public.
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
/// `use i_slint_compiler::object_tree::Component;` imports one written component's early record.
/// Why:
/// the app-drawn component writer reads its root declarations and bindings.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { Component } from 'i-slint-compiler/object_tree';
/// ```
use i_slint_compiler::object_tree::Component;

/// What:
/// `use std::fmt::Write;` brings `writeln!` for building Kotlin lines in a String.
/// Why:
/// state classes,
/// wrappers and interfaces are appended as formatted text.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // template literals
/// ```
use std::fmt::Write;

/// What:
/// `use std::rc::Rc;` imports the shared pointer component records live in.
/// Why:
/// app-drawn methods accept shared component records and compare root pointers.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Objects are garbage collected; no reference-count type is needed.
/// ```
use std::rc::Rc;

/// What:
/// `impl Writer` here writes an app-drawn component's state,
/// interface methods and wrapper.
/// Why:
/// the window around an app-drawn component reuses the same state helpers as a written one.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // methods on Writer emitting an app-drawn component
/// ```
impl Writer {
    /// What:
    /// `emit_app_drawn_component(component, out)` writes an app-drawn component's state and wrapper.
    /// Why:
    /// no body is generated:
    /// the state holds public props,
    /// callbacks and function forwarding,
    /// and the wrapper hands
    /// drawing to the app's interface.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// emitAppDrawnComponent(component: Component, out: string): void
    /// ```
    pub(crate) fn emit_app_drawn_component(
        &mut self,
        component: &Rc<Component>,
        out: &mut String,
    ) {
        // The app-drawn component keeps only its root scope, without its written body.
        let ctx = ComponentCtx::new_root_only(component);
        // The component's own interface is the only one its state carries.
        self.current_component_uses = std::collections::BTreeSet::from([component.id.to_string()]);
        self.deferred_places = false;
        self.current_scope = 0;
        self.in_composable = false;
        self.current_location = location_of_element(&component.root_element.borrow());
        // Written names for the state class, wrapper and app interface.
        let compose_name = names::compose_name(&component.id);
        let state_class = names::state_class(&component.id);
        let interface_name = app_interface_name(&component.id);
        let param_name = app_param_name(&component.id);
        // The component's root base kind decides its state base class and wrapper.
        let base_type = component.root_element.borrow().base_type.clone();
        let super_call = self.state_super_call(&base_type, &ctx.scopes[0].base_class);
        // Whether the component takes supplied children and whether the screen needs a focus host.
        let accepted_slot = self.component_accepted_slot(component);
        let needs_focus_host = component_reaches_focus_scope(
            &component.root_element,
            &mut std::collections::BTreeSet::new(),
        );
        // Open the state class with its required app interface parameter.
        writeln!(
            out,
            "@Stable\nopen class {state_class}(val {param_name}: {interface_name}) : {super_call} {{"
        )
        .expect("writing into a String cannot fail");
        // Only public properties and callbacks become state fields.
        self.emit_declared_fields(&component.root_element.borrow(), &mut *out, "    ", false);
        // Public functions forward to the app interface with this state as their first argument.
        self.emit_app_drawn_function_forwarders(&component.root_element, out, "    ", &param_name);
        // Root defaults and layout bindings are installed once when the state is made.
        out.push_str("\n    init {\n");
        self.emit_two_way_links_for_scope(&ctx, 0, out, "        ", true);
        self.emit_app_drawn_root_bindings(&ctx, out, "        ");
        out.push_str("    }\n");
        out.push_str("}\n\n");
        // The wrapper keeps the content parameter the written component shape uses.
        let content_parameter = content_parameter_text(&accepted_slot, true);
        writeln!(
            out,
            "@Composable\nfun {compose_name}(state: {state_class}, modifier: Modifier = Modifier{content_parameter}) {{"
        )
        .expect("writing into a String cannot fail");
        // A screen with focus scopes shares one host when drawn alone.
        if needs_focus_host {
            writeln!(out, "    SlintFocusHostScope {{").expect("writing into a String cannot fail");
        }
        // The app's drawing takes the wrapper's fill modifier.
        writeln!(out, "    val appModifier = slintAppDrawnModifier()")
            .expect("writing into a String cannot fail");
        // The trailing content argument is passed only when the component has a slot.
        let content_argument = if accepted_slot.is_some() {
            ", content"
        } else {
            ""
        };
        let app_call =
            format!("state.{param_name}.{compose_name}(state, appModifier{content_argument})");
        // The root builtin chooses the support wrapper around the app's drawing.
        match root_builtin_name(component).as_str() {
            "FocusScope" => {
                writeln!(out, "    val focusOrder = LocalSlintFocusOrder.current")
                    .expect("writing into a String cannot fail");
                writeln!(
                    out,
                    "    SlintAppDrawnFocusScope(state = state, orderPath = focusOrder, modifier = modifier) {{\n        {app_call}\n    }}"
                )
                .expect("writing into a String cannot fail");
            }
            "TouchArea" => {
                writeln!(
                    out,
                    "    SlintAppDrawnTouchArea(state = state, modifier = modifier) {{\n        {app_call}\n    }}"
                )
                .expect("writing into a String cannot fail");
            }
            _ => {
                writeln!(
                    out,
                    "    SlintAppDrawn(state = state, modifier = modifier) {{\n        {app_call}\n    }}"
                )
                .expect("writing into a String cannot fail");
            }
        }
        if needs_focus_host {
            writeln!(out, "    }}").expect("writing into a String cannot fail");
        }
        out.push_str("}\n\n");
        self.current_scope = 0;
        self.in_composable = false;
    }

    /// What:
    /// `app_drawn_interface_text(component)` writes the interface the app implements for one drawn component.
    /// Why:
    /// the interface carries the composable and every public function,
    /// so the state can delegate to the app.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// appDrawnInterfaceText(component: Component): string
    /// ```
    pub(crate) fn app_drawn_interface_text(
        &mut self,
        component: &Rc<Component>,
    ) -> String {
        let interface_name = app_interface_name(&component.id);
        let state_class = names::state_class(&component.id);
        let compose_name = names::compose_name(&component.id);
        let accepted_slot = self.component_accepted_slot(component);
        let content_interface = content_parameter_text(&accepted_slot, false);
        let mut out = String::new();
        writeln!(out, "interface {interface_name} {{").expect("writing into a String cannot fail");
        writeln!(
            out,
            "    @Composable\n    fun {compose_name}(state: {state_class}, modifier: Modifier{content_interface})"
        )
        .expect("writing into a String cannot fail");
        // Every public function of the component becomes an interface method with the state first.
        let declarations = component
            .root_element
            .borrow()
            .property_declarations
            .clone();
        for (name, declaration) in declarations {
            let Type::Function(signature) = &declaration.property_type else {
                continue;
            };
            if declaration.visibility != PropertyVisibility::Public {
                continue;
            }
            self.current_location =
                location_of_property_declaration(&declaration, &component.root_element.borrow());
            let method_name = names::property_field(&name);
            let mut arguments: Vec<String> = vec![format!("state: {state_class}")];
            for (index, argument_type) in signature.args.iter().enumerate() {
                let written_name = signature
                    .arg_names
                    .get(index)
                    .map(|argument_name| return argument_name.to_string())
                    .unwrap_or_default();
                let parameter_name = if written_name.is_empty() {
                    format!("a{index}")
                } else {
                    names::property_field(&written_name)
                };
                let kotlin_type = self.ty(argument_type);
                arguments.push(format!("{parameter_name}: {kotlin_type}"));
            }
            let return_type_text = self.ty(&signature.return_type);
            writeln!(
                out,
                "    fun {method_name}({}): {return_type_text}",
                arguments.join(", ")
            )
            .expect("writing into a String cannot fail");
        }
        out.push_str("}\n");
        return out;
    }

    /// What:
    /// `emit_app_drawn_function_forwarders(element, out, indent, param_name)` writes public function forwarding.
    /// Why:
    /// callers of the component's public functions reach the app's interface implementation through the state.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// emitAppDrawnFunctionForwarders(element: Element, out: string, indent: string, paramName: string): void
    /// ```
    fn emit_app_drawn_function_forwarders(
        &mut self,
        element: &i_slint_compiler::object_tree::ElementRc,
        out: &mut String,
        indent: &str,
        param_name: &str,
    ) {
        let declarations = element.borrow().property_declarations.clone();
        for (name, declaration) in declarations {
            let Type::Function(signature) = &declaration.property_type else {
                continue;
            };
            if declaration.visibility != PropertyVisibility::Public {
                continue;
            }
            self.current_location =
                location_of_property_declaration(&declaration, &element.borrow());
            let method_name = names::property_field(&name);
            let mut parameter_names: Vec<String> = Vec::new();
            let mut parameters: Vec<String> = Vec::new();
            for (index, argument_type) in signature.args.iter().enumerate() {
                let written_name = signature
                    .arg_names
                    .get(index)
                    .map(|argument_name| return argument_name.to_string())
                    .unwrap_or_default();
                let parameter = if written_name.is_empty() {
                    format!("a{index}")
                } else {
                    names::property_field(&written_name)
                };
                let kotlin_type = self.ty(argument_type);
                parameter_names.push(parameter.clone());
                parameters.push(format!("{parameter}: {kotlin_type}"));
            }
            let return_type_text = self.ty(&signature.return_type);
            let call_arguments = if parameter_names.is_empty() {
                "this".to_string()
            } else {
                format!("this, {}", parameter_names.join(", "))
            };
            writeln!(
                out,
                "{indent}fun {method_name}({}): {return_type_text} = {param_name}.{method_name}({call_arguments})",
                parameters.join(", ")
            )
            .expect("writing into a String cannot fail");
        }
    }

    /// What:
    /// `emit_app_drawn_root_bindings(ctx, out, indent)` writes the public and root bindings of an app-drawn body.
    /// Why:
    /// defaults,
    /// size limits and visibility written on the component root still reach its state and layouts.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// emitAppDrawnRootBindings(ctx: ComponentCtx, out: string, indent: string): void
    /// ```
    fn emit_app_drawn_root_bindings(
        &mut self,
        ctx: &ComponentCtx,
        out: &mut String,
        indent: &str,
    ) {
        let element = ctx.scopes[0].fields[0].element.clone();
        let declarations = element.borrow().property_declarations.clone();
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
        for (name, binding) in bindings {
            if name == "init" {
                continue;
            }
            // Skip private declarations and function bodies, which the app's side owns.
            if let Some(declaration) = declarations.get(name.as_str()) {
                if declaration.visibility == PropertyVisibility::Private {
                    continue;
                }
                if matches!(declaration.property_type, Type::Function(_)) {
                    continue;
                }
            }
            if !super::super::two_way::has_ordinary_expression(&binding) {
                continue;
            }
            self.current_location = location_of_binding(&binding, &element.borrow());
            if source_binding_is_percent(&element, &name)
                && matches!(name.as_str(), "preferred-width" | "preferred-height")
            {
                self.refuse(format!(
                    "percentage `{name}` can't be written as Compose yet"
                ));
                continue;
            }
            if let Some(signature) = callback_signature(&element, &name) {
                let target_field = binding_field_name(&name);
                let lambda = self.render_handler_lambda(&binding.expression, &signature, ctx);
                writeln!(out, "{indent}{target_field}.f = {lambda}")
                    .expect("writing into a String cannot fail");
            } else {
                self.emit_property_binding(out, indent, "", &element, &name, Some(&binding), ctx);
            }
        }
        // The selected root's written id still names the window for tests.
        let owner_ptr = element
            .borrow()
            .enclosing_component
            .upgrade()
            .map(|component| return Rc::as_ptr(&component) as usize);
        if owner_ptr == self.root_component {
            writeln!(out, "{indent}slintTestId.init(\"root\")")
                .expect("writing into a String cannot fail");
        }
    }

    /// What:
    /// `component_accepted_slot(component)` finds the content slot of one component as its wrapper expects.
    /// Why:
    /// an app-drawn wrapper and its interface keep the same content parameter shape as a written component.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// componentAcceptedSlot(component: Component): SlotSpec | undefined { ... }
    /// ```
    fn component_accepted_slot(
        &self,
        component: &Rc<Component>,
    ) -> Option<crate::children_slots::SlotSpec> {
        let receives_children = self
            .components_with_children
            .contains(&(Rc::as_ptr(component) as usize));
        if receives_children || crate::children_slots::has_written_default_slot_in_chain(component)
        {
            return crate::children_slots::accepted_default_slot(component);
        }
        return None;
    }
}

/// What:
/// `content_parameter_text(accepted_slot, with_default)` spells the Kotlin content parameter of a component.
/// Why:
/// written wrappers,
/// app-drawn wrappers and app interfaces all keep the same slot shape.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function contentParameterText(acceptedSlot: SlotSpec | undefined, withDefault: boolean): string { ... }
/// ```
fn content_parameter_text(
    accepted_slot: &Option<crate::children_slots::SlotSpec>,
    with_default: bool,
) -> String {
    let default = if with_default { " = {}" } else { "" };
    return match accepted_slot {
        Some(slot) if slot.in_layout => {
            format!(", content: @Composable SlintBoxScope.() -> Unit{default}")
        }
        Some(_) => format!(", content: @Composable () -> Unit{default}"),
        None => String::new(),
    };
}

/// What:
/// `root_builtin_name(component)` reads the builtin class at the bottom of a component's base chain.
/// Why:
/// an app-drawn component's wrapper uses the same root support as a written component with that base.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function rootBuiltinName(component: Component): string { let root = component.rootElement; while (root.baseType is Component p) root = p.rootElement; return root.baseType.name ?? ''; }
/// ```
fn root_builtin_name(component: &Rc<Component>) -> String {
    let mut current = component.root_element.clone();
    let mut visited: std::collections::BTreeSet<usize> = std::collections::BTreeSet::new();
    loop {
        let address = Rc::as_ptr(&current) as usize;
        if !visited.insert(address) {
            return String::new();
        }
        let base_type = current.borrow().base_type.clone();
        match base_type {
            ElementType::Builtin(builtin) => return builtin.name.to_string(),
            ElementType::Component(parent) => {
                current = parent.root_element.clone();
            }
            _ => return String::new(),
        }
    }
}
