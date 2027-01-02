//! Writes one scope state class's nested scope holder fields and its `syncSlintScopes` method.
//!
//! What:
//! `emit_scope_instance_members` declares one conditional or repeated holder per nested scope,
//! propagates text metrics and creates or updates row and conditional instances from their models.
//! Why:
//! layout size functions and composables must share the same instance objects across composition.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // method on Writer emitting holder fields and syncSlintScopes
//! ```

/// What:
/// `use super::super::element::{ComponentCtx, ScopeKind, is_popup_window};` imports the component scope table and kinds.
/// Why:
/// holder fields and metric propagation depend on scope kinds and skip popups.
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
/// `use super::super::tree::{ModelLoop, model_loop};` imports the model-shape classifier shared with the tree writer.
/// Why:
/// a count model syncs by number and a list model syncs by list values.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { ModelLoop, modelLoop } from '../tree';
/// ```
use super::super::tree::{
    ModelLoop,
    model_loop,
};

/// What:
/// `use super::super::names;` imports Kotlin name helpers.
/// Why:
/// row item and index constructor parameters use Kotlin PascalCase names.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as names from '../names';
/// ```
use super::super::names;

/// What:
/// `use super::super::writer_state::Writer;` imports the generation run's state record.
/// Why:
/// holder and sync emission are methods on the shared writer state.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Writer } from '../writer_state';
/// ```
use super::super::writer_state::Writer;

/// What:
/// `use std::fmt::Write;` brings `writeln!` for building sync method lines in a String.
/// Why:
/// holder declarations and sync methods are appended to the state class text.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // template literals
/// ```
use std::fmt::Write;

/// What:
/// `impl Writer` here writes one scope's nested instance holder fields and its sync method.
/// Why:
/// the layout solver and the drawn composable read the same conditional and row state objects.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // method on Writer emitting holder fields and syncSlintScopes
/// ```
impl Writer {
    /// What:
    /// `emit_scope_instance_members(ctx, scope_index, out, indent)` declares holders and writes sync and metrics methods.
    /// Why:
    /// a state class owns the row and conditional instances its layouts measure and its view draws.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// emitScopeInstanceMembers(ctx, scopeIndex, out, indent): void
    /// ```
    pub(crate) fn emit_scope_instance_members(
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
                    "{indent}            val created = SlintStateConstruction.building {{ {state_class}({outer_field} = this{interface_arguments}) }}"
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
                        "{indent}            val created = SlintStateConstruction.building {{ {state_class}({outer_field} = this{interface_arguments}, initial{item_parameter} = slintItem, initial{index_parameter} = slintIndex) }}"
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
                        "{indent}            val created = SlintStateConstruction.building {{ {state_class}({outer_field} = this{interface_arguments}, initial{item_parameter} = slintItem, initial{index_parameter} = slintIndex) }}"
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
}
