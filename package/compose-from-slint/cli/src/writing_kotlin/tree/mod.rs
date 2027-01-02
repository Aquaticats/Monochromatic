//! Renders element trees as composable calls in declaration order.
//!
//! What:
//! this top file walks an element's children and renders one item,
//! `wrappers_and_models.rs` classifies models and wraps places,
//! `views.rs` builds one element's view call,
//! `popup_and_tooltip.rs` writes popup and tooltip wrappers,
//! `list_view_rows.rs` writes lazy ListView rows,
//! and `layout_children.rs` wraps each layout child in a Cell.
//! Why:
//! placing and drawing written children is separate from the state class bindings.
//!
//! Files in this folder,
//! each using only files listed before it:
//!
//! - `wrappers_and_models.rs`
//! - `popup_and_tooltip.rs`
//! - `list_view_rows.rs`
//! - `layout_children.rs`
//! - `views.rs`
//! - `mod.rs`
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // index.ts
//! export * from './wrappers_and_models';
//! export * from './popup_and_tooltip';
//! export * from './list_view_rows';
//! export * from './layout_children';
//! export * from './views';
//! ```

/// What:
/// `mod wrappers_and_models;` declares the sibling file with model classification and place wrappers.
/// Why:
/// the tree,
/// list view and scope writers share one place and model rule.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // import './wrappers_and_models';
/// ```
mod wrappers_and_models;

/// What:
/// `mod popup_and_tooltip;` declares the sibling file that writes popup and tooltip wrappers.
/// Why:
/// popup and tooltip children exist only while open or hovered.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // import './popup_and_tooltip';
/// ```
mod popup_and_tooltip;

/// What:
/// `mod list_view_rows;` declares the sibling file that writes lazy ListView rows.
/// Why:
/// a list writes one row composable per place in its model.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // import './list_view_rows';
/// ```
mod list_view_rows;

/// What:
/// `mod layout_children;` declares the sibling file that wraps layout children in Cells.
/// Why:
/// a hidden cell keeps its place while an absent conditional cell contributes nothing.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // import './layout_children';
/// ```
mod layout_children;

/// What:
/// `mod views;` declares the sibling file that builds one element's view call.
/// Why:
/// each builtin or user component element calls its support or generated view with children.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // import './views';
/// ```
mod views;

/// What:
/// `use self::wrappers_and_models::{has_place_bindings, is_implicit_size_element, slint_place_size_arguments};`
/// imports the place helpers.
/// Why:
/// child rendering decides placement,
/// implicit-size centering and size arguments through these helpers.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { hasPlaceBindings, isImplicitSizeElement, slintPlaceSizeArguments } from './wrappers_and_models';
/// ```
use self::wrappers_and_models::{
    has_place_bindings,
    is_implicit_size_element,
    slint_place_size_arguments,
};

/// What:
/// `use super::element_layout_info_contribution::element_is_layout;` imports the layout check.
/// Why:
/// a component whose root is a layout places itself as a written layout does,
/// so wrapping it in SlintPlace would apply its written x and y twice.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { elementIsLayout } from './element_layout_info_contribution';
/// ```
use super::element_layout_info_contribution::element_is_layout;

/// What:
/// `use i_slint_compiler::element_type::ElementType;` imports the base-kind enum.
/// Why:
/// placing an element depends on whether it is a layout,
/// a popup,
/// a timer or a builtin element.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { ElementType } from 'i-slint-compiler/element_type';
/// ```
use i_slint_compiler::element_type::ElementType;

/// What:
/// `use i_slint_compiler::object_tree::ElementRc;` imports one element's shared compiler cell.
/// Why:
/// child rendering and content child rendering take a parent or owner element cell.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { ElementRc } from 'i-slint-compiler/object_tree';
/// ```
use i_slint_compiler::object_tree::ElementRc;

/// What:
/// `use super::element_sizes_and_addresses::element_ptr;` imports the element address helper.
/// Why:
/// children are matched to nested scopes by their shared element address.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { elementPtr } from './mod';
/// ```
use super::element_sizes_and_addresses::element_ptr;

/// What:
/// `use super::writer_state::Writer;` imports the writer state whose expression renderer builds place values.
/// Why:
/// nested scopes and placed rows evaluate Slint expressions through the writer.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Writer } from './mod';
/// ```
use super::writer_state::Writer;

/// What:
/// `use super::element::{ComponentCtx, ElementField, ScopeKind, is_popup_window};` imports the scope table types.
/// Why:
/// child rendering resolves fields,
/// scope kinds and popup placement through the component context.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { isPopupWindow, ScopeKind, type ComponentCtx, type ElementField } from './element';
/// ```
use super::element::{
    ComponentCtx,
    ElementField,
    ScopeKind,
    is_popup_window,
};

/// What:
/// `pub(crate) use self::wrappers_and_models::{ModelLoop, model_loop};` exposes model classification to scope writers.
/// Why:
/// repeated scopes sync their row instances by the same count or list model shape as the tree.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export { ModelLoop, modelLoop } from './wrappers_and_models';
/// ```
pub(crate) use self::wrappers_and_models::{
    ModelLoop,
    model_loop,
};

/// What:
/// `center_implicit_child(element, state_path, parent_field, rendered)` centers an unplaced implicit-size child.
/// Why:
/// Slint centers a text or picture with implicit size and no written place in its parent,
/// whether it is a direct child or sits inside a conditional or repeated scope.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function centerImplicitChild(element: Element, statePath: string, parent: ElementField, rendered: string): string { ... }
/// ```
fn center_implicit_child(
    element: &ElementRc,
    state_path: &str,
    parent_field: &ElementField,
    rendered: String,
) -> String {
    // Only an unplaced implicit-size element centers in its parent.
    if rendered.is_empty() || !is_implicit_size_element(element) || has_place_bindings(element) {
        return rendered;
    }
    // The parent's width and height in logical pixels, read from its state field.
    let parent_width = if parent_field.is_root {
        "state.assignedWidth".to_string()
    } else {
        format!("state.{}.width.value", parent_field.field)
    };
    let parent_height = if parent_field.is_root {
        "state.assignedHeight".to_string()
    } else {
        format!("state.{}.height.value", parent_field.field)
    };
    // The child's own preferred width and the height it asks at that width.
    let child_width = format!("{state_path}.infoH().preferred");
    let child_height = format!("{state_path}.infoV({child_width}).preferred");
    return format!(
        "SlintPlace(\n    (({parent_width} - {child_width}) / 2f),\n    (({parent_height} - {child_height}) / 2f),\n    {child_width},\n    {child_height}\n) {{\n{rendered}\n}}"
    );
}

/// What:
/// `impl Writer` here renders an element's children,
/// nested scopes,
/// one element item and lazy content children.
/// Why:
/// the root composable and every container draw their children through one declaration-order walk.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // methods on Writer rendering element children and items
/// ```
impl Writer {
    /// What:
    /// `render_children(parent, ctx, focus_path)` renders every written child of an element in declaration order.
    /// Why:
    /// the root composable and every container element draw their children through this one walk,
    /// and each child
    /// keeps its declaration-order segment for Tab order.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// renderChildren(parent: ElementRc, ctx: ComponentCtx, focusPath: string): string
    /// ```
    pub(crate) fn render_children(
        &mut self,
        parent: &ElementRc,
        ctx: &ComponentCtx,
        focus_path: &str,
    ) -> String {
        // Collect children first so the element borrow ends before rendering.
        let children = parent.borrow().children.clone();
        // Render each child and join with newlines.
        let mut lines: Vec<String> = Vec::new();
        // The slot position in this parent, when this parent is the component's @children parent.
        let slot_index = self
            .current_slot
            .as_ref()
            .filter(|slot| return slot.parent_ptr == element_ptr(parent))
            .map(|slot| return slot.insertion_index);
        // The parent's Kotlin field, used to center an implicit-size child in the parent.
        let parent_field = ctx.lookup(parent).cloned();
        // The number of written children decides whether a slot sits at the end.
        let child_count = children.len();
        for (child_index, child_element) in children.iter().enumerate() {
            // A supplied children slot is inserted at its written place among the parent's children.
            if slot_index == Some(child_index) {
                lines.push("content()".to_string());
            }
            let child = child_element.clone();
            let child_ptr = element_ptr(&child);
            // This child's declaration-order segment below the parent's path.
            let child_path = format!("{focus_path} + listOf({child_index})");
            let nested =
                ctx.scopes[self.current_scope]
                    .nested
                    .iter()
                    .copied()
                    .find(|scope_index| {
                        return element_ptr(&ctx.scopes[*scope_index].owner_element) == child_ptr;
                    });
            let text = if let Some(scope_index) = nested {
                self.render_nested_scope(
                    scope_index,
                    ctx,
                    false,
                    &child_path,
                    parent_field.as_ref(),
                )
            } else {
                let Some(field) = ctx.lookup(&child).cloned() else {
                    continue;
                };
                // The child's view call, centered in the parent when it has implicit size and no place.
                let rendered = self.render_item(&field, ctx, false, &child_path);
                if let Some(owner_field) = parent_field.as_ref() {
                    center_implicit_child(
                        &child,
                        &format!("state.{}", field.field),
                        owner_field,
                        rendered,
                    )
                } else {
                    rendered
                }
            };
            if !text.is_empty() {
                lines.push(text);
            }
        }
        // A slot at the end of the parent's children comes after them all.
        if slot_index == Some(child_count) {
            lines.push("content()".to_string());
        }
        return lines.join("\n");
    }

    /// What:
    /// `render_nested_scope(scope_index, ctx, in_layout, scope_path, parent_field)` writes the `if` or `for` that owns one scope.
    /// Why:
    /// a conditional element's state lives inside its branch,
    /// a repeated element gets one state per place in its
    /// model,
    /// and each row keeps its declaration-order path for Tab order.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// renderNestedScope(scopeIndex: number, ctx: ComponentCtx, inLayout: boolean, scopePath: string): string
    /// ```
    pub(crate) fn render_nested_scope(
        &mut self,
        scope_index: usize,
        ctx: &ComponentCtx,
        in_layout: bool,
        scope_path: &str,
        parent_field: Option<&ElementField>,
    ) -> String {
        // The scope's own data, cloned before any writer call borrows the table.
        let scope = &ctx.scopes[scope_index];
        let owner = scope.owner_element.clone();
        let kind = scope.kind;
        let state_var = scope.state_var.clone();
        let view_name = scope.view_name.clone();
        let deferred = self.use_deferred_place(&owner);
        // The condition or model expression lives on the repeated element record.
        let (is_conditional, _model) = {
            let borrowed = owner.borrow();
            let repeated = borrowed
                .repeated
                .as_ref()
                .expect("a nested scope belongs to a repeated element");
            (repeated.is_conditional_element, repeated.model.clone())
        };
        // The call to the scope's view, wrapped for a layout cell or a written place.
        let view_in_parent = |view_path: &str| -> String {
            let call = format!("{view_name}({state_var}, {view_path})");
            // A popup places itself through SlintPopupWindow at its authored window coordinates.
            if is_popup_window(&owner) {
                return call;
            }
            if in_layout {
                return format!("{view_name}_LayoutCell({state_var}, {view_path})");
            }
            if has_place_bindings(&owner) {
                // What: `width` and `height` are the scope's fixed lengths, or NaN for an axis that fills the parent.
                // Why: a deferred place must tell an unassigned or parent-filled axis apart from a written zero length.
                let (width, height, fill_arguments) =
                    slint_place_size_arguments(&state_var, &owner);
                if deferred {
                    return format!(
                        "SlintPlaced({{ {state_var}.x.value }}, {{ {state_var}.y.value }}, {{ {width} }}, {{ {height} }}) {{\n{call}\n}}"
                    );
                }
                return format!(
                    "SlintPlace({state_var}.x.value, {state_var}.y.value, {width}, {height}, widthPercent = {state_var}.widthPercent.value, heightPercent = {state_var}.heightPercent.value{fill_arguments}) {{\n{call}\n}}"
                );
            }
            if let Some(owner_field) = parent_field {
                return center_implicit_child(&owner, &state_var, owner_field, call);
            }
            return call;
        };
        if is_conditional || kind == ScopeKind::Conditional {
            // The state holder was synced at the top of the enclosing composable; it is present only while true.
            let holder_field = format!("{}State", ctx.scopes[scope_index].state_var);
            // The remembered path keeps the same list object while the screen stays still, so the branch is skipped.
            let path_var = format!("slintPath{scope_index}");
            let wrapped = view_in_parent(&path_var);
            return format!(
                "val {state_var} = state.{holder_field}\nif ({state_var} != null) {{\n    val {path_var} = remember(focusOrder) {{ {scope_path} }}\n{wrapped}\n}}"
            );
        }
        // A repeated element loops over the scope's row instances, which the holder synced with the model.
        let rows_field = format!("{}Rows", ctx.scopes[scope_index].state_var);
        let loop_index = format!("rowIndex{scope_index}");
        let row_path = format!("{scope_path} + listOf({loop_index})");
        // Each row remembers its path list, so an added row does not change an existing row's parameters.
        let path_var = format!("slintPath{scope_index}");
        let wrapped = view_in_parent(&path_var);
        return format!(
            "state.{rows_field}.instances().forEachIndexed {{ {loop_index}, {state_var} ->\n    val {path_var} = remember(focusOrder, {loop_index}) {{ {row_path} }}\n    {wrapped}\n}}"
        );
    }

    /// What:
    /// `render_item(field, ctx, inside_layout, element_path)` renders one element's view call and its children.
    /// Why:
    /// every element becomes one support view or generated composable call,
    /// possibly placed or celled,
    /// and its own
    /// declaration-order segment reaches any focus scope below it.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// renderItem(field: ElementField, ctx: ComponentCtx, insideLayout: boolean, elementPath: string): string
    /// ```
    pub(crate) fn render_item(
        &mut self,
        field: &ElementField,
        ctx: &ComponentCtx,
        inside_layout: bool,
        element_path: &str,
    ) -> String {
        // Build the element's own view call with its children.
        let call = self.render_view_call(field, ctx, element_path);
        if call.is_empty() {
            return call;
        }
        // Inside a layout the parent's Cell already holds the element.
        if inside_layout {
            return call;
        }
        // The base type decides whether the element places itself.
        let base_type = field.element.borrow().base_type.clone();
        // A layout, including a component whose root is a layout, places itself; a popup places itself and a timer
        // draws nothing; other placed elements get SlintPlace around them.
        let self_placing = element_is_layout(&field.element)
            || matches!(
                base_type,
                ElementType::Builtin(ref builtin) if matches!(builtin.name.as_str(), "PopupWindow" | "Timer")
            );
        if !self_placing && has_place_bindings(&field.element) {
            return self.wrap_in_place(&field.element, &field.field, &call);
        }
        return call;
    }

    /// What:
    /// `render_content_children(owner, scope_index, ctx, focus_path)` renders a popup's or tip's own children.
    /// Why:
    /// a content scope's root is not one element;
    /// it draws each child of its owner in declaration order
    /// and gives each child its declaration-order path for focus.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// renderContentChildren(owner: ElementRc, scopeIndex: number, ctx: ComponentCtx, focusPath: string): string
    /// ```
    pub(crate) fn render_content_children(
        &mut self,
        owner: &ElementRc,
        scope_index: usize,
        ctx: &ComponentCtx,
        focus_path: &str,
    ) -> String {
        // Collect children first so the owner borrow ends before rendering.
        let children = owner.borrow().children.clone();
        let mut lines: Vec<String> = Vec::new();
        for (child_index, child) in children.iter().enumerate() {
            // This child's declaration-order segment below the owner's path.
            let child_path = format!("{focus_path} + listOf({child_index})");
            let child_ptr = element_ptr(child);
            let nested = ctx.scopes[scope_index]
                .nested
                .iter()
                .copied()
                .find(|nested_index| {
                    return element_ptr(&ctx.scopes[*nested_index].owner_element) == child_ptr;
                });
            let text = if let Some(nested_index) = nested {
                self.render_nested_scope(nested_index, ctx, false, &child_path, None)
            } else {
                let field = ctx.scopes[scope_index]
                    .by_ptr
                    .get(&child_ptr)
                    .and_then(|index| return ctx.scopes[scope_index].fields.get(*index))
                    .cloned();
                match field {
                    Some(found_field) => self.render_item(&found_field, ctx, false, &child_path),
                    None => continue,
                }
            };
            if !text.is_empty() {
                lines.push(text);
            }
        }
        return lines.join("\n");
    }
}
