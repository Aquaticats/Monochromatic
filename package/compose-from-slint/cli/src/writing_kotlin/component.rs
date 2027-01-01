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

// What: `use super::element::{ComponentCtx, ScopeKind, callback_signature};` imports the scope table and callback lookup.
// Why: fields and bindings need each scope's element state classes and declared callback signatures.
//
// In TS you'd write (pseudocode):
// ```ts
// import { ComponentCtx, ScopeKind, callbackSignature } from './element';
// ```
use super::element::{
    ComponentCtx,
    ScopeKind,
    callback_signature,
    is_popup_window,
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
    element_ptr,
    layout_cell,
    literals::kotlin_string,
    names,
    source_binding_is_percent,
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
    location_of_property_declaration,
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
        // Build the component's scope table; globals have only their root scope.
        let ctx = ComponentCtx::new(component);
        // Globals write their bindings inside their root state class, not inside compose.
        self.current_scope = 0;
        self.in_composable = false;
        // Set the refusal location to the global's written line.
        self.current_location = location_of_element(&component.root_element.borrow());
        // Open the object declaration.
        writeln!(out, "@Stable\nobject {object_name} {{")
            .expect("writing into a String cannot fail");
        // Declare every written property and callback of the global.
        self.emit_declared_fields(&component.root_element.borrow(), &mut *out, "    ");
        // Write every written function as a method of the object.
        self.emit_function_methods(&component.root_element, &ctx, &mut *out, "    ");
        // Install the written bindings once when the object is made.
        out.push_str("    init {\n");
        // Link two-way properties before ordinary bindings, as Slint does.
        self.emit_two_way_links_for_scope(&ctx, 0, out, "        ");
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
        // Collect the component's scopes and element lookup table.
        let ctx = ComponentCtx::new(component);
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
        // Whether this selected screen contains a focus scope and needs one shared focus host.
        let selected_root = self
            .root_component
            .is_some_and(|ptr| return ptr == Rc::as_ptr(component) as usize);
        let needs_focus_host = selected_root
            && component_reaches_focus_scope(
                &component.root_element,
                &mut std::collections::BTreeSet::new(),
            );
        // Open the state class, marked stable for Compose.
        writeln!(
            out,
            "@Stable\nopen class {state_class} : {}() {{",
            ctx.scopes[0].base_class
        )
        .expect("writing into a String cannot fail");
        // Declare the component's own written properties and callbacks.
        self.emit_declared_fields(&component.root_element.borrow(), &mut *out, "    ");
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
            writeln!(out, "    val {} = {}()", field.field, field.state_class)
                .expect("writing into a String cannot fail");
        }
        // Write every written function as a method of the state class.
        self.emit_function_methods(&component.root_element, &ctx, &mut *out, "    ");
        // Install every written binding once when the state is made.
        out.push_str("\n    init {\n");
        // Link two-way properties before ordinary bindings, as Slint does.
        self.emit_two_way_links_for_scope(&ctx, 0, out, "        ");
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
        // A screen with focus scopes shares one host so sibling scopes and components walk Tab in one order.
        if needs_focus_host {
            writeln!(out, "    SlintFocusHost {{").expect("writing into a String cannot fail");
        }
        // Text, styled text and text input states measure with the same font and density the composable draws with.
        let text_fields: Vec<String> = ctx.scopes[0]
            .fields
            .iter()
            .filter(|field| {
                return matches!(
                    field.state_class.as_str(),
                    "TextState" | "StyledTextState" | "TextInputState"
                );
            })
            .map(|field| {
                if field.is_root {
                    return "state".to_string();
                }
                return format!("state.{}", field.field);
            })
            .collect();
        if !text_fields.is_empty() {
            writeln!(out, "    val metrics = rememberSlintTextMetrics()")
                .expect("writing into a String cannot fail");
            for target in text_fields {
                writeln!(out, "    {target}.metrics = metrics")
                    .expect("writing into a String cannot fail");
            }
        }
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
                let cells = self.render_layout_children(&component.root_element, &ctx, "focusOrder");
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
        // Emit one state class and one view composable for each nested `if` or `for` scope.
        for scope_index in 1..ctx.scopes.len() {
            self.emit_scope(&ctx, scope_index, out);
        }
        // Leave the component at its root scope for the next component.
        self.current_scope = 0;
        self.in_composable = false;
    }

    // What: `emit_content_scope(ctx, scope_index, out)` writes a popup's or tip's lazy content state and view.
    // Why: popup children exist only while the popup is open and tip children only while the tip shows.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // emitContentScope(ctx: ComponentCtx, scopeIndex: number, out: string): void
    // ```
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
        let child_fields: Vec<(String, String)> = ctx.scopes[scope_index]
            .fields
            .iter()
            .map(|field| return (field.field.clone(), field.state_class.clone()))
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
        writeln!(out, ") : ItemState() {{").expect("writing into a String cannot fail");
        for (field_name, field_state_class) in child_fields {
            writeln!(out, "    val {field_name} = {field_state_class}()")
                .expect("writing into a String cannot fail");
        }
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
        // Text states in the content also measure with the font and density they draw with.
        let text_fields: Vec<String> = ctx.scopes[scope_index]
            .fields
            .iter()
            .filter(|field| {
                return matches!(
                    field.state_class.as_str(),
                    "TextState" | "StyledTextState" | "TextInputState"
                );
            })
            .map(|field| return format!("state.{}", field.field))
            .collect();
        if !text_fields.is_empty() {
            writeln!(out, "    val metrics = rememberSlintTextMetrics()")
                .expect("writing into a String cannot fail");
            for target in text_fields {
                writeln!(out, "    {target}.metrics = metrics")
                    .expect("writing into a String cannot fail");
            }
        }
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

    // What: `emit_popup_element_bindings(element, ctx, out, indent)` writes a PopupWindow's own bindings.
    // Why: its place, size and close policy bind on the open state the parent holds while the content state exists.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // emitPopupElementBindings(element, ctx, out, indent): void
    // ```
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

    // What: `emit_popup_element_init_callback(element, ctx, out, indent)` runs a PopupWindow's own init on open.
    // Why: Slint's popup component is made when shown, so its init runs with its children each opening.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // emitPopupElementInitCallback(element, ctx, out, indent): void
    // ```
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

    // What: `emit_scope(ctx, scope_index, out)` writes one nested scope's state class and view composable.
    // Why: an `if` or `for` element owns its state and its view separately from the component that uses it.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // emitScope(ctx: ComponentCtx, scopeIndex: number, out: string): void
    // ```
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
        let child_fields: Vec<(String, String)> = ctx.scopes[scope_index]
            .fields
            .iter()
            .skip(1)
            .map(|field| return (field.field.clone(), field.state_class.clone()))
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
        // Open the state class with its outer state and, for a row, its first item and index.
        writeln!(out, "@Stable\nclass {state_class}(").expect("writing into a String cannot fail");
        writeln!(out, "    val {outer_field}: {parent_state_class},")
            .expect("writing into a String cannot fail");
        if kind == ScopeKind::Repeater {
            let item_parameter = names::pascal(&model_field);
            let index_parameter = names::pascal(&index_field);
            writeln!(out, "    initial{item_parameter}: {item_type_text},")
                .expect("writing into a String cannot fail");
            writeln!(out, "    initial{index_parameter}: Int,")
                .expect("writing into a String cannot fail");
        }
        writeln!(out, ") : {base_class}() {{").expect("writing into a String cannot fail");
        // Declare the inline properties written on the scope's root element.
        self.emit_declared_fields(&owner.borrow(), &mut *out, "    ");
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
        for (field_name, field_state_class) in child_fields {
            writeln!(out, "    val {field_name} = {field_state_class}()")
                .expect("writing into a String cannot fail");
        }
        // Install every binding of this scope once when the row or conditional element exists.
        out.push_str("\n    init {\n");
        // Link two-way properties before ordinary bindings, as Slint does.
        self.emit_two_way_links_for_scope(ctx, scope_index, out, "        ");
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
        // Text, styled text and text input states in a nested scope also measure with the font and density they draw with.
        let text_fields: Vec<String> = ctx.scopes[scope_index]
            .fields
            .iter()
            .filter(|field| {
                return matches!(
                    field.state_class.as_str(),
                    "TextState" | "StyledTextState" | "TextInputState"
                );
            })
            .map(|field| {
                if field.is_root {
                    return "state".to_string();
                }
                return format!("state.{}", field.field);
            })
            .collect();
        if !text_fields.is_empty() {
            writeln!(out, "    val metrics = rememberSlintTextMetrics()")
                .expect("writing into a String cannot fail");
            for target in text_fields {
                writeln!(out, "    {target}.metrics = metrics")
                    .expect("writing into a String cannot fail");
            }
        }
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
        // Return to the component root scope for any further emission.
        self.current_scope = 0;
    }

    // What: `scope_attachments(ctx, scope_index)` writes the list and scroll runtime lines of one scope.
    // Why: a ListView, Flickable or ScrollView needs its live Compose state before any binding in the scope reads it.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // scopeAttachments(ctx: ComponentCtx, scopeIndex: number): string {
    //   return [listViewAttachments(ctx, scopeIndex), flickableAttachments(ctx, scopeIndex)].filter(Boolean).join('\n');
    // }
    // ```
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

    // What: `list_view_attachments(ctx, scope_index)` writes the `rememberSlintListViewState` and `attach` lines of one scope.
    // Why: a listed element needs its live Compose list state before any binding in the scope reads it.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // listViewAttachments(ctx: ComponentCtx, scopeIndex: number): string {
    //   return ctx.scopes[scopeIndex].fields.filter(isListView).map(f => `val s = rememberSlintListViewState()\nstate.${f.field}.attach(s)`).join('\n');
    // }
    // ```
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

    // What: `flickable_attachments(ctx, scope_index)` writes the remembered scroll runtime and attach lines of one scope.
    // Why: a Flickable or ScrollView element needs its live Compose scroll state before any binding or child reads it.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // flickableAttachments(ctx, scopeIndex): string {
    //   return ctx.scopes[scopeIndex].fields.filter(isFlickable).map(f => `val s = rememberSlintFlickableState()\nstate.${f.field}.attach(s)`).join('\n');
    // }
    // ```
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

    // What: `emit_declared_fields(component, out, indent)` writes one `Prop` or `Cb` field per written member.
    // Why: properties and callbacks declared in the `.slint` file become fields under their written names.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // emitDeclaredFields(component: Component, out: string, indent: string): void
    // ```
    fn emit_declared_fields(
        &mut self,
        element: &i_slint_compiler::object_tree::Element,
        out: &mut String,
        indent: &str,
    ) {
        // Read declarations from the element.
        let declarations = element.property_declarations.clone();
        for (name, declaration) in declarations {
            // Skip compiler-internal layout-info properties.
            if name.contains("layoutinfo") || name.contains("layout-info") {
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
                let mut cell_infos: Vec<String> = Vec::new();
                for child in children {
                    let child_ptr = element_ptr(&child);
                    let Some(child_index) = ctx.scopes[scope_index].by_ptr.get(&child_ptr) else {
                        continue;
                    };
                    let child_field = &ctx.scopes[scope_index].fields[*child_index];
                    if !child_field.field.is_empty() {
                        cell_infos.push(layout_cell(&child_field.field, &child_field.element));
                    }
                }
                if !cell_infos.is_empty() {
                    let content_prefix = if field.is_root {
                        String::new()
                    } else {
                        format!("{}.", field.field)
                    };
                    writeln!(
                        out,
                        "{indent}{content_prefix}slintContentCells = {{ listOf({}) }}",
                        cell_infos.join(", ")
                    )
                    .expect("writing into a String cannot fail");
                }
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
            if let Some(insertion_index) = slot_insertion {
                let mut before: Vec<String> = Vec::new();
                let mut after: Vec<String> = Vec::new();
                for (child_index, child) in children.iter().enumerate() {
                    let child_ptr = element_ptr(child);
                    let Some(scope_child_index) = ctx.scopes[scope_index].by_ptr.get(&child_ptr)
                    else {
                        continue;
                    };
                    let child_field = &ctx.scopes[scope_index].fields[*scope_child_index];
                    if child_field.field.is_empty() {
                        continue;
                    }
                    let cell = layout_cell(&child_field.field, &child_field.element);
                    if child_index < insertion_index {
                        before.push(cell);
                    } else {
                        after.push(cell);
                    }
                }
                let mut parts: Vec<String> = Vec::new();
                if !before.is_empty() {
                    parts.push(format!("listOf({})", before.join(", ")));
                }
                parts.push("slintContentCells()".to_string());
                if !after.is_empty() {
                    parts.push(format!("listOf({})", after.join(", ")));
                }
                let target = if field.is_root {
                    "cells".to_string()
                } else {
                    format!("{}.cells", field.field)
                };
                writeln!(out, "{indent}{target} = {{ {} }}", parts.join(" + "))
                    .expect("writing into a String cannot fail");
            } else {
                let mut cell_infos: Vec<String> = Vec::new();
                for child in children {
                    let child_ptr = element_ptr(&child);
                    let Some(child_index) = ctx.scopes[scope_index].by_ptr.get(&child_ptr) else {
                        continue;
                    };
                    let child_field = &ctx.scopes[scope_index].fields[*child_index];
                    if !child_field.field.is_empty() {
                        cell_infos.push(layout_cell(&child_field.field, &child_field.element));
                    }
                }
                let target = if field.is_root {
                    "cells".to_string()
                } else {
                    format!("{}.cells", field.field)
                };
                writeln!(out, "{indent}{target} = {{ listOf({}) }}", cell_infos.join(", "))
                    .expect("writing into a String cannot fail");
            }
        }
    }
}

impl Writer {
    // What: `emit_path_elements_binding(element, target, ctx, out, indent)` writes a Path's child commands as a list.
    // Why: MoveTo, LineTo, ArcTo, CubicTo and Close are geometry children of Path and bind into its elements Prop.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // emitPathElementsBinding(element, target, ctx, out, indent): void {
    //   const commands = element.children.filter(isPathCommand).map(child => `Path${childType}(${args})`);
    //   if (commands.length) out += `${indent}${target}.elements.bind { listOf(${commands.join(', ')}) }\n`;
    // }
    // ```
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

// What: `binding_field_name(name)` names the Kotlin handler field of a written callback binding.
// Why: a callback such as `clicked` or `open-requested` lives under its camelCase field name.
//
// In TS you'd write (pseudocode):
// ```ts
// function bindingFieldName(name: string): string { return ({ 'pressed': 'pressedCallback', 'released': 'releasedCallback' })[name] ?? camel(name); }
// ```
// What: `component_reaches_focus_scope(element, visited)` says whether an element or a component inside it has a
// FocusScope in its tree.
// Why: only a screen with a focus scope needs a shared host, so other screens keep their simple root layout.
//
// In TS you'd write (pseudocode):
// ```ts
// function componentReachesFocusScope(element: ElementRc, visited: Set<number>): boolean { ... }
// ```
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

// What: `binding_field_name(name)` names the Kotlin handler field of a written callback binding.
// Why: a callback such as `clicked` or `open-requested` lives under its camelCase field name.
//
// In TS you'd write (pseudocode):
// ```ts
// function bindingFieldName(name: string): string { return ({ 'pressed': 'pressedCallback', 'released': 'releasedCallback' })[name] ?? camel(name); }
// ```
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
