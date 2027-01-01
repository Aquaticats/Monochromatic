//! Renders one component's written element tree as Compose calls.
//!
//! What:
//! it writes each written child in declaration order,
//! wraps a placed element in `SlintPlace`,
//! wraps a layout cell in `Cell`,
//! writes an `if` element inside a Compose `if` with its own remembered state,
//! writes a `for` element as a keyed loop with one remembered state per row,
//! and calls the support view for each builtin or the generated composable for each user component.
//! Why:
//! declaration order is the reading and focus order,
//! an `if` element exists only while its condition is true,
//! and a keyed row keeps its state across moves while a changed row alone gets a new one.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // methods on Writer emitting the component's composable body
//! ```

// What: `use super::element::{ComponentCtx, ElementField, ScopeKind, element_ptr};` imports the scope table types.
// Why: the tree walk needs the Kotlin field, state class and owner scope of each written element.
//
// In TS you'd write (pseudocode):
// ```ts
// import { ComponentCtx, ElementField } from './element';
// ```
use super::element::{
    ComponentCtx,
    ElementField,
    ScopeKind,
};

// What: `use super::{Writer, names};` imports the writer state and naming helpers.
// Why: composable and component names come from the written component id.
//
// In TS you'd write (pseudocode):
// ```ts
// import { Writer, names } from './mod';
// ```
use super::{
    Writer,
    element_ptr,
    names,
};

// What: `use i_slint_compiler::element_type::ElementType;` imports the base-kind enum.
// Why: the call depends on whether an element is a builtin item or a user component.
//
// In TS you'd write (pseudocode):
// ```ts
// import type { ElementType } from 'i-slint-compiler/element_type';
// ```
use i_slint_compiler::element_type::ElementType;

// What: `use i_slint_compiler::expression_tree::Expression;` imports resolved expressions.
// Why: an `if` condition and a `for` model are expressions rendered in the enclosing scope.
//
// In TS you'd write (pseudocode):
// ```ts
// import type { Expression } from 'i-slint-compiler/expression_tree';
// ```
use i_slint_compiler::expression_tree::Expression;

// What: `use i_slint_compiler::langtype::Type;` imports Slint's resolved type enum.
// Why: the model expression's type says whether a `for` repeats a number or walks a list.
//
// In TS you'd write (pseudocode):
// ```ts
// import type { Type } from 'i-slint-compiler/langtype';
// ```
use i_slint_compiler::langtype::Type;

// What: `use i_slint_compiler::object_tree::ElementRc;` imports the shared element cell type.
// Why: children are walked by their compiler element records.
//
// In TS you'd write (pseudocode):
// ```ts
// import type { ElementRc } from 'i-slint-compiler/object_tree';
// ```
use i_slint_compiler::object_tree::ElementRc;

// What: `enum ModelLoop<'a>` says how one `for` model is turned into a Kotlin loop.
// Why: a count model is a number of rows while an array or untyped model is a Kotlin list.
//
// In TS you'd write (pseudocode):
// ```ts
// type ModelLoop = { kind: 'count', expression: Expression } | { kind: 'list', expression: Expression };
// ```
enum ModelLoop<'a> {
    // A number repeated this many times, each row holding its index.
    Count(&'a Expression),
    // A list walked with its index and item.
    List(&'a Expression),
}

impl Writer {
    // What: `render_children(parent, ctx)` renders every written child of an element in declaration order.
    // Why: the root composable and every container element draw their children through this one walk.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // renderChildren(parent: ElementRc, ctx: ComponentCtx): string
    // ```
    pub(super) fn render_children(
        &mut self,
        parent: &ElementRc,
        ctx: &ComponentCtx,
    ) -> String {
        // Collect children first so the element borrow ends before rendering.
        let children = parent.borrow().children.clone();
        // Render each child and join with newlines.
        let mut lines: Vec<String> = Vec::new();
        for child in children {
            let text = self.render_child(&child, ctx, false);
            if !text.is_empty() {
                lines.push(text);
            }
        }
        return lines.join("\n");
    }

    // What: `render_child(child, ctx, in_layout)` renders one direct child of the current scope.
    // Why: a repeated or conditional child draws through its scope while any other child draws as its field.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // renderChild(child: ElementRc, ctx: ComponentCtx, inLayout: boolean): string
    // ```
    fn render_child(
        &mut self,
        child: &ElementRc,
        ctx: &ComponentCtx,
        in_layout: bool,
    ) -> String {
        // Look for a nested scope whose owner is this child.
        let child_ptr = element_ptr(child);
        let nested = ctx.scopes[self.current_scope]
            .nested
            .iter()
            .copied()
            .find(|scope_index| {
                return element_ptr(&ctx.scopes[*scope_index].owner_element) == child_ptr;
            });
        if let Some(scope_index) = nested {
            return self.render_nested_scope(scope_index, ctx, in_layout);
        }
        // Any other child is one of this scope's fields.
        let field = ctx.scopes[self.current_scope]
            .by_ptr
            .get(&child_ptr)
            .and_then(|index| return ctx.scopes[self.current_scope].fields.get(*index))
            .cloned();
        let Some(found_field) = field else {
            return String::new();
        };
        return self.render_item(&found_field, ctx, in_layout);
    }

    // What: `render_nested_scope(scope_index, ctx, in_layout)` writes the `if` or `for` that owns one scope.
    // Why: a conditional element's state lives inside its branch, and a repeated element gets one keyed state per row.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // renderNestedScope(scopeIndex: number, ctx: ComponentCtx, inLayout: boolean): string
    // ```
    fn render_nested_scope(
        &mut self,
        scope_index: usize,
        ctx: &ComponentCtx,
        in_layout: bool,
    ) -> String {
        // The scope's own data, cloned before any writer call borrows the table.
        let scope = &ctx.scopes[scope_index];
        let owner = scope.owner_element.clone();
        let kind = scope.kind;
        let state_var = scope.state_var.clone();
        let view_name = scope.view_name.clone();
        let state_class = scope.state_class.clone();
        let outer_field = scope.outer_field.clone();
        let model_field = scope.model_field.clone();
        let index_field = scope.index_field.clone();
        // The condition or model expression lives on the repeated element record.
        let (is_conditional, model) = {
            let borrowed = owner.borrow();
            let repeated = borrowed
                .repeated
                .as_ref()
                .expect("a nested scope belongs to a repeated element");
            (repeated.is_conditional_element, repeated.model.clone())
        };
        // The call to the scope's view, wrapped for a layout cell or a written place.
        let view_in_parent = || -> String {
            let call = format!("{view_name}({state_var})");
            if in_layout {
                return format!("Cell(visible = {state_var}.visible.value) {{\n{call}\n}}");
            }
            if has_place_bindings(&owner) {
                return format!(
                    "SlintPlace({state_var}.x.value, {state_var}.y.value, {state_var}.width.value, {state_var}.height.value) {{\n{call}\n}}"
                );
            }
            return format!("{view_name}({state_var})");
        };
        if is_conditional || kind == ScopeKind::Conditional {
            // Render the condition in the enclosing scope, where its properties are visible.
            let condition = self.ex(&model, ctx);
            let wrapped = view_in_parent();
            // The state is remembered inside the branch: it is made when true and gone when false.
            return format!(
                "if ({condition}) {{\n    val {state_var} = remember {{ {state_class}({outer_field} = state) }}\n{wrapped}\n}}"
            );
        }
        // A repeated element loops over its model, keying each row by its item.
        let index_parameter = names::pascal(&index_field);
        let item_parameter = names::pascal(&model_field);
        let loop_index = format!("rowIndex{scope_index}");
        let loop_item = format!("rowItem{scope_index}");
        let build_row = |key_text: &str, initial_index: &str, initial_item: &str| -> String {
            let wrapped = view_in_parent();
            // A moved row gets its new index outside composition so no remembered value stays stale.
            return format!(
                "key({key_text}) {{\n    val {state_var} = remember {{ {state_class}({outer_field} = state, initial{item_parameter} = {initial_item}, initial{index_parameter} = {initial_index}) }}\n    SideEffect {{\n        {state_var}.{index_field}.set({initial_index})\n    }}\n{wrapped}\n}}"
            );
        };
        match model_loop(&model) {
            Some(ModelLoop::Count(count_expression)) => {
                // The count expression is evaluated in the enclosing scope and clamped to a row count.
                let count_value = self.ex(count_expression, ctx);
                let count_var = format!("rowCount{scope_index}");
                let body = build_row(&loop_index, &loop_index, &loop_index);
                return format!(
                    "val {count_var} = maxOf(0f, ({count_value}).toFloat()).toInt()\nfor ({loop_index} in 0 until {count_var}) {{\n    val {loop_item} = {loop_index}\n    {body}\n}}"
                );
            }
            Some(ModelLoop::List(list_expression)) => {
                // A list model is walked with Kotlin's indexed loop; the item is its key.
                let list_value = self.ex(list_expression, ctx);
                let body = build_row(&loop_item, &loop_index, &loop_item);
                return format!(
                    "({list_value}).forEachIndexed {{ {loop_index}, {loop_item} ->\n{body}\n}}"
                );
            }
            None => {
                // The checker refuses unsupported models before the writer runs; refuse again here.
                self.current_location =
                    crate::checking_what_can_be_written::location_of_element(&owner.borrow());
                self.refuse("this `for` model can't be written as Compose yet".to_string());
                return String::new();
            }
        }
    }

    // What: `render_item(field, ctx, inside_layout)` renders one element's view call and its children.
    // Why: every element becomes one support view or generated composable call, possibly placed or celled.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // renderItem(field: ElementField, ctx: ComponentCtx, insideLayout: boolean): string
    // ```
    pub(super) fn render_item(
        &mut self,
        field: &ElementField,
        ctx: &ComponentCtx,
        inside_layout: bool,
    ) -> String {
        // Build the element's own view call with its children.
        let call = self.render_view_call(field, ctx);
        if call.is_empty() {
            return call;
        }
        // Inside a layout the parent's Cell already holds the element.
        if inside_layout {
            return call;
        }
        // The base type decides whether the element places itself.
        let base_type = field.element.borrow().base_type.clone();
        // A layout places itself; other placed elements get SlintPlace around them.
        let self_placing = matches!(
            base_type,
            ElementType::Builtin(ref builtin) if builtin.name == "HorizontalLayout" || builtin.name == "VerticalLayout"
        );
        if !self_placing && has_place_bindings(&field.element) {
            return self.wrap_in_place(&field.field, &call);
        }
        return call;
    }

    // What: `render_view_call(field, ctx)` renders one element's view call without its place wrapper.
    // Why: a scope view draws its root element itself, while its parent wraps the whole scope in Cell or SlintPlace.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // renderViewCall(field: ElementField, ctx: ComponentCtx): string
    // ```
    pub(super) fn render_view_call(
        &mut self,
        field: &ElementField,
        ctx: &ComponentCtx,
    ) -> String {
        // The Kotlin receiver of this element's state, with `state.` inside a composable.
        let receiver = if field.field.is_empty() {
            "state".to_string()
        } else {
            format!("state.{}", field.field)
        };
        // The base type determines the call form.
        let base_type = field.element.borrow().base_type.clone();
        // A ListView element owns a keyed `for` delegate and is drawn by the list support.
        if let Some(delegate) =
            crate::checking_what_can_be_written::list_view_delegate(&field.element.borrow())
        {
            return self.render_list_view(&receiver, &delegate, ctx);
        }
        // Build the element's own call, with children where the kind holds them.
        match &base_type {
            // A user component instance calls its own generated composable.
            ElementType::Component(component) => {
                let compose_name = names::compose_name(&component.id);
                return format!("{compose_name}({receiver})");
            }
            // A builtin element calls its support view.
            ElementType::Builtin(builtin) => {
                match builtin.name.as_str() {
                    // A text draws its characters and keeps the written state.
                    "Text" | "SimpleText" | "ComplexText" => return format!("Text({receiver})"),
                    // A rectangle draws its fill and holds its children.
                    "Rectangle" | "BasicBorderRectangle" | "BorderRectangle" => {
                        let children = self.render_children(&field.element, ctx);
                        return format!("Rectangle({receiver}) {{\n{children}\n}}");
                    }
                    // A touch area draws nothing and answers taps.
                    "TouchArea" => return format!("TouchArea({receiver})"),
                    // A picture draws its image.
                    "Image" | "ImageItem" => return format!("Image({receiver})"),
                    // An empty placeholder holds its children.
                    "Empty" => {
                        let children = self.render_children(&field.element, ctx);
                        return format!("Empty({receiver}) {{\n{children}\n}}");
                    }
                    // A horizontal layout places its children in cells.
                    "HorizontalLayout" => {
                        let cells = self.render_layout_children(&field.element, ctx);
                        let call = format!("SlintHorizontalLayout({receiver}) {{\n{cells}\n}}");
                        return self.wrap_layout_semantics(&field.element, &receiver, call);
                    }
                    // A vertical layout places its children in cells.
                    "VerticalLayout" => {
                        let cells = self.render_layout_children(&field.element, ctx);
                        let call = format!("SlintVerticalLayout({receiver}) {{\n{cells}\n}}");
                        return self.wrap_layout_semantics(&field.element, &receiver, call);
                    }
                    // Any other builtin was refused by the checker; a listing run needs no second noise line here.
                    _ => return String::new(),
                }
            }
            // Globals and errors have no view.
            _ => return String::new(),
        }
    }

    // What: `render_list_view(receiver, delegate, ctx)` writes one ListView call with its keyed rows.
    // Why: the model stays one count and one key lookup, and each row gets remembered state by its item key.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // renderListView(receiver: string, delegate: ElementRc, ctx: ComponentCtx): string {
    //   return `SlintListViewElement(element = ${receiver}, count = list.size, key = { i -> list[i] }) { i -> ... }`;
    // }
    // ```
    fn render_list_view(
        &mut self,
        receiver: &str,
        delegate: &ElementRc,
        ctx: &ComponentCtx,
    ) -> String {
        // The row scope holds the delegate's item, index and child state.
        let Some(scope_index) = ctx.scope_for_repeater_element(delegate) else {
            self.current_location =
                crate::checking_what_can_be_written::location_of_element(&delegate.borrow());
            self.refuse("this `ListView` row can't be written as Compose yet".to_string());
            return String::new();
        };
        // Clone the scope data before any expression rendering borrows the context.
        let scope = &ctx.scopes[scope_index];
        let state_class = scope.state_class.clone();
        let view_name = scope.view_name.clone();
        let state_var = scope.state_var.clone();
        let outer_field = scope.outer_field.clone();
        let model_field = scope.model_field.clone();
        let index_field = scope.index_field.clone();
        // The row item's type decides a lazy-list key that Android can store in a Bundle.
        let item_type = scope.item_type.clone();
        // The delegate's model expression lives on the repeated element record.
        let model = {
            let borrowed = delegate.borrow();
            let repeated = borrowed
                .repeated
                .as_ref()
                .expect("a ListView delegate is a repeated element");
            repeated.model.clone()
        };
        // The lambda parameter and row locals are named after the scope so two lists never clash.
        let row_index = format!("rowIndex{scope_index}");
        let row_item = format!("rowItem{scope_index}");
        // The call to the row's own composable, placed when its root wrote a position or size.
        let row_view = format!("{view_name}({state_var})");
        let placed_row = if has_place_bindings(delegate) {
            format!(
                "SlintPlace({state_var}.x.value, {state_var}.y.value, {state_var}.width.value, {state_var}.height.value) {{\n{row_view}\n}}"
            )
        } else {
            row_view
        };
        // The row state remembers its first item and index, and updates a moved row's index outside compose.
        let item_parameter = names::pascal(&model_field);
        let index_parameter = names::pascal(&index_field);
        let row_body = |item_expr: &str| -> String {
            return format!(
                "val {row_item} = {item_expr}\nval {state_var} = remember {{ {state_class}({outer_field} = state, initial{item_parameter} = {row_item}, initial{index_parameter} = {row_index}) }}\nSideEffect {{\n    {state_var}.{index_field}.set({row_index})\n}}\n{placed_row}"
            );
        };
        // The model decides the count, the key and each row's item expression.
        match model_loop(&model) {
            Some(ModelLoop::Count(count_expression)) => {
                // A count model repeats its index and needs no list value.
                let count_value = self.ex(count_expression, ctx);
                let body = row_body(&row_index);
                return format!(
                    "SlintListViewElement(\n    element = {receiver},\n    count = maxOf(0f, ({count_value}).toFloat()).toInt(),\n    modifier = Modifier,\n    key = {{ {row_index} -> {row_index} }},\n    verticalScrollbarPolicy = {receiver}.verticalScrollbarPolicy.value,\n    horizontalScrollbarPolicy = {receiver}.horizontalScrollbarPolicy.value,\n) {{ {row_index} ->\n{body}\n}}"
                );
            }
            Some(ModelLoop::List(list_expression)) => {
                // One list snapshot serves the count, the keys and the rows so a shrinking model never indexes past its end.
                let list_value = self.ex(list_expression, ctx);
                let items_var = format!("rowList{scope_index}");
                let item_expr = format!("{items_var}[{row_index}]");
                let key_expr = list_key_expression(&item_expr, item_type.as_ref());
                let body = row_body(&item_expr);
                return format!(
                    "val {items_var} = {list_value}\nSlintListViewElement(\n    element = {receiver},\n    count = {items_var}.size,\n    modifier = Modifier,\n    key = {{ {row_index} -> {key_expr} }},\n    verticalScrollbarPolicy = {receiver}.verticalScrollbarPolicy.value,\n    horizontalScrollbarPolicy = {receiver}.horizontalScrollbarPolicy.value,\n) {{ {row_index} ->\n{body}\n}}"
                );
            }
            None => {
                // The checker refuses unsupported models before the writer runs; refuse again here.
                self.current_location =
                    crate::checking_what_can_be_written::location_of_element(&delegate.borrow());
                self.refuse("this `ListView` model can't be written as Compose yet".to_string());
                return String::new();
            }
        }
    }

    // What: `wrap_layout_semantics(element, receiver, call)` puts a layout's authored accessibility on its own node.
    // Why: a layout element's role, label and item count must be spoken above its children, not dropped with the layout.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // wrapLayoutSemantics(element: ElementRc, receiver: string, call: string): string {
    //   return hasAccessibilityBindings(element) ? `SlintSemantics(${receiver}) { ${call} }` : call;
    // }
    // ```
    fn wrap_layout_semantics(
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

    // What: `wrap_in_place(field_name, call)` wraps a view call in `SlintPlace` reading the state's bounds.
    // Why: Slint's x, y, width and height place an element inside its parent's box.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // wrapInPlace(statePath: string, call: string): string {
    //   return `SlintPlace(${statePath}.x.value, ${statePath}.y.value, ${statePath}.width.value, ${statePath}.height.value) { ${call} }`;
    // }
    // ```
    fn wrap_in_place(
        &self,
        field_name: &str,
        call: &str,
    ) -> String {
        // The state path is the root state or one child field on it.
        let state_path = if field_name.is_empty() {
            "state".to_string()
        } else {
            format!("state.{field_name}")
        };
        return format!(
            "SlintPlace({state_path}.x.value, {state_path}.y.value, {state_path}.width.value, {state_path}.height.value) {{\n{call}\n}}"
        );
    }

    // What: `render_layout_children(parent, ctx)` wraps each layout child in a `Cell`, applying its `visible` binding.
    // Why: a hidden cell keeps its place and spacing while drawing, touching and speaking nothing,
    // and an absent `if` cell contributes neither a place nor spacing.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // renderLayoutChildren(parent: ElementRc, ctx: ComponentCtx): string
    // ```
    fn render_layout_children(
        &mut self,
        parent: &ElementRc,
        ctx: &ComponentCtx,
    ) -> String {
        // Collect children before rendering.
        let children = parent.borrow().children.clone();
        let mut cells: Vec<String> = Vec::new();
        for child in children {
            // A nested scope renders its own conditional branch or keyed loop, already wrapped in a Cell.
            let child_ptr = element_ptr(&child);
            let nested =
                ctx.scopes[self.current_scope]
                    .nested
                    .iter()
                    .copied()
                    .find(|scope_index| {
                        return element_ptr(&ctx.scopes[*scope_index].owner_element) == child_ptr;
                    });
            if let Some(scope_index) = nested {
                let text = self.render_nested_scope(scope_index, ctx, true);
                if !text.is_empty() {
                    cells.push(text);
                }
                continue;
            }
            let field = ctx.scopes[self.current_scope]
                .by_ptr
                .get(&child_ptr)
                .and_then(|index| return ctx.scopes[self.current_scope].fields.get(*index))
                .cloned();
            let Some(found_field) = field else {
                continue;
            };
            // The child's view call inside the cell.
            let inner = self.render_item(&found_field, ctx, true);
            // A written visible binding passes the bound value to the cell.
            let cell = if visible_binding(&child).is_some() {
                format!(
                    "Cell(visible = state.{}.visible.value) {{\n{inner}\n}}",
                    found_field.field
                )
            } else {
                format!("Cell {{\n{inner}\n}}")
            };
            cells.push(cell);
        }
        return cells.join("\n");
    }
}

// What: `model_loop(expression)` classifies a `for` model expression as a count or a list.
// Why: a number source repeats rows while an array, model property or conditional list is walked as a Kotlin list.
//
// In TS you'd write (pseudocode):
// ```ts
// function modelLoop(expression: Expression): ModelLoop | undefined
// ```
fn model_loop(expression: &Expression) -> Option<ModelLoop<'_>> {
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

// What: `list_key_expression(item_expr, item_type)` spells a row key Android can store in a Bundle.
// Why: a LazyColumn key must be a Bundle value, so struct rows key by their value's hash and enum rows by name.
//
// In TS you'd write (pseudocode):
// ```ts
// function listKeyExpression(itemExpr: string, itemType: Type | undefined): string {
//   if (itemType is integer | float | string | bool) return itemExpr;
//   if (itemType is enumeration) return `${itemExpr}.toString()`;
//   if (itemType is struct) return `${itemExpr}.hashCode()`;
//   return `${itemExpr}?.hashCode() ?? 0`;
// }
// ```
fn list_key_expression(
    item_expr: &str,
    item_type: Option<&Type>,
) -> String {
    // Scalar items are Bundle values themselves; structs hash to an Int and enums name themselves.
    match item_type {
        Some(Type::Int32) | Some(Type::Float32) | Some(Type::String) | Some(Type::Bool) => {
            return item_expr.to_string();
        }
        Some(Type::Enumeration(_)) => return format!("{item_expr}.toString()"),
        Some(Type::Struct(_)) => return format!("{item_expr}.hashCode()"),
        _ => return format!("{item_expr}?.hashCode() ?: 0"),
    }
}

// What: `has_accessibility_bindings(element)` says whether an element writes any accessible property or action.
// Why: only a layout with written accessibility needs the SlintSemantics wrapper around its layout call.
//
// In TS you'd write (pseudocode):
// ```ts
// function hasAccessibilityBindings(element: ElementRc): boolean { return realBindings.some(([name, cell]) => name.startsWith('accessible-') && cell.borrow().from_source); }
// ```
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

// What: `has_place_bindings(element)` says whether an element writes x, y, width or height.
// Why: only an element with a written place is wrapped in SlintPlace; an unplaced text still draws.
//
// In TS you'd write (pseudocode):
// ```ts
// function hasPlaceBindings(element: ElementRc): boolean { return ['x','y','width','height'].some(n => sourceBinding(element, n)); }
// ```
fn has_place_bindings(element: &ElementRc) -> bool {
    // Inspect each binding name for a source-written place property.
    let borrowed = element.borrow();
    for (name, cell) in borrowed.real_bindings() {
        if matches!(name.as_str(), "x" | "y" | "width" | "height") && cell.borrow().from_source {
            return true;
        }
    }
    return false;
}

// What: `visible_binding(element)` returns the source-written `visible` expression when there is one.
// Why: a layout cell receives the child's visibility condition.
//
// In TS you'd write (pseudocode):
// ```ts
// function visibleBinding(element: ElementRc): Expression | undefined
// ```
fn visible_binding(element: &ElementRc) -> Option<Expression> {
    // Find the visible binding and clone its expression.
    let borrowed = element.borrow();
    let cell = borrowed
        .real_bindings()
        .find(|(name, _cell)| return name.as_str() == "visible")?;
    let binding = cell.1.borrow();
    if !binding.from_source {
        return None;
    }
    return Some(binding.expression.clone());
}
