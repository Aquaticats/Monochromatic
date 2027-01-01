//! Keeps the generated state objects of `if` and `for` scopes across composition and size reads.
//!
//! What:
//! each scope state class gets the holder fields and `syncSlintScopes` method for its nested `if` and `for`
//! elements,
//! and each composable calls that method before it draws or reads a layout size.
//! Why:
//! a layout's pure size functions and its composable cells must see the same row states,
//! a repeated row must keep its state at its place when the model changes,
//! and a list view's million-row delegate must still be built lazily by the list runtime.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // methods on Writer emitting scope holders, sync methods and layout cell lists
//! ```

/// What:
/// `use super::element::{ComponentCtx, ScopeKind, is_popup_window};` imports the component's scope table and scope kinds.
/// Why:
/// holder fields and sync methods are emitted per scope,
/// with one shape for `for` and one for `if`,
/// while a popup state is not an item state and carries no child metrics field.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { ComponentCtx, ScopeKind, isPopupWindow } from './element';
/// ```
use super::element::{
    ComponentCtx,
    ScopeKind,
    is_popup_window,
};

/// What:
/// `use super::tree::{ModelLoop, model_loop};` imports the model-shape classifier shared with the tree writer.
/// Why:
/// the sync method walks a count model by count and a list model by its list,
/// as the view loop does.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { ModelLoop, modelLoop } from './tree';
/// ```
use super::tree::{
    ModelLoop,
    model_loop,
};

/// What:
/// `use super::{Writer, cell_constraint_arguments, element_ptr, layout_cell, names};` imports writer helpers.
/// Why:
/// the generated cells and row state constructors use the same constraints and field names as the view tree.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Writer, cellConstraintArguments, elementPtr, layoutCell, names } from './mod';
/// ```
use super::{
    Writer,
    cell_constraint_arguments,
    element_ptr,
    layout_cell,
    names,
};

/// What:
/// `use i_slint_compiler::object_tree::ElementRc;` imports the compiler's shared element cell.
/// Why:
/// a layout's children are walked by their compiler element records.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { ElementRc } from 'i-slint-compiler/object_tree';
/// ```
use i_slint_compiler::object_tree::ElementRc;

/// What:
/// `use std::fmt::Write;` brings `writeln!` for appending generated Kotlin lines.
/// Why:
/// holder declarations and sync methods are written straight into the state class text.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // template literals
/// ```
use std::fmt::Write;

impl Writer {
    /// What:
    /// `scope_has_text(ctx, scope_index)` says whether a scope or a nested scope below it draws text.
    /// Why:
    /// only that composable needs a text measurer installed on its state and row states.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// scopeHasText(ctx: ComponentCtx, scopeIndex: number): boolean
    /// ```
    pub(super) fn scope_has_text(
        &self,
        ctx: &ComponentCtx,
        scope_index: usize,
    ) -> bool {
        // A text, styled text or text input state field in this scope needs metrics.
        let direct = ctx.scopes[scope_index].fields.iter().any(|field| {
            return matches!(
                field.state_class.as_str(),
                "TextState" | "StyledTextState" | "TextInputState"
            );
        });
        if direct {
            return true;
        }
        // A nested scope below this one may hold the text.
        for nested in &ctx.scopes[scope_index].nested {
            if self.scope_has_text(ctx, *nested) {
                return true;
            }
        }
        return false;
    }

    /// What:
    /// `emit_scope_instance_members(ctx, scope_index, out, indent)` declares holders and writes sync and metrics methods.
    /// Why:
    /// a state class owns the row and conditional instances its layouts measure and its view draws.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// emitScopeInstanceMembers(ctx, scopeIndex, out, indent): void
    /// ```
    pub(super) fn emit_scope_instance_members(
        &mut self,
        ctx: &ComponentCtx,
        scope_index: usize,
        out: &mut String,
        indent: &str,
    ) {
        // Save the writer context because rendering model expressions reads the owning scope.
        let old_scope = self.current_scope;
        let old_in_composable = self.in_composable;
        self.current_scope = scope_index;
        self.in_composable = false;
        // The nested scopes that own instances, with ListView delegates left to the lazy list runtime.
        let nested: Vec<usize> = ctx.scopes[scope_index]
            .nested
            .iter()
            .copied()
            .filter(|index| return !ctx.scopes[*index].is_list_view_delegate)
            .collect();
        // Holder field names by nested scope index.
        let mut holder_fields: Vec<(usize, String)> = Vec::new();
        // Declare one holder field for each nested scope.
        for nested_index in &nested {
            let scope = &ctx.scopes[*nested_index];
            let state_class = scope.state_class.clone();
            if scope.kind == ScopeKind::Conditional {
                let field = format!("{}State", scope.state_var);
                writeln!(out, "{indent}var {field}: {state_class}? = null")
                    .expect("writing into a String cannot fail");
                holder_fields.push((*nested_index, field));
            } else {
                let field = format!("{}Rows", scope.state_var);
                writeln!(
                    out,
                    "{indent}val {field} = SlintRepeatedRows<{state_class}>()"
                )
                .expect("writing into a String cannot fail");
                holder_fields.push((*nested_index, field));
            }
        }
        // Propagate the composition's text metrics to this state's fields and existing nested instances.
        writeln!(
            out,
            "{indent}override fun applyTextMetrics(slintMetrics: SlintTextMetrics) {{"
        )
        .expect("writing into a String cannot fail");
        writeln!(
            out,
            "{indent}    val changed = slintTextMetrics !== slintMetrics"
        )
        .expect("writing into a String cannot fail");
        writeln!(out, "{indent}    super.applyTextMetrics(slintMetrics)")
            .expect("writing into a String cannot fail");
        writeln!(out, "{indent}    if (!changed) return")
            .expect("writing into a String cannot fail");
        // Every child field below the root receives the metrics, including nested component states.
        for field in ctx.scopes[scope_index].fields.iter().skip(1) {
            // A PopupWindowState is not an item state and its content scope gets its own metrics when open.
            if is_popup_window(&field.element) {
                continue;
            }
            writeln!(
                out,
                "{indent}    {}.applyTextMetrics(slintMetrics)",
                field.field
            )
            .expect("writing into a String cannot fail");
        }
        // Existing row states and conditional states below this scope also receive the metrics.
        for (nested_index, field) in &holder_fields {
            if ctx.scopes[*nested_index].kind == ScopeKind::Conditional {
                writeln!(out, "{indent}    {field}?.applyTextMetrics(slintMetrics)")
                    .expect("writing into a String cannot fail");
            } else {
                writeln!(
                    out,
                    "{indent}    for (slintRow in {field}.instances()) {{ slintRow.applyTextMetrics(slintMetrics) }}"
                )
                .expect("writing into a String cannot fail");
            }
        }
        writeln!(out, "{indent}}}").expect("writing into a String cannot fail");
        // Bring the nested instances in line with their current models.
        writeln!(out, "{indent}override fun syncSlintScopes() {{")
            .expect("writing into a String cannot fail");
        writeln!(out, "{indent}    super.syncSlintScopes()")
            .expect("writing into a String cannot fail");
        for (nested_index, field) in &holder_fields {
            let scope = &ctx.scopes[*nested_index];
            let owner = scope.owner_element.clone();
            let state_class = scope.state_class.clone();
            let outer_field = scope.outer_field.clone();
            let model_field = scope.model_field.clone();
            let index_field = scope.index_field.clone();
            // The app-drawn interface arguments each nested state constructor takes by name.
            let interface_arguments = self.app_interface_arguments("");
            // Read the condition or model expression from the repeated element record.
            let repeated = owner
                .borrow()
                .repeated
                .as_ref()
                .expect("a nested scope belongs to a repeated element")
                .clone();
            // A conditional scope exists only while its condition is true.
            if scope.kind == ScopeKind::Conditional {
                let condition = self.ex(&repeated.model, ctx);
                writeln!(out, "{indent}    if ({condition}) {{")
                    .expect("writing into a String cannot fail");
                writeln!(out, "{indent}        if ({field} == null) {{")
                    .expect("writing into a String cannot fail");
                writeln!(
                    out,
                    "{indent}            val created = {state_class}({outer_field} = this{interface_arguments})"
                )
                .expect("writing into a String cannot fail");
                writeln!(
                    out,
                    "{indent}            slintTextMetrics?.let {{ created.applyTextMetrics(it) }}"
                )
                .expect("writing into a String cannot fail");
                writeln!(out, "{indent}            {field} = created")
                    .expect("writing into a String cannot fail");
                writeln!(out, "{indent}        }}").expect("writing into a String cannot fail");
                writeln!(out, "{indent}    }} else {{").expect("writing into a String cannot fail");
                writeln!(out, "{indent}        {field} = null")
                    .expect("writing into a String cannot fail");
                writeln!(out, "{indent}    }}").expect("writing into a String cannot fail");
                continue;
            }
            // The item and index constructor parameter names of a repeated row.
            let item_parameter = names::pascal(&model_field);
            let index_parameter = names::pascal(&index_field);
            // A repeated scope builds one state per model row and updates changed places.
            match model_loop(&repeated.model) {
                Some(ModelLoop::Count(count_expression)) => {
                    let count_value = self.count_rows_expression(count_expression, ctx);
                    let count_var = format!("slintCount{nested_index}");
                    writeln!(out, "{indent}    val {count_var} = {count_value}")
                        .expect("writing into a String cannot fail");
                    writeln!(out, "{indent}    {field}.syncCount({count_var},")
                        .expect("writing into a String cannot fail");
                    writeln!(out, "{indent}        create = {{ slintItem, slintIndex ->")
                        .expect("writing into a String cannot fail");
                    writeln!(
                        out,
                        "{indent}            val created = {state_class}({outer_field} = this{interface_arguments}, initial{item_parameter} = slintItem, initial{index_parameter} = slintIndex)"
                    )
                    .expect("writing into a String cannot fail");
                    writeln!(
                        out,
                        "{indent}            slintTextMetrics?.let {{ created.applyTextMetrics(it) }}"
                    )
                    .expect("writing into a String cannot fail");
                    writeln!(out, "{indent}            created")
                        .expect("writing into a String cannot fail");
                    writeln!(out, "{indent}        }},")
                        .expect("writing into a String cannot fail");
                    writeln!(
                        out,
                        "{indent}        update = {{ slintRow, slintItem, slintIndex ->"
                    )
                    .expect("writing into a String cannot fail");
                    writeln!(
                        out,
                        "{indent}            slintRow.{model_field}.set(slintItem)"
                    )
                    .expect("writing into a String cannot fail");
                    writeln!(
                        out,
                        "{indent}            slintRow.{index_field}.set(slintIndex)"
                    )
                    .expect("writing into a String cannot fail");
                    writeln!(out, "{indent}        }},")
                        .expect("writing into a String cannot fail");
                    writeln!(out, "{indent}    )").expect("writing into a String cannot fail");
                }
                Some(ModelLoop::List(list_expression)) => {
                    let list_value = self.ex(list_expression, ctx);
                    let model_var = format!("slintModel{nested_index}");
                    writeln!(out, "{indent}    val {model_var} = {list_value}")
                        .expect("writing into a String cannot fail");
                    writeln!(out, "{indent}    {field}.syncList({model_var},")
                        .expect("writing into a String cannot fail");
                    writeln!(out, "{indent}        create = {{ slintItem, slintIndex ->")
                        .expect("writing into a String cannot fail");
                    writeln!(
                        out,
                        "{indent}            val created = {state_class}({outer_field} = this{interface_arguments}, initial{item_parameter} = slintItem, initial{index_parameter} = slintIndex)"
                    )
                    .expect("writing into a String cannot fail");
                    writeln!(
                        out,
                        "{indent}            slintTextMetrics?.let {{ created.applyTextMetrics(it) }}"
                    )
                    .expect("writing into a String cannot fail");
                    writeln!(out, "{indent}            created")
                        .expect("writing into a String cannot fail");
                    writeln!(out, "{indent}        }},")
                        .expect("writing into a String cannot fail");
                    writeln!(
                        out,
                        "{indent}        update = {{ slintRow, slintItem, slintIndex ->"
                    )
                    .expect("writing into a String cannot fail");
                    writeln!(
                        out,
                        "{indent}            slintRow.{model_field}.set(slintItem)"
                    )
                    .expect("writing into a String cannot fail");
                    writeln!(
                        out,
                        "{indent}            slintRow.{index_field}.set(slintIndex)"
                    )
                    .expect("writing into a String cannot fail");
                    writeln!(out, "{indent}        }},")
                        .expect("writing into a String cannot fail");
                    writeln!(out, "{indent}    )").expect("writing into a String cannot fail");
                }
                None => {
                    // The checker refuses unsupported models before the writer runs.
                    self.current_location =
                        crate::checking_what_can_be_written::location_of_element(&owner.borrow());
                    self.refuse("this `for` model can't be written as Compose yet".to_string());
                }
            }
        }
        writeln!(out, "{indent}}}").expect("writing into a String cannot fail");
        // Restore the writer context.
        self.current_scope = old_scope;
        self.in_composable = old_in_composable;
    }

    /// What:
    /// `emit_scope_composable_metrics_and_sync(ctx, scope_index, out, indent)` writes the top lines of a scope composable.
    /// Why:
    /// metrics reach every row state and the nested instances match their models before any binding or layout reads them.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// emitScopeComposableMetricsAndSync(ctx, scopeIndex, out, indent): void
    /// ```
    pub(super) fn emit_scope_composable_metrics_and_sync(
        &mut self,
        ctx: &ComponentCtx,
        scope_index: usize,
        out: &mut String,
        indent: &str,
    ) {
        // Install the text measurer when this scope or one below it draws text.
        if self.scope_has_text(ctx, scope_index) {
            writeln!(out, "{indent}val metrics = rememberSlintTextMetrics()")
                .expect("writing into a String cannot fail");
            writeln!(out, "{indent}state.applyTextMetrics(metrics)")
                .expect("writing into a String cannot fail");
            // Keep the direct text field assignments the text field and room tests look for.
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
            for target in text_fields {
                writeln!(out, "{indent}{target}.metrics = metrics")
                    .expect("writing into a String cannot fail");
            }
        }
        // Bring every nested `if` and `for` instance in line with its model before the tree reads it.
        writeln!(out, "{indent}state.syncSlintScopes()")
            .expect("writing into a String cannot fail");
    }

    /// What:
    /// `layout_cells_lambda_body(ctx, scope_index, children, slot_insertion)` builds the `.cells` lambda body.
    /// Why:
    /// a layout's pure info and its drawn cells must count static children,
    /// repeated rows and present conditionals
    /// in declaration order.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// layoutCellsLambdaBody(ctx, scopeIndex, children, slotInsertion): string
    /// ```
    pub(super) fn layout_cells_lambda_body(
        &self,
        ctx: &ComponentCtx,
        scope_index: usize,
        children: &[ElementRc],
        slot_insertion: Option<usize>,
    ) -> String {
        // Statements inside the buildList call, in declaration order.
        let mut statements: Vec<String> = Vec::new();
        // Whether any dynamic child starts a nested scope and needs the sync call first.
        let mut has_dynamic = false;
        // Walk each child and the slot position at the end in order.
        for (child_index, child) in children.iter().enumerate() {
            if slot_insertion == Some(child_index) {
                statements.push("addAll(slintContentCells())".to_string());
            }
            let child_ptr = element_ptr(child);
            let nested_scope = ctx.scopes[scope_index]
                .nested
                .iter()
                .copied()
                .find(|nested| {
                    return element_ptr(&ctx.scopes[*nested].owner_element) == child_ptr;
                });
            if let Some(nested_index) = nested_scope {
                let child_scope = &ctx.scopes[nested_index];
                // ListView delegates are drawn by the lazy list, not as ordinary layout content.
                if child_scope.is_list_view_delegate {
                    continue;
                }
                has_dynamic = true;
                if child_scope.kind == ScopeKind::Conditional {
                    let field = format!("{}State", child_scope.state_var);
                    let local = format!("slintConditional{child_index}");
                    let cell = layout_cell(&local, &child_scope.owner_element);
                    statements.push(format!("val {local} = {field}"));
                    statements.push(format!(
                        "if ({local} != null) {{\n        add({cell})\n    }}"
                    ));
                } else {
                    let field = format!("{}Rows", child_scope.state_var);
                    // Reuse one cell per row and refresh its constraints, so a size read allocates no row cells.
                    let constraint_assignments: Vec<String> =
                        cell_constraint_arguments("slintRow", &child_scope.owner_element)
                            .split(", ")
                            .map(|part| return format!("slintRowCell.{part}"))
                            .collect();
                    statements.push(format!(
                        "addAll({field}.cells(\n        create = {{ slintRow -> SlintBoxCell(source = slintRow) }},\n        update = {{ slintRowCell, slintRow ->\n            {}\n        }},\n    ))",
                        constraint_assignments.join("\n            ")
                    ));
                }
                continue;
            }
            // A static child becomes one cell when this scope owns its field.
            let Some(index) = ctx.scopes[scope_index].by_ptr.get(&child_ptr) else {
                continue;
            };
            let Some(field) = ctx.scopes[scope_index].fields.get(*index) else {
                continue;
            };
            if field.field.is_empty() {
                continue;
            }
            let cell = layout_cell(&field.field, &field.element);
            statements.push(format!("add({cell})"));
        }
        // A slot at the end of the children comes after them all.
        if slot_insertion == Some(children.len()) {
            statements.push("addAll(slintContentCells())".to_string());
        }
        // Build the lambda body with the sync call before the list when needed.
        let mut body = String::new();
        if has_dynamic {
            body.push_str("syncSlintScopes()\n    ");
        }
        body.push_str("buildList {\n");
        for statement in statements {
            // Each nested line of a generated statement carries the buildList indentation.
            let indented = statement.replace('\n', "\n        ");
            body.push_str("        ");
            body.push_str(&indented);
            body.push('\n');
        }
        body.push_str("    }");
        return body;
    }
}
