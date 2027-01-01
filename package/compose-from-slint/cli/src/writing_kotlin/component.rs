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

/// What:
/// `use super::element::{ComponentCtx, ScopeKind, callback_signature};` imports the scope table and callback lookup.
/// Why:
/// fields and bindings need each scope's element state classes and declared callback signatures.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { ComponentCtx, ScopeKind, callbackSignature } from './element';
/// ```
use super::element::{
    ComponentCtx,
    ScopeKind,
    callback_signature,
    is_popup_window,
};

/// What:
/// `use super::{Writer, names};` imports the writer state and naming helpers.
/// Why:
/// class,
/// composable and property names follow one naming rule.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Writer, names } from './mod';
/// ```
use super::{
    Writer,
    app_interface_name,
    app_param_name,
    cell_constraint_arguments,
    element_ptr,
    literals::kotlin_string,
    names,
    source_binding_is_percent,
};

/// What:
/// `use crate::checking_what_can_be_written::{location_of_binding, location_of_element};` imports location text.
/// Why:
/// a refusal inside a component or binding names the `.slint` file and line.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { locationOfBinding, locationOfElement } from '../checking_what_can_be_written';
/// ```
use crate::checking_what_can_be_written::{
    location_of_binding,
    location_of_element,
    location_of_property_declaration,
};

/// What:
/// `use i_slint_compiler::element_type::ElementType;` imports the base-kind enum.
/// Why:
/// a component extending a builtin inherits the root state class;
/// one extending a component extends its class.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { ElementType } from 'i-slint-compiler/element_type';
/// ```
use i_slint_compiler::element_type::ElementType;

/// What:
/// `use i_slint_compiler::langtype::Type;` imports Slint's type enum.
/// Why:
/// declared properties and callbacks are told apart by their type.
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
/// emitting a component reads its root element,
/// declarations and bindings.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { Component } from 'i-slint-compiler/object_tree';
/// ```
use i_slint_compiler::object_tree::Component;

/// What:
/// `use std::fmt::Write;` brings `writeln!` for building strings.
/// Why:
/// the writer appends Kotlin lines into `String` buffers with formatting.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // template literals
/// ```
use std::fmt::Write;

/// What:
/// `use std::rc::Rc;` imports the shared pointer of a compiler component.
/// Why:
/// component records are passed around as `Rc<Component>`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Objects are garbage collected; no reference-count type is needed.
/// ```
use std::rc::Rc;

impl Writer {
    /// What:
    /// `emit_global(component, out)` writes one global component as a Kotlin object with `Prop` fields.
    /// Why:
    /// `Theme.labelLarge` in generated expressions reads this object's property.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// emitGlobal(component: Component, out: string): void
    /// ```
    pub(super) fn emit_global(
        &mut self,
        component: &Rc<Component>,
        out: &mut String,
    ) {
        // The Kotlin object name from the written global name.
        let object_name = names::type_name(&component.id);
        // Build the component's scope table; globals have only their root scope.
        let ctx = ComponentCtx::new(component);
        // Globals need no app-drawn interfaces.
        self.current_component_uses = std::collections::BTreeSet::new();
        // Globals write their bindings inside their root state class, not inside compose.
        self.current_scope = 0;
        self.in_composable = false;
        // Set the refusal location to the global's written line.
        self.current_location = location_of_element(&component.root_element.borrow());
        // Open the object declaration.
        writeln!(out, "@Stable\nobject {object_name} {{")
            .expect("writing into a String cannot fail");
        // Declare every written property and callback of the global.
        self.emit_declared_fields(&component.root_element.borrow(), &mut *out, "    ", true);
        // Write every written function as a method of the object.
        self.emit_function_methods(&component.root_element, &ctx, &mut *out, "    ");
        // Install the written bindings once when the object is made.
        out.push_str("    init {\n");
        // Link two-way properties before ordinary bindings, as Slint does.
        self.emit_two_way_links_for_scope(&ctx, 0, out, "        ", false);
        for field_index in 0..ctx.scopes[0].fields.len() {
            self.emit_bindings_for_field(&ctx, 0, field_index, out, "        ");
        }
        // Register changed callbacks after the bindings and run any init bodies.
        self.emit_change_callbacks_for_scope(&ctx, 0, out, "        ");
        self.emit_init_callbacks_for_scope(&ctx, 0, out, "        ");
        out.push_str("    }\n");
        // Close the object.
        out.push_str("}\n\n");
    }

    /// What:
    /// `emit_component(component, out)` writes one drawn component's state class and composable.
    /// Why:
    /// every written component gets one state class under its name and one composable of the same name.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// emitComponent(component: Component, out: string): void
    /// ```
    pub(super) fn emit_component(
        &mut self,
        component: &Rc<Component>,
        out: &mut String,
    ) {
        // Collect the component's scopes and element lookup table.
        let ctx = ComponentCtx::new(component);
        // The app-drawn interfaces every state class of this component hands down.
        self.current_component_uses = self
            .component_app_drawn_uses
            .get(component.id.as_str())
            .cloned()
            .unwrap_or_default();
        // Animated components read element bounds in layout lambdas rather than recomposing per frame.
        self.deferred_places = super::animation::component_has_animation(component);
        // Component declarations and the root view use the root scope.
        self.current_scope = 0;
        self.in_composable = false;
        // Refusal location for component-level declarations.
        self.current_location = location_of_element(&component.root_element.borrow());
        // The composable name from the written component name.
        let compose_name = names::compose_name(&component.id);
        // The state class name from the written component name.
        let state_class = names::state_class(&component.id);
        // Whether the root inherits a builtin element or another written component.
        let base_type = component.root_element.borrow().base_type.clone();
        // Whether the selected screens pass children to this component anywhere.
        let receives_children = self
            .components_with_children
            .contains(&(Rc::as_ptr(component) as usize));
        // Where this component's own definition places supplied children, if it declares that slot itself.
        let own_slot = match crate::children_slots::own_written_default_slot(component) {
            Some(slot) => Some(slot),
            None if receives_children => crate::children_slots::own_default_slot(component),
            None => None,
        };
        // Where a caller's children land, following inheritance; decides the content parameter.
        let accepted_slot = if receives_children
            || crate::children_slots::has_written_default_slot_in_chain(component)
        {
            crate::children_slots::accepted_default_slot(component)
        } else {
            None
        };
        // The state init and composable both know where this definition's own slot sits.
        self.current_slot = own_slot.clone();
        // Whether this component contains a focus scope and needs one shared focus host when drawn alone.
        let needs_focus_host = component_reaches_focus_scope(
            &component.root_element,
            &mut std::collections::BTreeSet::new(),
        );
        // The state constructor takes one interface parameter per app-drawn component below this one.
        let uses = self.app_drawn_uses_for(&component.id);
        let constructor_params = self.constructor_params_for_uses(&uses);
        // The base state class receives the same interface parameters by name.
        let super_call = self.state_super_call(&base_type, &ctx.scopes[0].base_class);
        // Open the state class, marked stable for Compose.
        writeln!(
            out,
            "@Stable\nopen class {state_class}{constructor_params} : {super_call} {{"
        )
        .expect("writing into a String cannot fail");
        // Declare the component's own written properties and callbacks.
        self.emit_declared_fields(&component.root_element.borrow(), &mut *out, "    ", true);
        // Declare the cell list supplied from a slot layout when the slot is inside a layout.
        if matches!(&own_slot, Some(slot) if slot.in_layout) {
            writeln!(
                out,
                "    internal var slintContentCells: () -> List<SlintBoxCell> = {{ emptyList() }}"
            )
            .expect("writing into a String cannot fail");
        }
        // Declare one state field per written child element of this scope.
        for field in ctx.scopes[0].fields.iter().skip(1) {
            let call = self.state_constructor_call(&field.state_class, &field.element);
            writeln!(out, "    val {} = {call}", field.field)
                .expect("writing into a String cannot fail");
        }
        // Declare the holders for nested `if` and `for` scopes and their sync and metrics methods.
        self.emit_scope_instance_members(&ctx, 0, &mut *out, "    ");
        // Write every written function as a method of the state class.
        self.emit_function_methods(&component.root_element, &ctx, &mut *out, "    ");
        // Install every written binding once when the state is made.
        out.push_str("\n    init {\n");
        // Link two-way properties before ordinary bindings, as Slint does.
        self.emit_two_way_links_for_scope(&ctx, 0, out, "        ", false);
        for index in 0..ctx.scopes[0].fields.len() {
            self.emit_bindings_for_field(&ctx, 0, index, out, "        ");
        }
        // Register changed callbacks after the bindings and run init callbacks inside out.
        self.emit_change_callbacks_for_scope(&ctx, 0, out, "        ");
        self.emit_init_callbacks_for_scope(&ctx, 0, out, "        ");
        out.push_str("    }\n");
        // Close the state class.
        out.push_str("}\n\n");
        // Write the composable, with a content parameter when the component takes supplied children.
        let content_parameter = match &accepted_slot {
            Some(slot) if slot.in_layout => ", content: @Composable SlintBoxScope.() -> Unit = {}",
            Some(_) => ", content: @Composable () -> Unit = {}",
            None => "",
        };
        writeln!(
            out,
            "@Composable\nfun {compose_name}(state: {state_class}, modifier: Modifier = Modifier{content_parameter}) {{"
        )
        .expect("writing into a String cannot fail");
        // The component's declaration-order path, provided by its parent component call or empty at the screen root.
        writeln!(out, "    val focusOrder = LocalSlintFocusOrder.current")
            .expect("writing into a String cannot fail");
        // A screen with focus scopes shares one host so sibling scopes and components walk Tab in one order;
        // a nested screen uses the host already above it.
        if needs_focus_host {
            writeln!(out, "    SlintFocusHostScope {{").expect("writing into a String cannot fail");
        }
        // Text states below this component get the composition's metrics, and nested scopes match their models.
        self.emit_scope_composable_metrics_and_sync(&ctx, 0, out, "    ");
        // Read every property with a changed callback so its change is seen during composition.
        self.emit_changed_observes(&ctx, 0, out, "    ");
        match &base_type {
            // A component inheriting another component delegates to that component's composable.
            ElementType::Component(parent) => {
                let parent_name = names::compose_name(&parent.id);
                if accepted_slot.is_some() {
                    writeln!(out, "    {parent_name}(state, modifier, content)")
                        .expect("writing into a String cannot fail");
                } else {
                    writeln!(out, "    {parent_name}(state, modifier)")
                        .expect("writing into a String cannot fail");
                }
            }
            // A component whose root inherits Path draws through the support Path view.
            ElementType::Builtin(builtin) if builtin.name == "Path" => {
                writeln!(out, "    Path(state, modifier)")
                    .expect("writing into a String cannot fail");
            }
            // A component inheriting FocusScope draws through the real focus support.
            ElementType::Builtin(builtin) if builtin.name == "FocusScope" => {
                self.in_composable = true;
                let attachments = self.scope_attachments(&ctx, 0);
                let children = self.render_children(&component.root_element, &ctx, "focusOrder");
                self.in_composable = false;
                let body = if attachments.is_empty() {
                    children
                } else {
                    format!("{attachments}\n{children}")
                };
                writeln!(out, "    FlushSlintChanges()")
                    .expect("writing into a String cannot fail");
                writeln!(
                    out,
                    "    SlintFocusScopeElement(state = state, orderPath = focusOrder, modifier = modifier) {{\n{body}\n    }}"
                )
                .expect("writing into a String cannot fail");
            }
            // A component inheriting TouchArea draws through the real touch support.
            ElementType::Builtin(builtin) if builtin.name == "TouchArea" => {
                self.in_composable = true;
                let attachments = self.scope_attachments(&ctx, 0);
                let children = self.render_children(&component.root_element, &ctx, "focusOrder");
                self.in_composable = false;
                let body = if attachments.is_empty() {
                    children
                } else {
                    format!("{attachments}\n{children}")
                };
                writeln!(out, "    FlushSlintChanges()")
                    .expect("writing into a String cannot fail");
                writeln!(
                    out,
                    "    SlintTouchAreaElement(state = state, modifier = modifier) {{\n{body}\n    }}"
                )
                .expect("writing into a String cannot fail");
            }
            // A component inheriting a box layout draws through that layout with its written children as cells.
            ElementType::Builtin(builtin)
                if matches!(
                    builtin.name.as_str(),
                    "HorizontalLayout" | "VerticalLayout" | "FlexboxLayout"
                ) =>
            {
                self.in_composable = true;
                let attachments = self.scope_attachments(&ctx, 0);
                let cells =
                    self.render_layout_children(&component.root_element, &ctx, "focusOrder");
                self.in_composable = false;
                let body = if attachments.is_empty() {
                    cells
                } else {
                    format!("{attachments}\n{cells}")
                };
                let call = match builtin.name.as_str() {
                    "HorizontalLayout" => "SlintHorizontalLayout(state, modifier)",
                    "VerticalLayout" => "SlintVerticalLayout(state, modifier)",
                    _ => "SlintFlexboxLayout(state, modifier)",
                };
                writeln!(out, "    {call} {{\n{body}\n    }}")
                    .expect("writing into a String cannot fail");
            }
            // A drawn root draws its background and every written child inside SlintComponent.
            _ => {
                self.in_composable = true;
                let attachments = self.scope_attachments(&ctx, 0);
                let children = self.render_children(&component.root_element, &ctx, "focusOrder");
                self.in_composable = false;
                let body = if attachments.is_empty() {
                    children
                } else {
                    format!("{attachments}\n{children}")
                };
                writeln!(
                    out,
                    "    SlintComponent(state = state, modifier = modifier) {{\n{body}\n    }}"
                )
                .expect("writing into a String cannot fail");
            }
        }
        // Close the shared focus host around the screen when one was opened.
        if needs_focus_host {
            writeln!(out, "    }}").expect("writing into a String cannot fail");
        }
        // Close the composable.
        out.push_str("}\n\n");
        // Nested scopes do not own this component's definition slot.
        self.current_slot = None;
        // Emit one state class per child element that declares properties of its own.
        self.emit_inline_element_states(&ctx, out);
        // Emit one state class and one view composable for each nested `if` or `for` scope.
        for scope_index in 1..ctx.scopes.len() {
            self.emit_scope(&ctx, scope_index, out);
        }
        // Leave the component at its root scope for the next component.
        self.current_scope = 0;
        self.in_composable = false;
    }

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
    pub(super) fn emit_app_drawn_component(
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
    pub(super) fn app_drawn_interface_text(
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
            if !super::two_way::has_ordinary_expression(&binding) {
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

    /// What:
    /// `emit_inline_element_states(ctx, out)` writes the state class of each child with inline properties.
    /// Why:
    /// a builtin's shared support state class cannot hold properties written on one instance.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// emitInlineElementStates(ctx: ComponentCtx, out: string): void
    /// ```
    fn emit_inline_element_states(
        &mut self,
        ctx: &ComponentCtx,
        out: &mut String,
    ) {
        // Collect the class data before borrowing self mutably for declarations.
        let inline_states: Vec<(String, String, i_slint_compiler::object_tree::ElementRc)> = ctx
            .inline_states
            .iter()
            .map(|state| {
                return (
                    state.state_class.clone(),
                    state.base_class.clone(),
                    state.element.clone(),
                );
            })
            .collect();
        for (state_class, base_class, element) in inline_states {
            // The class's own declarations use the element's written line for any refusal.
            self.current_location = location_of_element(&element.borrow());
            self.in_composable = false;
            // An inline state over an app-drawn or written component needs that component's interfaces.
            let base_type = element.borrow().base_type.clone();
            let uses = match &base_type {
                ElementType::Component(child) => self.app_drawn_uses_for(&child.id),
                _ => Vec::new(),
            };
            let constructor_params = self.constructor_params_for_uses(&uses);
            let super_call = self.state_super_call(&base_type, &base_class);
            writeln!(
                out,
                "@Stable\nclass {state_class}{constructor_params} : {super_call} {{"
            )
            .expect("writing into a String cannot fail");
            self.emit_declared_fields(&element.borrow(), out, "    ", true);
            out.push_str("}\n\n");
        }
    }

    /// What:
    /// `emit_content_scope(ctx, scope_index, out)` writes a popup's or tip's lazy content state and view.
    /// Why:
    /// popup children exist only while the popup is open and tip children only while the tip shows.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// emitContentScope(ctx: ComponentCtx, scopeIndex: number, out: string): void
    /// ```
    fn emit_content_scope(
        &mut self,
        ctx: &ComponentCtx,
        scope_index: usize,
        out: &mut String,
    ) {
        // Clone the scope data so no borrow of ctx spans writer calls.
        let scope = &ctx.scopes[scope_index];
        let owner = scope.owner_element.clone();
        let state_class = scope.state_class.clone();
        let view_name = scope.view_name.clone();
        let outer_field = scope.outer_field.clone();
        let kind = scope.kind;
        let parent = scope.parent.expect("a content scope has a parent scope");
        let parent_state_class = ctx.scopes[parent].state_class.clone();
        let child_fields: Vec<(String, String, i_slint_compiler::object_tree::ElementRc)> = ctx
            .scopes[scope_index]
            .fields
            .iter()
            .map(|field| {
                return (
                    field.field.clone(),
                    field.state_class.clone(),
                    field.element.clone(),
                );
            })
            .collect();
        let field_count = ctx.scopes[scope_index].fields.len();
        // Bindings in this scope are installed in its class when the popup or tip first appears.
        self.current_scope = scope_index;
        self.in_composable = false;
        self.current_location = location_of_element(&owner.borrow());
        // Open the lazy content state class with its enclosing state and its child fields.
        writeln!(out, "@Stable\nclass {state_class}(").expect("writing into a String cannot fail");
        writeln!(out, "    val {outer_field}: {parent_state_class},")
            .expect("writing into a String cannot fail");
        for id in self.current_component_uses.clone() {
            let parameter = app_param_name(&id);
            let interface = app_interface_name(&id);
            writeln!(out, "    val {parameter}: {interface},")
                .expect("writing into a String cannot fail");
        }
        writeln!(out, ") : ItemState() {{").expect("writing into a String cannot fail");
        for (field_name, field_state_class, element) in child_fields {
            let call = self.state_constructor_call(&field_state_class, &element);
            writeln!(out, "    val {field_name} = {call}")
                .expect("writing into a String cannot fail");
        }
        // Declare the holders for nested `if` and `for` scopes and their sync and metrics methods.
        self.emit_scope_instance_members(ctx, scope_index, &mut *out, "    ");
        // Install the popup's own bindings, every child binding, changed callbacks and init bodies.
        out.push_str("\n    init {\n");
        if kind == ScopeKind::PopupContent && is_popup_window(&owner) {
            if !owner.borrow().change_callbacks.is_empty() {
                self.current_location = location_of_element(&owner.borrow());
                self.refuse(
                    "a changed callback on `PopupWindow` can't be written as Compose yet"
                        .to_string(),
                );
            }
            // A popup with states initializes its state machine before any binding reads it.
            if self.has_states_or_transitions(&owner) {
                self.current_location = location_of_element(&owner.borrow());
                self.refuse_foreign_state_changes(&owner);
                let machine_field = self.state_machine_state_path(&owner, ctx);
                let selection = self.state_selection_expression(&owner, ctx);
                writeln!(
                    out,
                    "        {machine_field} = SlintStateSelection {{ {selection} }}"
                )
                .expect("writing into a String cannot fail");
            }
            self.emit_popup_element_bindings(&owner, ctx, &mut *out, "        ");
        }
        for index in 0..field_count {
            self.emit_bindings_for_field(ctx, scope_index, index, out, "        ");
        }
        self.emit_change_callbacks_for_scope(ctx, scope_index, out, "        ");
        self.emit_init_callbacks_for_scope(ctx, scope_index, out, "        ");
        if kind == ScopeKind::PopupContent && is_popup_window(&owner) {
            self.emit_popup_element_init_callback(&owner, ctx, out, "        ");
        }
        out.push_str("    }\n");
        out.push_str("}\n\n");
        // Write the view composable that draws the content children.
        writeln!(
            out,
            "@Composable\nprivate fun {view_name}(state: {state_class}, focusOrder: List<Int>) {{"
        )
        .expect("writing into a String cannot fail");
        // Text states in the content get the composition's metrics, and nested scopes match their models.
        self.emit_scope_composable_metrics_and_sync(ctx, scope_index, out, "    ");
        // Read every property with a changed callback so its change is seen during composition.
        self.emit_changed_observes(ctx, scope_index, out, "    ");
        self.in_composable = true;
        let children_view = self.render_content_children(&owner, scope_index, ctx, "focusOrder");
        self.in_composable = false;
        writeln!(out, "    SlintPopupContent {{\n{children_view}\n    }}")
            .expect("writing into a String cannot fail");
        out.push_str("}\n\n");
        // Return to the component root scope for any further emission.
        self.current_scope = 0;
    }

    /// What:
    /// `emit_popup_element_bindings(element, ctx, out, indent)` writes a PopupWindow's own bindings.
    /// Why:
    /// its place,
    /// size and close policy bind on the open state the parent holds while the content state exists.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// emitPopupElementBindings(element, ctx, out, indent): void
    /// ```
    fn emit_popup_element_bindings(
        &mut self,
        element: &i_slint_compiler::object_tree::ElementRc,
        ctx: &ComponentCtx,
        out: &mut String,
        indent: &str,
    ) {
        // The Kotlin prefix resolving to the popup's open state from the content scope.
        let Some((prefix, _is_root)) = self.resolved_element_prefix(element, ctx) else {
            self.current_location = location_of_element(&element.borrow());
            self.refuse(
                "a `PopupWindow` outside this component can't be written as Compose yet"
                    .to_string(),
            );
            return;
        };
        // Clone the source bindings before rendering any expression.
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
        // Remember which properties got a source binding so state-only ones are emitted once.
        let mut emitted_properties: Vec<String> = Vec::new();
        for (name, binding) in bindings {
            // init runs after the children; is-open is a read-only output and its binding is refused by the checker.
            if name == "init" || name == "is-open" {
                continue;
            }
            self.current_location = location_of_binding(&binding, &element.borrow());
            if let Some(signature) = callback_signature(element, &name) {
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
                    element,
                    &name,
                    Some(&binding),
                    ctx,
                );
            }
        }
        // A popup property changed only by its states still needs a binding from the written default.
        for name in self.state_property_names(element) {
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
                element,
                &name,
                base_binding.as_ref(),
                ctx,
            );
        }
    }

    /// What:
    /// `emit_popup_element_init_callback(element, ctx, out, indent)` runs a PopupWindow's own init on open.
    /// Why:
    /// Slint's popup component is made when shown,
    /// so its init runs with its children each opening.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// emitPopupElementInitCallback(element, ctx, out, indent): void
    /// ```
    fn emit_popup_element_init_callback(
        &mut self,
        element: &i_slint_compiler::object_tree::ElementRc,
        ctx: &ComponentCtx,
        out: &mut String,
        indent: &str,
    ) {
        // Find the written init binding on the popup element.
        let init_expression = {
            let borrowed = element.borrow();
            borrowed.real_bindings().find_map(|(name, cell)| {
                if name != "init" {
                    return None;
                }
                let binding = cell.borrow();
                if !binding.from_source {
                    return None;
                }
                return Some(binding.expression.clone());
            })
        };
        let Some(expression) = init_expression else {
            return;
        };
        self.current_location = location_of_element(&element.borrow());
        let old_in_composable = self.in_composable;
        self.in_composable = false;
        let body_text = self.render_init_body(&expression, ctx);
        self.in_composable = old_in_composable;
        if !body_text.is_empty() {
            writeln!(out, "{indent}{body_text}").expect("writing into a String cannot fail");
        }
    }

    /// What:
    /// `emit_scope(ctx, scope_index, out)` writes one nested scope's state class and view composable.
    /// Why:
    /// an `if` or `for` element owns its state and its view separately from the component that uses it.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// emitScope(ctx: ComponentCtx, scopeIndex: number, out: string): void
    /// ```
    fn emit_scope(
        &mut self,
        ctx: &ComponentCtx,
        scope_index: usize,
        out: &mut String,
    ) {
        // A popup or tooltip content scope is a lazy state class holding only children.
        if matches!(
            ctx.scopes[scope_index].kind,
            ScopeKind::PopupContent | ScopeKind::TooltipContent
        ) {
            self.emit_content_scope(ctx, scope_index, out);
            return;
        }
        // The scope data is cloned so no borrow of ctx spans the writer calls.
        let scope = &ctx.scopes[scope_index];
        let owner = scope.owner_element.clone();
        let state_class = scope.state_class.clone();
        let view_name = scope.view_name.clone();
        let base_class = scope.base_class.clone();
        let outer_field = scope.outer_field.clone();
        let model_field = scope.model_field.clone();
        let index_field = scope.index_field.clone();
        let item_type = scope.item_type.clone();
        let kind = scope.kind;
        let parent = scope.parent.expect("a nested scope has a parent scope");
        let parent_state_class = ctx.scopes[parent].state_class.clone();
        let child_fields: Vec<(String, String, i_slint_compiler::object_tree::ElementRc)> = ctx
            .scopes[scope_index]
            .fields
            .iter()
            .skip(1)
            .map(|field| {
                return (
                    field.field.clone(),
                    field.state_class.clone(),
                    field.element.clone(),
                );
            })
            .collect();
        let field_count = ctx.scopes[scope_index].fields.len();
        // Bindings in this scope are installed in its class, not while compose runs.
        self.current_scope = scope_index;
        self.in_composable = false;
        // Refusal location for this scope's declarations is the element's own line.
        self.current_location = location_of_element(&owner.borrow());
        // The item and index Kotlin types of a repeated row.
        let item_type_text = match &item_type {
            Some(item) => self.ty(item),
            None if kind == ScopeKind::Repeater => "Any?".to_string(),
            None => String::new(),
        };
        // The base state class receives the app-drawn interfaces it needs by name.
        let owner_base_type = owner.borrow().base_type.clone();
        let super_call = self.state_super_call(&owner_base_type, &base_class);
        // Open the state class with its outer state and, for a row, its first item and index.
        writeln!(out, "@Stable\nclass {state_class}(").expect("writing into a String cannot fail");
        writeln!(out, "    val {outer_field}: {parent_state_class},")
            .expect("writing into a String cannot fail");
        for id in self.current_component_uses.clone() {
            let parameter = app_param_name(&id);
            let interface = app_interface_name(&id);
            writeln!(out, "    val {parameter}: {interface},")
                .expect("writing into a String cannot fail");
        }
        if kind == ScopeKind::Repeater {
            let item_parameter = names::pascal(&model_field);
            let index_parameter = names::pascal(&index_field);
            writeln!(out, "    initial{item_parameter}: {item_type_text},")
                .expect("writing into a String cannot fail");
            writeln!(out, "    initial{index_parameter}: Int,")
                .expect("writing into a String cannot fail");
        }
        writeln!(out, ") : {super_call} {{").expect("writing into a String cannot fail");
        // Declare the inline properties written on the scope's root element.
        self.emit_declared_fields(&owner.borrow(), &mut *out, "    ", true);
        // Write every function declared on the scope's root element.
        self.emit_function_methods(&owner, ctx, &mut *out, "    ");
        // Declare the row's item and index as ordinary generated state properties.
        if kind == ScopeKind::Repeater {
            let item_parameter = names::pascal(&model_field);
            let index_parameter = names::pascal(&index_field);
            writeln!(
                out,
                "    val {model_field} = Prop<{item_type_text}>(initial{item_parameter})"
            )
            .expect("writing into a String cannot fail");
            writeln!(
                out,
                "    val {index_field} = Prop<Int>(initial{index_parameter})"
            )
            .expect("writing into a String cannot fail");
        }
        // Declare one state field per child element owned by this scope.
        for (field_name, field_state_class, element) in child_fields {
            let call = self.state_constructor_call(&field_state_class, &element);
            writeln!(out, "    val {field_name} = {call}")
                .expect("writing into a String cannot fail");
        }
        // Declare the holders for nested `if` and `for` scopes and their sync and metrics methods.
        self.emit_scope_instance_members(ctx, scope_index, &mut *out, "    ");
        // Install every binding of this scope once when the row or conditional element exists.
        out.push_str("\n    init {\n");
        // Link two-way properties before ordinary bindings, as Slint does.
        self.emit_two_way_links_for_scope(ctx, scope_index, out, "        ", false);
        for index in 0..field_count {
            self.emit_bindings_for_field(ctx, scope_index, index, out, "        ");
        }
        // Register changed callbacks after the bindings and run init callbacks inside out.
        self.emit_change_callbacks_for_scope(ctx, scope_index, out, "        ");
        self.emit_init_callbacks_for_scope(ctx, scope_index, out, "        ");
        out.push_str("    }\n");
        out.push_str("}\n\n");
        // Write the view composable that draws the scope's root element and its children.
        writeln!(
            out,
            "@Composable\nprivate fun {view_name}(state: {state_class}, focusOrder: List<Int>) {{"
        )
        .expect("writing into a String cannot fail");
        // Text states in this scope get the composition's metrics, and nested scopes match their models.
        self.emit_scope_composable_metrics_and_sync(ctx, scope_index, out, "    ");
        // Read every property with a changed callback so its change is seen during composition.
        self.emit_changed_observes(ctx, scope_index, out, "    ");
        self.in_composable = true;
        let attachments = self.scope_attachments(ctx, scope_index);
        // A nested scope's root is not a definition slot, so no `content()` belongs in its view.
        self.current_slot = None;
        let root_field = ctx.scopes[scope_index].fields[0].clone();
        let root_view = self.render_view_call(&root_field, ctx, "focusOrder");
        self.in_composable = false;
        if attachments.is_empty() {
            writeln!(out, "    {root_view}").expect("writing into a String cannot fail");
        } else {
            writeln!(out, "    {attachments}\n    {root_view}")
                .expect("writing into a String cannot fail");
        }
        out.push_str("}\n\n");
        // A layout child's Cell wrapper is its own composable, so unchanged rows are skipped when one row changes.
        if !is_popup_window(&owner) && !scope.is_list_view_delegate {
            let cell_view_name = format!("{view_name}_LayoutCell");
            let constraints = cell_constraint_arguments("state", &owner);
            writeln!(
                out,
                "@Composable\nprivate fun SlintBoxScope.{cell_view_name}(state: {state_class}, focusOrder: List<Int>) {{\n    Cell(source = state, visible = state.visible.value, layoutOrder = state.layoutOrder.value, {constraints}) {{\n        {view_name}(state, focusOrder)\n    }}\n}}\n"
            )
            .expect("writing into a String cannot fail");
        }
        // Return to the component root scope for any further emission.
        self.current_scope = 0;
    }

    /// What:
    /// `scope_attachments(ctx, scope_index)` writes the list and scroll runtime lines of one scope.
    /// Why:
    /// a ListView,
    /// Flickable or ScrollView needs its live Compose state before any binding in the scope reads it.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// scopeAttachments(ctx: ComponentCtx, scopeIndex: number): string {
    ///   return [listViewAttachments(ctx, scopeIndex), flickableAttachments(ctx, scopeIndex)].filter(Boolean).join('\n');
    /// }
    /// ```
    fn scope_attachments(
        &self,
        ctx: &ComponentCtx,
        scope_index: usize,
    ) -> String {
        // Both runtimes are remembered once, and an empty set contributes no line.
        let mut lines: Vec<String> = Vec::new();
        let list_lines = self.list_view_attachments(ctx, scope_index);
        if !list_lines.is_empty() {
            lines.push(list_lines);
        }
        let flickable_lines = self.flickable_attachments(ctx, scope_index);
        if !flickable_lines.is_empty() {
            lines.push(flickable_lines);
        }
        return lines.join("\n");
    }

    /// What:
    /// `list_view_attachments(ctx, scope_index)` writes the `rememberSlintListViewState` and `attach` lines of one scope.
    /// Why:
    /// a listed element needs its live Compose list state before any binding in the scope reads it.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// listViewAttachments(ctx: ComponentCtx, scopeIndex: number): string {
    ///   return ctx.scopes[scopeIndex].fields.filter(isListView).map(f => `val s = rememberSlintListViewState()\nstate.${f.field}.attach(s)`).join('\n');
    /// }
    /// ```
    fn list_view_attachments(
        &self,
        ctx: &ComponentCtx,
        scope_index: usize,
    ) -> String {
        // One pair of lines per ListView element owned by this scope.
        let mut lines: Vec<String> = Vec::new();
        for field in &ctx.scopes[scope_index].fields {
            if crate::checking_what_can_be_written::list_view_delegate(&field.element.borrow())
                .is_none()
            {
                continue;
            }
            // The local variable and state path of a named field or the scope's root element.
            let (variable, target) = if field.field.is_empty() {
                ("listStateRoot".to_string(), "state".to_string())
            } else {
                (
                    format!("listState{}", names::pascal(&field.field)),
                    format!("state.{}", field.field),
                )
            };
            lines.push(format!("val {variable} = rememberSlintListViewState()"));
            lines.push(format!("{target}.attach({variable})"));
        }
        return lines.join("\n");
    }

    /// What:
    /// `flickable_attachments(ctx, scope_index)` writes the remembered scroll runtime and attach lines of one scope.
    /// Why:
    /// a Flickable or ScrollView element needs its live Compose scroll state before any binding or child reads it.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// flickableAttachments(ctx, scopeIndex): string {
    ///   return ctx.scopes[scopeIndex].fields.filter(isFlickable).map(f => `val s = rememberSlintFlickableState()\nstate.${f.field}.attach(s)`).join('\n');
    /// }
    /// ```
    fn flickable_attachments(
        &self,
        ctx: &ComponentCtx,
        scope_index: usize,
    ) -> String {
        // One pair of lines per Flickable or ScrollView element owned by this scope.
        let mut lines: Vec<String> = Vec::new();
        for field in &ctx.scopes[scope_index].fields {
            // Only the scroll element states need a remembered runtime.
            if field.state_class != "FlickableElementState"
                && field.state_class != "ScrollViewElementState"
            {
                continue;
            }
            // The local variable and state path of a named field or the scope's root element.
            let (variable, target) = if field.field.is_empty() {
                ("flickableStateRoot".to_string(), "state".to_string())
            } else {
                (
                    format!("flickableState{}", names::pascal(&field.field)),
                    format!("state.{}", field.field),
                )
            };
            lines.push(format!("val {variable} = rememberSlintFlickableState()"));
            lines.push(format!("{target}.attach({variable})"));
        }
        return lines.join("\n");
    }

    /// What:
    /// `emit_declared_fields(component, out, indent)` writes one `Prop` or `Cb` field per written member.
    /// Why:
    /// properties and callbacks declared in the `.slint` file become fields under their written names.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// emitDeclaredFields(component: Component, out: string, indent: string): void
    /// ```
    fn emit_declared_fields(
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
    /// `emit_bindings_for_field(ctx, index, out, indent)` writes every source binding of one element.
    /// Why:
    /// a binding becomes a `Prop.bind { ... }` or a callback handler assignment on the target state.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// emitBindingsForField(ctx: ComponentCtx, index: number, out: string, indent: string): void
    /// ```
    fn emit_bindings_for_field(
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
            if !super::two_way::has_ordinary_expression(&binding) {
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
        // A component instance whose slot is inside a layout tells that layout about its direct cell children.
        if let ElementType::Component(child_component) = &base_type {
            let slot_in_layout = matches!(
                crate::children_slots::accepted_default_slot(child_component),
                Some(slot) if slot.in_layout
            );
            let children = element.borrow().children.clone();
            if slot_in_layout && !children.is_empty() {
                let body = self.layout_cells_lambda_body(ctx, scope_index, &children, None);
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
            let body = self.layout_cells_lambda_body(ctx, scope_index, &children, slot_insertion);
            let target = if field.is_root {
                "cells".to_string()
            } else {
                format!("{}.cells", field.field)
            };
            writeln!(out, "{indent}{target} = {{ {body} }}")
                .expect("writing into a String cannot fail");
        }
    }
}

impl Writer {
    /// What:
    /// `emit_path_elements_binding(element, target, ctx, out, indent)` writes a Path's child commands as a list.
    /// Why:
    /// MoveTo,
    /// LineTo,
    /// ArcTo,
    /// CubicTo and Close are geometry children of Path and bind into its elements Prop.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// emitPathElementsBinding(element, target, ctx, out, indent): void {
    ///   const commands = element.children.filter(isPathCommand).map(child => `Path${childType}(${args})`);
    ///   if (commands.length) out += `${indent}${target}.elements.bind { listOf(${commands.join(', ')}) }\n`;
    /// }
    /// ```
    fn emit_path_elements_binding(
        &mut self,
        element: &i_slint_compiler::object_tree::ElementRc,
        target: &str,
        ctx: &ComponentCtx,
        out: &mut String,
        indent: &str,
    ) {
        // Walk each child command element in declaration order.
        let children = element.borrow().children.clone();
        // One rendered Kotlin constructor per supported child command.
        let mut rendered_commands: Vec<String> = Vec::new();
        for child in children {
            // Read the child's builtin name and bound properties before releasing its borrow.
            let builtin_name = {
                let borrowed = child.borrow();
                match &borrowed.base_type {
                    ElementType::Builtin(builtin) => builtin.name.to_string(),
                    _ => continue,
                }
            };
            // Map each supported command element to its support constructor and property order.
            let (constructor, property_order): (&str, &[&str]) = match builtin_name.as_str() {
                "MoveTo" => ("PathMoveTo", &["x", "y"]),
                "LineTo" => ("PathLineTo", &["x", "y"]),
                "ArcTo" => (
                    "PathArcTo",
                    &[
                        "x",
                        "y",
                        "radius-x",
                        "radius-y",
                        "sweep",
                        "large-arc",
                        "x-rotation",
                    ],
                ),
                "CubicTo" => (
                    "PathCubicTo",
                    &[
                        "x",
                        "y",
                        "control-1-x",
                        "control-1-y",
                        "control-2-x",
                        "control-2-y",
                    ],
                ),
                "Close" => ("PathClose", &[]),
                // QuadraticTo was refused by the checker; leave it out of the listing writer's output.
                _ => continue,
            };
            // Collect the child's source-bound properties by name.
            let child_bindings: Vec<(
                String,
                i_slint_compiler::expression_tree::BindingExpression,
            )> = {
                let borrowed = child.borrow();
                let mut collected = Vec::new();
                for (name, cell) in borrowed.real_bindings() {
                    let binding = cell.borrow().clone();
                    if binding.from_source {
                        collected.push((name.to_string(), binding));
                    }
                }
                collected
            };
            // Render each property in constructor order, drawing it from the child's binding when written.
            let mut arguments: Vec<String> = Vec::new();
            for property_name in property_order {
                let mut found_binding: Option<
                    &i_slint_compiler::expression_tree::BindingExpression,
                > = None;
                for (name, binding) in &child_bindings {
                    if name.as_str() == *property_name {
                        found_binding = Some(binding);
                        break;
                    }
                }
                let Some(binding) = found_binding else {
                    continue;
                };
                // Refusal locations name the child binding's own line.
                self.current_location = location_of_binding(binding, &child.borrow());
                let value = self.ex(&binding.expression, ctx);
                arguments.push(format!("{} = {value}", names::camel(property_name)));
            }
            if arguments.is_empty() {
                rendered_commands.push(format!("{constructor}()"));
            } else {
                rendered_commands.push(format!("{constructor}({})", arguments.join(", ")));
            }
        }
        // Emit one elements binding only when the Path has child command elements.
        if rendered_commands.is_empty() {
            return;
        }
        writeln!(
            out,
            "{indent}{target}.bind {{ listOf({}) }}",
            rendered_commands.join(", ")
        )
        .expect("writing into a String cannot fail");
    }
}

/// What:
/// `component_reaches_focus_scope(element, visited)` says whether an element or a component inside it has a
/// FocusScope in its tree.
/// Why:
/// only a screen with a focus scope needs a shared host,
/// so other screens keep their simple root layout.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function componentReachesFocusScope(element: ElementRc, visited: Set<number>): boolean { ... }
/// ```
fn component_reaches_focus_scope(
    element: &i_slint_compiler::object_tree::ElementRc,
    visited: &mut std::collections::BTreeSet<usize>,
) -> bool {
    // A builtin FocusScope or a component inheriting one is the scope this host must share.
    if element
        .borrow()
        .builtin_type()
        .is_some_and(|builtin| return builtin.name == "FocusScope")
    {
        return true;
    }
    // Read the base type and children before recursing so no borrow spans the walk.
    let (base_type, children) = {
        let borrowed = element.borrow();
        (borrowed.base_type.clone(), borrowed.children.clone())
    };
    // A component used as an element may hold a FocusScope inside its own definition.
    if let ElementType::Component(component) = &base_type {
        let address = Rc::as_ptr(component) as usize;
        if visited.insert(address)
            && component_reaches_focus_scope(&component.root_element, visited)
        {
            return true;
        }
    }
    // A plain container may hold a FocusScope below it.
    for child in children {
        if component_reaches_focus_scope(&child, visited) {
            return true;
        }
    }
    return false;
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

/// What:
/// `binding_field_name(name)` names the Kotlin handler field of a written callback binding.
/// Why:
/// a callback such as `clicked` or `open-requested` lives under its camelCase field name.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function bindingFieldName(name: string): string { return ({ 'pressed': 'pressedCallback', 'released': 'releasedCallback' })[name] ?? camel(name); }
/// ```
fn binding_field_name(name: &str) -> String {
    // Built-in accessible actions and touch callbacks use their support field names.
    return match name {
        // Accessible actions live on the support item state under these names.
        "accessible-action-default" => "actionDefault".to_string(),
        "accessible-action-increment" => "actionIncrement".to_string(),
        "accessible-action-decrement" => "actionDecrement".to_string(),
        "accessible-action-set-value" => "actionSetValue".to_string(),
        "accessible-action-expand" => "actionExpand".to_string(),
        // The touch area's press and release callbacks avoid the pressed property name.
        "pressed" => "pressedCallback".to_string(),
        "released" => "releasedCallback".to_string(),
        // Other callbacks live under the camelCase of their written name.
        other => names::property_field(other),
    };
}
