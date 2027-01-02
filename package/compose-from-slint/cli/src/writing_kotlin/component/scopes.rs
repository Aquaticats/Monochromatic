//! Writes nested scope state classes and views,
//! including lazy popup and tooltip content.
//!
//! What:
//! `emit_inline_element_states` writes state classes for child elements with inline properties,
//! `emit_content_scope` writes a popup's or tip's lazy content state and view,
//! and `emit_scope` writes an `if` or `for` scope's state class,
//! view and layout cell wrapper.
//! Why:
//! each conditional element and repeated row owns its state and view separately from the component.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // methods on Writer emitting scope classes and views
//! ```

/// What:
/// `use super::super::writer_state::Writer;` imports the writer state whose binding and tree writers fill the scope.
/// Why:
/// each scope class and view is written through the same binding,
/// callback and tree methods.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Writer } from '../mod';
/// ```
use super::super::writer_state::Writer;

/// What:
/// `use super::super::element::{ComponentCtx, ScopeKind, is_popup_window};` imports the scope table,
/// scope kinds and popup check.
/// Why:
/// scope emission differs between conditional,
/// repeated and popup content scopes.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { isPopupWindow, ScopeKind, type ComponentCtx } from '../element';
/// ```
use super::super::element::{
    ComponentCtx,
    ScopeKind,
    is_popup_window,
};

/// What:
/// `use super::super::app_drawn::{app_interface_name, app_param_name};` imports app-drawn Kotlin names.
/// Why:
/// nested scope constructors take the same app interfaces as their enclosing component state.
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
/// `use super::super::names;` imports Kotlin name helpers.
/// Why:
/// scope classes,
/// row item fields and layout cell functions use Kotlin identifiers from written names.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as names from '../names';
/// ```
use super::super::names;

/// What:
/// `use super::super::element_sizes_and_addresses::cell_constraint_arguments;` spells a layout child's named Cell arguments.
/// Why:
/// a scope's layout cell wrapper passes the root element's constraints to its Cell.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { cellConstraintArguments } from '../mod';
/// ```
use super::super::element_sizes_and_addresses::cell_constraint_arguments;

/// What:
/// `use crate::checking_what_can_be_written::location_of_element;` formats an element's written line.
/// Why:
/// a scope refusal names the repeated or conditional element's line.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { locationOfElement } from '../checking_what_can_be_written';
/// ```
use crate::checking_what_can_be_written::location_of_element;

/// What:
/// `use std::fmt::Write;` brings `writeln!` for building scope Kotlin lines in a String.
/// Why:
/// scope state classes and composables are appended as formatted text.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // template literals
/// ```
use std::fmt::Write;

/// What:
/// `impl Writer` here writes inline element states,
/// lazy content scopes and nested conditional or repeated scope views.
/// Why:
/// an `if` or `for` element owns its own state and view and a popup's children exist only while open.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // methods on Writer emitting scope classes and views
/// ```
impl Writer {
    /// What:
    /// `emit_inline_element_states(ctx, out)` writes the state class of each child with inline properties.
    /// Why:
    /// a builtin's shared support state class cannot hold properties written on one instance.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// emitInlineElementStates(ctx: ComponentCtx, out: string): void
    /// ```
    pub(crate) fn emit_inline_element_states(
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
                i_slint_compiler::element_type::ElementType::Component(child) => {
                    self.app_drawn_uses_for(&child.id)
                }
                _ => Vec::new(),
            };
            let constructor_params = self.constructor_plain_params_for_uses(&uses);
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
    pub(crate) fn emit_content_scope(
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
        // The state says that it is a later part before its children are built, so their first values are no changes.
        out.push_str("    init {\n        SlintLaterParts.begins()\n    }\n");
        for (field_name, field_state_class, element) in child_fields {
            let call = self.state_constructor_call(&field_state_class, &element);
            writeln!(out, "    val {field_name} = {call}")
                .expect("writing into a String cannot fail");
        }
        // Declare the holders for nested `if` and `for` scopes and their sync and metrics methods.
        self.emit_scope_instance_members(ctx, scope_index, &mut *out, "    ");
        // Install the popup's own bindings, every child binding, changed callbacks and init bodies.
        out.push_str("\n    init {\n");
        // Allocate place state only for elements whose x or y is read.
        self.emit_layout_place_reads(ctx, scope_index, out, "        ");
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
        self.emit_absolute_position_readers(ctx, scope_index, out, "        ");
        if kind == ScopeKind::PopupContent && is_popup_window(&owner) {
            self.emit_popup_element_init_callback(&owner, ctx, out, "        ");
        }
        out.push_str("        SlintLaterParts.ends()\n    }\n");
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
    /// `emit_scope(ctx, scope_index, out)` writes one nested scope's state class and view composable.
    /// Why:
    /// an `if` or `for` element owns its state and its view separately from the component that uses it.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// emitScope(ctx: ComponentCtx, scopeIndex: number, out: string): void
    /// ```
    pub(crate) fn emit_scope(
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
        let base_uses = match &owner_base_type {
            i_slint_compiler::element_type::ElementType::Component(child) => {
                self.app_drawn_uses_for(&child.id)
            }
            _ => Vec::new(),
        };
        for id in self.current_component_uses.clone() {
            let parameter = app_param_name(&id);
            let interface = app_interface_name(&id);
            if base_uses.contains(&id) {
                writeln!(out, "    {parameter}: {interface},")
                    .expect("writing into a String cannot fail");
            } else {
                writeln!(out, "    val {parameter}: {interface},")
                    .expect("writing into a String cannot fail");
            }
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
        // The state says that it is a later part before its children are built, so their first values are no changes.
        out.push_str("    init {\n        SlintLaterParts.begins()\n    }\n");
        // Declare the inline properties written on the scope's root element.
        self.emit_declared_fields(&owner.borrow(), &mut *out, "    ", true);
        // Write every function declared on the scope's root element.
        self.emit_function_methods(&owner, ctx, &mut *out, "    ");
        // Declare the row's item and index as ordinary generated state properties.
        if kind == ScopeKind::Repeater {
            let item_parameter = names::pascal(&model_field);
            let index_parameter = names::pascal(&index_field);
            // The row item and index are live so a reused row wakes when the list changes them.
            writeln!(
                out,
                "    val {model_field} = Prop<{item_type_text}>(initial{item_parameter}, true)"
            )
            .expect("writing into a String cannot fail");
            writeln!(
                out,
                "    val {index_field} = Prop<Int>(initial{index_parameter}, true)"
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
        // Allocate place state only for elements whose x or y is read.
        self.emit_layout_place_reads(ctx, scope_index, out, "        ");
        // Link two-way properties before ordinary bindings, as Slint does.
        self.emit_two_way_links_for_scope(ctx, scope_index, out, "        ", false);
        for index in 0..field_count {
            self.emit_bindings_for_field(ctx, scope_index, index, out, "        ");
        }
        // Register changed callbacks after the bindings and run init callbacks inside out.
        self.emit_change_callbacks_for_scope(ctx, scope_index, out, "        ");
        self.emit_init_callbacks_for_scope(ctx, scope_index, out, "        ");
        self.emit_absolute_position_readers(ctx, scope_index, out, "        ");
        out.push_str("        SlintLaterParts.ends()\n    }\n");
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
            let constraints = cell_constraint_arguments("state", &owner, None);
            // A scope root whose x or y is read records the place its layout cell receives.
            let place_argument = if self.place_read(&owner) {
                ", onPlaced = { x, y -> state.placeFromLayout(x, y) }".to_string()
            } else {
                String::new()
            };
            writeln!(
                out,
                "@Composable\nprivate fun SlintBoxScope.{cell_view_name}(state: {state_class}, focusOrder: List<Int>) {{\n    Cell(source = state, visible = state.visible.value, layoutOrder = state.layoutOrder.value, {constraints}{place_argument}) {{\n        {view_name}(state, focusOrder)\n    }}\n}}\n"
            )
            .expect("writing into a String cannot fail");
        }
        // Return to the component root scope for any further emission.
        self.current_scope = 0;
    }
}
