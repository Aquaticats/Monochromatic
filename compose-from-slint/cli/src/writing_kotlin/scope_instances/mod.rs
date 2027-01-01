//! Emits repeated and conditional scope holders,
//! their sync methods and layout cell lambdas.
//!
//! What:
//! this top file writes scope text metrics,
//! composable sync calls and layout cell lambdas,
//! while `member_sync.rs` writes the holder fields and `syncSlintScopes` method of one state class.
//! Why:
//! layout size functions and composables must read the same row and conditional state objects.
//!
//! Files in this folder,
//! each using only files listed before it:
//!
//! - `member_sync.rs`
//! - `mod.rs`
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // index.ts
//! export * from './member_sync';
//! ```

/// What:
/// `mod member_sync;` declares the sibling file that writes one scope's holder fields and sync method.
/// Why:
/// a state class owns the row and conditional instances its layouts measure and its view draws.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // import './member_sync';
/// ```
mod member_sync;

/// What:
/// `use super::element::{ComponentCtx, ScopeKind};` imports the component scope table and scope kinds.
/// Why:
/// metrics setup and layout cell lambdas inspect scope fields and conditional scopes.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { ScopeKind, type ComponentCtx } from './element';
/// ```
use super::element::{
    ComponentCtx,
    ScopeKind,
    is_popup_window,
    is_tooltip,
};

/// What:
/// `use super::element_sizes_and_addresses::{cell_constraint_arguments, element_ptr, layout_cell};`
/// imports element cell and address helpers.
/// Why:
/// layout cell lambdas spell one cell with its constraints and match children by address.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { cellConstraintArguments, elementPtr, layoutCell } from './element_sizes_and_addresses';
/// ```
use super::element_sizes_and_addresses::{
    cell_constraint_arguments,
    element_ptr,
    layout_cell,
};

/// What:
/// `use super::element_layout_info_contribution::{element_contributes_layout_info, element_has_explicit_position};`
/// imports the layout-info contribution helpers.
/// Why:
/// layout children lambdas count only unplaced children that contribute layout info.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { elementContributesLayoutInfo, elementHasExplicitPosition } from './element_layout_info_contribution';
/// ```
use super::element_layout_info_contribution::{
    element_contributes_layout_info,
    element_has_explicit_position,
};

/// What:
/// `use super::writer_state::Writer;` imports the generation run's state record.
/// Why:
/// scope metrics and layout cell lambdas are methods on the shared writer state.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Writer } from './writer_state';
/// ```
use super::writer_state::Writer;

/// What:
/// `use i_slint_compiler::object_tree::ElementRc;` imports one element's shared compiler cell.
/// Why:
/// a layout cell lambda receives the layout's written children as element cells.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { ElementRc } from 'i-slint-compiler/object_tree';
/// ```
use i_slint_compiler::object_tree::ElementRc;

/// What:
/// `use std::fmt::Write;` brings `writeln!` for building scope lines in a String.
/// Why:
/// holder declarations and sync methods are written straight into the state class text.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // template literals
/// ```
use std::fmt::Write;

/// What:
/// `impl Writer` here writes scope text metrics setup and layout cell lambda bodies.
/// Why:
/// only a scope that draws text installs a measurer,
/// and layout cells list static children,
/// rows and conditionals in one order.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // methods on Writer emitting scope metrics and layout cells
/// ```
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
    pub(crate) fn scope_has_text(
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
    /// `emit_scope_composable_metrics_and_sync(ctx, scope_index, out, indent)` writes the top lines of a scope composable.
    /// Why:
    /// metrics reach every row state and the nested instances match their models before any binding or layout reads them.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// emitScopeComposableMetricsAndSync(ctx, scopeIndex, out, indent): void
    /// ```
    pub(crate) fn emit_scope_composable_metrics_and_sync(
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
    /// `layout_cells_lambda_body(ctx, scope_index, parent, children, slot_insertion)` builds the `.cells` lambda body.
    /// Why:
    /// a layout's pure info and its drawn cells must count static children,
    /// repeated rows and present conditionals
    /// in declaration order.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// layoutCellsLambdaBody(ctx, scopeIndex, children, slotInsertion): string
    /// ```
    pub(crate) fn layout_cells_lambda_body(
        &self,
        ctx: &ComponentCtx,
        scope_index: usize,
        parent: &ElementRc,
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
                    let cell = layout_cell(&local, &child_scope.owner_element, Some(parent));
                    statements.push(format!("val {local} = {field}"));
                    statements.push(format!(
                        "if ({local} != null) {{\n        add({cell})\n    }}"
                    ));
                } else {
                    let field = format!("{}Rows", child_scope.state_var);
                    // Reuse one cell per row and refresh its constraints, so a size read allocates no row cells.
                    let constraint_assignments: Vec<String> = cell_constraint_arguments(
                        "slintRow",
                        &child_scope.owner_element,
                        Some(parent),
                    )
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
            let cell = layout_cell(&field.field, &field.element, Some(parent));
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

    /// What:
    /// `layout_children_lambda_body(ctx, scopeIndex, parent, horizontal)` builds one child-budget supplier lambda body.
    /// Why:
    /// a non-layout element merges the unplaced children that contribute on one axis,
    /// including present
    /// conditionals and the row states of a repeated child,
    /// as Slint's layout info does.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// layoutChildrenLambdaBody(ctx, scopeIndex, parent, horizontal): string | undefined
    /// ```
    pub(crate) fn layout_children_lambda_body(
        &self,
        ctx: &ComponentCtx,
        scope_index: usize,
        parent: &ElementRc,
        horizontal: bool,
    ) -> Option<String> {
        // Children are read before the walk borrows anything else.
        let children = parent.borrow().children.clone();
        // Statements inside the buildList call, in declaration order.
        let mut statements: Vec<String> = Vec::new();
        // Whether any dynamic child starts a nested scope and needs the sync call first.
        let mut has_dynamic = false;
        for (child_index, child) in children.iter().enumerate() {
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
                // ListView delegates are drawn and sized by the lazy list, not as ordinary layout content.
                if child_scope.is_list_view_delegate {
                    continue;
                }
                let owner = &child_scope.owner_element;
                if is_popup_window(owner) || is_tooltip(owner) {
                    continue;
                }
                if element_has_explicit_position(owner) {
                    continue;
                }
                has_dynamic = true;
                if child_scope.kind == ScopeKind::Conditional {
                    let field = format!("{}State", child_scope.state_var);
                    let local = format!("slintLayoutChild{child_index}");
                    statements.push(format!(
                        "val {local} = {field}\nif ({local} != null) {{\n    add({local})\n}}"
                    ));
                } else {
                    let field = format!("{}Rows", child_scope.state_var);
                    statements.push(format!("addAll({field}.instances())"));
                }
                continue;
            }
            // A static child contributes through the field holding its state.
            let Some(index) = ctx.scopes[scope_index].by_ptr.get(&child_ptr) else {
                continue;
            };
            let Some(field) = ctx.scopes[scope_index].fields.get(*index) else {
                continue;
            };
            if field.field.is_empty() {
                continue;
            }
            if field.state_class == "TimerState"
                || field.state_class == "PopupWindowState"
                || is_popup_window(&field.element)
                || is_tooltip(&field.element)
            {
                continue;
            }
            if element_has_explicit_position(&field.element) {
                continue;
            }
            if !element_contributes_layout_info(&field.element, horizontal) {
                continue;
            }
            statements.push(format!("add({})", field.field));
        }
        if statements.is_empty() {
            return None;
        }
        // Build the lambda body with the sync call before the list when needed.
        let mut body = String::new();
        if has_dynamic {
            body.push_str("syncSlintScopes()\n    ");
        }
        body.push_str("buildList<ItemState> {\n");
        for statement in statements {
            // Each nested line of a generated statement carries the buildList indentation.
            let indented = statement.replace('\n', "\n        ");
            body.push_str("        ");
            body.push_str(&indented);
            body.push('\n');
        }
        body.push_str("    }");
        return Some(body);
    }
}
