//! Writes one ListView call with a remembered row state per place in its model.
//!
//! What:
//! `render_list_view` writes `SlintListViewElement` with its count and row lambda,
//! a row state holding its first item and index,
//! and a row composable with its declaration-order focus path.
//! Why:
//! rows stay lazy and a shrinking model never indexes past its list end.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // method on Writer rendering a ListView call
//! ```

/// What:
/// `use super::super::writer_state::Writer;` imports the writer state whose expression renderer renders models and places.
/// Why:
/// a list model and row place expressions are rendered through the writer.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Writer } from '../mod';
/// ```
use super::super::writer_state::Writer;

/// What:
/// `use super::super::element::ComponentCtx;` imports the component scope table.
/// Why:
/// a delegate row finds its scope and row fields through the component context.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { ComponentCtx } from '../element';
/// ```
use super::super::element::ComponentCtx;

/// What:
/// `use super::super::names;` imports Kotlin name helpers.
/// Why:
/// row item and index constructor parameter names are PascalCase Kotlin names.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as names from '../names';
/// ```
use super::super::names;

/// What:
/// `use super::wrappers_and_models::{ModelLoop, has_place_bindings, model_loop, slint_place_size_arguments};`
/// imports model and place helpers.
/// Why:
/// a list row is placed only when it wrote a place and its count or list model decides the row body.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { hasPlaceBindings, modelLoop, slintPlaceSizeArguments, type ModelLoop } from './wrappers_and_models';
/// ```
use super::wrappers_and_models::{
    ModelLoop,
    has_place_bindings,
    model_loop,
    slint_place_size_arguments,
};

/// What:
/// `use i_slint_compiler::object_tree::ElementRc;` imports one element's shared compiler cell.
/// Why:
/// the ListView delegate child is passed as an element cell.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { ElementRc } from 'i-slint-compiler/object_tree';
/// ```
use i_slint_compiler::object_tree::ElementRc;

/// What:
/// `impl Writer` here writes a ListView's `SlintListViewElement` call with lazy remembered rows.
/// Why:
/// a million-row model stays a count while each visible place keeps its own remembered row state.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // method on Writer rendering a ListView call
/// ```
impl Writer {
    /// What:
    /// `render_list_view(receiver, delegate, ctx, element_path, delegate_index)` writes one ListView call with its rows.
    /// Why:
    /// the model stays one count,
    /// each row gets remembered state at its place in the model,
    /// and each row's
    /// declaration-order path keeps Tab order in the list.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// renderListView(receiver: string, delegate: ElementRc, ctx: ComponentCtx, elementPath: string, delegateIndex: number): string {
    ///   return `SlintListViewElement(element = ${receiver}, count = list.size) { i -> ... }`;
    /// }
    /// ```
    pub(crate) fn render_list_view(
        &mut self,
        receiver: &str,
        delegate: &ElementRc,
        ctx: &ComponentCtx,
        element_path: &str,
        delegate_index: usize,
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
        let row_path = format!("{element_path} + listOf({delegate_index}) + listOf({row_index})");
        let row_view = format!("{view_name}({state_var}, {row_path})");
        let placed_row = if has_place_bindings(delegate) {
            let (width, height, fill_arguments) = slint_place_size_arguments(&state_var, delegate);
            format!(
                "SlintPlace({state_var}.x.value, {state_var}.y.value, {width}, {height}{fill_arguments}) {{\n{row_view}\n}}"
            )
        } else {
            row_view
        };
        // The row state remembers its first item and index, and updates both at its place outside compose.
        let item_parameter = names::pascal(&model_field);
        let index_parameter = names::pascal(&index_field);
        let interface_arguments = self.app_interface_arguments("state.");
        let row_body = |item_expr: &str| -> String {
            return format!(
                "val {row_item} = {item_expr}\nval {state_var} = remember {{ {state_class}({outer_field} = state{interface_arguments}, initial{item_parameter} = {row_item}, initial{index_parameter} = {row_index}) }}\nSideEffect {{\n    {state_var}.{model_field}.set({row_item})\n    {state_var}.{index_field}.set({row_index})\n}}\n{placed_row}"
            );
        };
        // The model decides the count and each row's item expression.
        match model_loop(&model) {
            Some(ModelLoop::Count(count_expression)) => {
                // A count model repeats its index and needs no list value.
                let count_int = self.count_rows_expression(count_expression, ctx);
                let body = row_body(&row_index);
                return format!(
                    "SlintListViewElement(\n    element = {receiver},\n    count = {count_int},\n    modifier = Modifier.slintOpacity({receiver}),\n    verticalScrollbarPolicy = {receiver}.verticalScrollbarPolicy.value,\n    horizontalScrollbarPolicy = {receiver}.horizontalScrollbarPolicy.value,\n) {{ {row_index} ->\n{body}\n}}"
                );
            }
            Some(ModelLoop::List(list_expression)) => {
                // One list snapshot serves the count and the rows so a shrinking model never indexes past its end.
                let list_value = self.ex(list_expression, ctx);
                let items_var = format!("rowList{scope_index}");
                let item_expr = format!("{items_var}[{row_index}]");
                let body = row_body(&item_expr);
                return format!(
                    "val {items_var} = {list_value}\nSlintListViewElement(\n    element = {receiver},\n    count = {items_var}.size,\n    modifier = Modifier.slintOpacity({receiver}),\n    verticalScrollbarPolicy = {receiver}.verticalScrollbarPolicy.value,\n    horizontalScrollbarPolicy = {receiver}.horizontalScrollbarPolicy.value,\n) {{ {row_index} ->\n{body}\n}}"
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
}
