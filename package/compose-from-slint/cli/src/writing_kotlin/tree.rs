//! Renders one component's written element tree as Compose calls.
//!
//! What:
//! it writes each written child in declaration order,
//! wraps a placed element in `SlintPlace`,
//! wraps a layout cell in `Cell`,
//! writes an `if` element inside a Compose `if` with its own remembered state,
//! writes a `for` element as a loop with one remembered state per row place,
//! and calls the support view for each builtin or the generated composable for each user component.
//! Why:
//! declaration order is the reading and focus order,
//! an `if` element exists only while its condition is true,
//! and a row's state belongs to its place in the model while a changed row updates that place.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // methods on Writer emitting the component's composable body
//! ```

/// What:
/// `use super::element::{ComponentCtx, ElementField, ScopeKind, element_ptr};` imports the scope table types.
/// Why:
/// the tree walk needs the Kotlin field,
/// state class and owner scope of each written element.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { ComponentCtx, ElementField } from './element';
/// ```
use super::element::{
    ComponentCtx,
    ElementField,
    ScopeKind,
    is_popup_window,
    is_tooltip,
};

/// What:
/// `use super::{Writer, names};` imports the writer state and naming helpers.
/// Why:
/// composable and component names come from the written component id.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Writer, names } from './mod';
/// ```
use super::{
    Writer,
    cell_constraint_arguments,
    element_ptr,
    expressions::is_float_model_type,
    names,
};

/// What:
/// `use i_slint_compiler::element_type::ElementType;` imports the base-kind enum.
/// Why:
/// the call depends on whether an element is a builtin item or a user component.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { ElementType } from 'i-slint-compiler/element_type';
/// ```
use i_slint_compiler::element_type::ElementType;

/// What:
/// `use i_slint_compiler::expression_tree::Expression;` imports resolved expressions.
/// Why:
/// an `if` condition and a `for` model are expressions rendered in the enclosing scope.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { Expression } from 'i-slint-compiler/expression_tree';
/// ```
use i_slint_compiler::expression_tree::Expression;

/// What:
/// `use i_slint_compiler::langtype::Type;` imports Slint's resolved type enum.
/// Why:
/// the model expression's type says whether a `for` repeats a number or walks a list.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { Type } from 'i-slint-compiler/langtype';
/// ```
use i_slint_compiler::langtype::Type;

/// What:
/// `use i_slint_compiler::object_tree::ElementRc;` imports the shared element cell type.
/// Why:
/// children are walked by their compiler element records.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { ElementRc } from 'i-slint-compiler/object_tree';
/// ```
use i_slint_compiler::object_tree::ElementRc;

/// What:
/// `enum ModelLoop<'a>` says how one `for` model is turned into a Kotlin loop.
/// Why:
/// a count model is a number of rows while an array or untyped model is a Kotlin list.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type ModelLoop = { kind: 'count', expression: Expression } | { kind: 'list', expression: Expression };
/// ```
pub(super) enum ModelLoop<'a> {
    /// A number repeated this many times,
    /// each row holding its index.
    Count(&'a Expression),
    /// A list walked with its index and item.
    List(&'a Expression),
}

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
    pub(super) fn render_children(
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
                self.render_nested_scope(scope_index, ctx, false, &child_path)
            } else {
                let Some(field) = ctx.lookup(&child).cloned() else {
                    continue;
                };
                let mut rendered = self.render_item(&field, ctx, false, &child_path);
                // Slint centers a Text or Image with implicit size and no written place in its parent.
                if !rendered.is_empty()
                    && is_implicit_size_element(&child)
                    && !has_place_bindings(&child)
                    && let Some(owner_field) = parent_field.as_ref()
                {
                    let parent_width = if owner_field.is_root {
                        "state.assignedWidth".to_string()
                    } else {
                        format!("state.{}.width.value", owner_field.field)
                    };
                    let parent_height = if owner_field.is_root {
                        "state.assignedHeight".to_string()
                    } else {
                        format!("state.{}.height.value", owner_field.field)
                    };
                    let child_width = format!("state.{}.infoH().preferred", field.field);
                    let child_height =
                        format!("state.{}.infoV({child_width}).preferred", field.field);
                    rendered = format!(
                        "SlintPlace(\n    (({parent_width} - {child_width}) / 2f),\n    (({parent_height} - {child_height}) / 2f),\n    {child_width},\n    {child_height}\n) {{\n{rendered}\n}}"
                    );
                }
                rendered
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
    /// `render_nested_scope(scope_index, ctx, in_layout, scope_path)` writes the `if` or `for` that owns one scope.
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
    fn render_nested_scope(
        &mut self,
        scope_index: usize,
        ctx: &ComponentCtx,
        in_layout: bool,
        scope_path: &str,
    ) -> String {
        // The scope's own data, cloned before any writer call borrows the table.
        let scope = &ctx.scopes[scope_index];
        let owner = scope.owner_element.clone();
        let kind = scope.kind;
        let state_var = scope.state_var.clone();
        let view_name = scope.view_name.clone();
        let deferred = self.deferred_places;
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
                if deferred {
                    return format!(
                        "SlintPlaced({{ {state_var}.x.value }}, {{ {state_var}.y.value }}, {{ {state_var}.width.value }}, {{ {state_var}.height.value }}) {{\n{call}\n}}"
                    );
                }
                let (width, height) = slint_place_size_arguments(&state_var, &owner);
                return format!(
                    "SlintPlace({state_var}.x.value, {state_var}.y.value, {width}, {height}, widthPercent = {state_var}.widthPercent.value, heightPercent = {state_var}.heightPercent.value) {{\n{call}\n}}"
                );
            }
            return format!("{view_name}({state_var}, {view_path})");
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
    pub(super) fn render_item(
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
        // A layout places itself, a popup places itself and a timer draws nothing;
        // other placed elements get SlintPlace around them.
        let self_placing = matches!(
            base_type,
            ElementType::Builtin(ref builtin) if matches!(builtin.name.as_str(), "HorizontalLayout" | "VerticalLayout" | "FlexboxLayout" | "PopupWindow" | "Timer")
        );
        if !self_placing && has_place_bindings(&field.element) {
            return self.wrap_in_place(&field.element, &field.field, &call);
        }
        return call;
    }

    /// What:
    /// `render_view_call(field, ctx, element_path)` renders one element's view call without its place wrapper.
    /// Why:
    /// a scope view draws its root element itself,
    /// while its parent wraps the whole scope in Cell or SlintPlace,
    /// and its declaration-order path passes to focus scopes and child components.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// renderViewCall(field: ElementField, ctx: ComponentCtx, elementPath: string): string
    /// ```
    pub(super) fn render_view_call(
        &mut self,
        field: &ElementField,
        ctx: &ComponentCtx,
        element_path: &str,
    ) -> String {
        // The Kotlin receiver of this element's state, with `state.` inside a composable.
        let receiver = if field.field.is_empty() {
            "state".to_string()
        } else {
            format!("state.{}", field.field)
        };
        // The base type determines the call form.
        let base_type = field.element.borrow().base_type.clone();
        // A ListView element owns a `for` row delegate and is drawn by the list support.
        if let Some(delegate) =
            crate::checking_what_can_be_written::list_view_delegate(&field.element.borrow())
        {
            // The delegate child's index among the list element's children orders its rows in the focus path.
            let delegate_index = field
                .element
                .borrow()
                .children
                .iter()
                .position(|child| return element_ptr(child) == element_ptr(&delegate))
                .unwrap_or(0);
            return self.render_list_view(&receiver, &delegate, ctx, element_path, delegate_index);
        }
        // Build the element's own call, with children where the kind holds them.
        let call = match &base_type {
            // A user component instance calls its own generated composable, with its supplied children as content.
            ElementType::Component(component) => {
                // Slint's std-widget ScrollView is mapped to the support scroll view with its bars.
                if component.id == "ScrollView" {
                    let children = self.render_children(&field.element, ctx, element_path);
                    format!("SlintScrollViewElement({receiver}) {{\n{children}\n}}")
                } else if component.id == "AboutSlint" {
                    // Slint's AboutSlint draws an embedded logo on the desktop; Compose uses an empty placeholder for now.
                    let children = self.render_children(&field.element, ctx, element_path);
                    format!("Empty({receiver}) {{\n{children}\n}}")
                } else {
                    let compose_name = names::compose_name(&component.id);
                    let children = field.element.borrow().children.clone();
                    if children.is_empty() {
                        format!(
                            "SlintFocusOrderScope({element_path}) {{\n    {compose_name}({receiver})\n}}"
                        )
                    } else {
                        let accepted = crate::children_slots::accepted_default_slot(component);
                        match accepted {
                            Some(slot) => {
                                let body = if slot.in_layout {
                                    self.render_layout_children(&field.element, ctx, element_path)
                                } else {
                                    self.render_children(&field.element, ctx, element_path)
                                };
                                format!(
                                    "SlintFocusOrderScope({element_path}) {{\n    {compose_name}({receiver}) {{\n{body}\n}}\n}}"
                                )
                            }
                            None => {
                                self.current_location =
                                    crate::checking_what_can_be_written::location_of_element(
                                        &field.element.borrow(),
                                    );
                                self.refuse(format!(
                                    "children of `{}` can't be written as Compose yet",
                                    component.id
                                ));
                                format!(
                                    "SlintFocusOrderScope({element_path}) {{\n    {compose_name}({receiver})\n}}"
                                )
                            }
                        }
                    }
                }
            }
            // A builtin element calls its support view.
            ElementType::Builtin(builtin) => match builtin.name.as_str() {
                // A text draws its characters and keeps the written state.
                "Text" | "SimpleText" | "ComplexText" => format!("Text({receiver})"),
                // A styled text draws its AnnotatedString under its defaults.
                "StyledText" => format!("StyledText({receiver})"),
                // A rectangle draws its fill and holds its children.
                "Rectangle" | "BasicBorderRectangle" | "BorderRectangle" => {
                    let children = self.render_children(&field.element, ctx, element_path);
                    format!("Rectangle({receiver}) {{\n{children}\n}}")
                }
                // A touch area draws nothing and answers pointer, wheel, hover and press events.
                "TouchArea" => {
                    let children = self.render_children(&field.element, ctx, element_path);
                    format!("SlintTouchAreaElement({receiver}) {{\n{children}\n}}")
                }
                // A focus scope receives keys, walks Tab order and reports focus changes.
                "FocusScope" => {
                    let children = self.render_children(&field.element, ctx, element_path);
                    format!(
                        "SlintFocusScopeElement(state = {receiver}, orderPath = {element_path}) {{\n{children}\n}}"
                    )
                }
                // A picture draws its image.
                "Image" | "ImageItem" => format!("Image({receiver})"),
                // A text input draws the Compose text field support around its state.
                "TextInput" => format!("TextInput({receiver})"),
                // An empty placeholder holds its children.
                "Empty" => {
                    let children = self.render_children(&field.element, ctx, element_path);
                    format!("Empty({receiver}) {{\n{children}\n}}")
                }
                // A horizontal layout places its children in cells.
                "HorizontalLayout" => {
                    let cells = self.render_layout_children(&field.element, ctx, element_path);
                    let layout_call = format!("SlintHorizontalLayout({receiver}) {{\n{cells}\n}}");
                    self.wrap_layout_semantics(&field.element, &receiver, layout_call)
                }
                // A vertical layout places its children in cells.
                "VerticalLayout" => {
                    let cells = self.render_layout_children(&field.element, ctx, element_path);
                    let layout_call = format!("SlintVerticalLayout({receiver}) {{\n{cells}\n}}");
                    self.wrap_layout_semantics(&field.element, &receiver, layout_call)
                }
                // A Path draws its commands or child geometry inside its own state.
                "Path" => format!("Path({receiver})"),
                // A timer draws nothing and runs through its frame-clock effect.
                "Timer" => format!("TimerEffect({receiver})"),
                // A flexbox layout places its children in cells.
                "FlexboxLayout" => {
                    let cells = self.render_layout_children(&field.element, ctx, element_path);
                    format!("SlintFlexboxLayout({receiver}) {{\n{cells}\n}}")
                }
                // A Flickable holds scrolling content drawn by the scroll support.
                "Flickable" => {
                    let children = self.render_children(&field.element, ctx, element_path);
                    format!("SlintFlickableElement({receiver}) {{\n{children}\n}}")
                }
                // A popup draws through SlintPopupWindow with its content made only while open.
                "PopupWindow" => self.render_popup_window(field, ctx, element_path),
                // Any other builtin was refused by the checker; a listing run needs no second noise line here.
                _ => String::new(),
            },
            // Globals and errors have no view.
            _ => String::new(),
        };
        if call.is_empty() {
            return call;
        }
        // An element with an authored Tooltip is wrapped in the tooltip support with its lazy Tip content.
        return self.wrap_with_tooltips(&field.element, call, ctx, element_path);
    }

    /// What:
    /// `render_popup_window(field, ctx, element_path)` writes one PopupWindow as a SlintPopupWindow call.
    /// Why:
    /// the popup's open state lives in the owning scope,
    /// while its children are made only while it is open.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// renderPopupWindow(field: ElementField, ctx: ComponentCtx, elementPath: string): string
    /// ```
    fn render_popup_window(
        &mut self,
        field: &ElementField,
        ctx: &ComponentCtx,
        element_path: &str,
    ) -> String {
        // The popup element and its lazy content scope.
        let element = field.element.clone();
        let ptr = element_ptr(&element);
        let Some(content_scope_index) = ctx.popup_content_of.get(&ptr).copied() else {
            self.current_location =
                crate::checking_what_can_be_written::location_of_element(&element.borrow());
            self.refuse(
                "a `PopupWindow` without a content scope can't be written as Compose yet"
                    .to_string(),
            );
            return String::new();
        };
        let content_scope = &ctx.scopes[content_scope_index];
        let content_state_class = content_scope.state_class.clone();
        let content_view_name = content_scope.view_name.clone();
        let content_outer_field = content_scope.outer_field.clone();
        let content_interface_arguments = self.app_interface_arguments("state.");
        let content_var = format!("popupContent{content_scope_index}");
        // The Kotlin path to the popup's open state in the owning scope's composable.
        let Some((mut popup_path, _is_root)) = self.resolved_element_prefix(&element, ctx) else {
            self.current_location =
                crate::checking_what_can_be_written::location_of_element(&element.borrow());
            self.refuse(
                "a `PopupWindow` outside this component can't be written as Compose yet"
                    .to_string(),
            );
            return String::new();
        };
        if popup_path.ends_with('.') {
            popup_path.pop();
        }
        // Whether the source authored width or height; an unauthored axis follows the content size.
        let (has_width, has_height) = {
            let borrowed = element.borrow();
            let mut width_bound = false;
            let mut height_bound = false;
            for (name, cell) in borrowed.real_bindings() {
                if cell.borrow().from_source {
                    if name == "width" {
                        width_bound = true;
                    }
                    if name == "height" {
                        height_bound = true;
                    }
                }
            }
            (width_bound, height_bound)
        };
        let width_expression = if has_width {
            format!("if ({content_var} != null) {popup_path}.width.value else Float.NaN")
        } else {
            "Float.NaN".to_string()
        };
        let height_expression = if has_height {
            format!("if ({content_var} != null) {popup_path}.height.value else Float.NaN")
        } else {
            "Float.NaN".to_string()
        };
        return format!(
            "val {content_var} = remember({popup_path}.isOpen) {{ if ({popup_path}.isOpen) {content_state_class}({content_outer_field} = state{content_interface_arguments}) else null }}\nSlintPopupWindow(\n    state = {popup_path}.open,\n    x = if ({content_var} != null) {popup_path}.x.value else 0f,\n    y = if ({content_var} != null) {popup_path}.y.value else 0f,\n    windowWidth = LocalSlintContext.current.host.windowWidth,\n    windowHeight = LocalSlintContext.current.host.windowHeight,\n    width = {width_expression},\n    height = {height_expression},\n    closePolicy = {popup_path}.closePolicy.value,\n    insetLeft = LocalSlintContext.current.host.insetLeft,\n    insetRight = LocalSlintContext.current.host.insetRight,\n    insetTop = LocalSlintContext.current.host.insetTop,\n    insetBottom = LocalSlintContext.current.host.insetBottom,\n    foldTop = LocalSlintContext.current.host.foldTop,\n    foldBottom = LocalSlintContext.current.host.foldBottom,\n    foldLeft = LocalSlintContext.current.host.foldLeft,\n    foldRight = LocalSlintContext.current.host.foldRight,\n) {{\n    if ({content_var} != null) {{\n        {content_view_name}({content_var}, {element_path})\n    }}\n}}"
        );
    }

    /// What:
    /// `wrap_with_tooltips(element, call, ctx, element_path)` wraps one element's view with its authored Tooltip.
    /// Why:
    /// Slint's Tooltip is a child of the element it describes,
    /// not a layout child;
    /// its Tip is lazy content.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// wrapWithTooltips(element: ElementRc, call: string, ctx: ComponentCtx, elementPath: string): string
    /// ```
    fn wrap_with_tooltips(
        &mut self,
        element: &ElementRc,
        call: String,
        ctx: &ComponentCtx,
        element_path: &str,
    ) -> String {
        // Find the authored Tooltip children of this element.
        let tooltips: Vec<ElementRc> = element
            .borrow()
            .children
            .iter()
            .filter(|child| return is_tooltip(child))
            .cloned()
            .collect();
        if tooltips.is_empty() {
            return call;
        }
        if tooltips.len() > 1 {
            self.current_location =
                crate::checking_what_can_be_written::location_of_element(&element.borrow());
            self.refuse(
                "more than one `Tooltip` on one element can't be written as Compose yet"
                    .to_string(),
            );
            return call;
        }
        let tooltip = &tooltips[0];
        let ptr = element_ptr(tooltip);
        let Some(scope_index) = ctx.tooltip_content_of.get(&ptr).copied() else {
            return call;
        };
        let scope = &ctx.scopes[scope_index];
        let state_class = scope.state_class.clone();
        let view_name = scope.view_name.clone();
        let outer_field = scope.outer_field.clone();
        let interface_arguments = self.app_interface_arguments("state.");
        let state_var = format!("tooltipContent{scope_index}");
        // The tooltip's declaration-order segment below its owner's path.
        let tooltip_index = element
            .borrow()
            .children
            .iter()
            .position(|child| return element_ptr(child) == ptr)
            .unwrap_or(0);
        let tooltip_path = format!("{element_path} + listOf({tooltip_index})");
        // A conditional Tooltip carries its condition as the wrapper's enabled flag.
        let condition_model = {
            let borrowed = tooltip.borrow();
            borrowed
                .repeated
                .as_ref()
                .filter(|repeated| return repeated.is_conditional_element)
                .map(|repeated| return repeated.model.clone())
        };
        let enabled_line = match condition_model {
            Some(model) => {
                let condition = self.ex(&model, ctx);
                format!("    enabled = {condition},\n")
            }
            None => String::new(),
        };
        return format!(
            "SlintTooltip(\n    hasHover = LocalSlintContext.current.host.hasHover,\n    windowWidth = LocalSlintContext.current.host.windowWidth,\n    windowHeight = LocalSlintContext.current.host.windowHeight,\n{enabled_line}    tooltip = {{\n        val {state_var} = remember {{ {state_class}({outer_field} = state{interface_arguments}) }}\n        {view_name}({state_var}, {tooltip_path})\n    }},\n) {{\n{call}\n}}"
        );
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
    pub(super) fn render_content_children(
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
                self.render_nested_scope(nested_index, ctx, false, &child_path)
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
    fn render_list_view(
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
            let (width, height) = slint_place_size_arguments(&state_var, delegate);
            format!(
                "SlintPlace({state_var}.x.value, {state_var}.y.value, {width}, {height}) {{\n{row_view}\n}}"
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
                    "SlintListViewElement(\n    element = {receiver},\n    count = {count_int},\n    modifier = Modifier,\n    verticalScrollbarPolicy = {receiver}.verticalScrollbarPolicy.value,\n    horizontalScrollbarPolicy = {receiver}.horizontalScrollbarPolicy.value,\n) {{ {row_index} ->\n{body}\n}}"
                );
            }
            Some(ModelLoop::List(list_expression)) => {
                // One list snapshot serves the count and the rows so a shrinking model never indexes past its end.
                let list_value = self.ex(list_expression, ctx);
                let items_var = format!("rowList{scope_index}");
                let item_expr = format!("{items_var}[{row_index}]");
                let body = row_body(&item_expr);
                return format!(
                    "val {items_var} = {list_value}\nSlintListViewElement(\n    element = {receiver},\n    count = {items_var}.size,\n    modifier = Modifier,\n    verticalScrollbarPolicy = {receiver}.verticalScrollbarPolicy.value,\n    horizontalScrollbarPolicy = {receiver}.horizontalScrollbarPolicy.value,\n) {{ {row_index} ->\n{body}\n}}"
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

    /// What:
    /// `wrap_layout_semantics(element, receiver, call)` puts a layout's authored accessibility on its own node.
    /// Why:
    /// a layout element's role,
    /// label and item count must be spoken above its children,
    /// not dropped with the layout.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// wrapLayoutSemantics(element: ElementRc, receiver: string, call: string): string {
    ///   return hasAccessibilityBindings(element) ? `SlintSemantics(${receiver}) { ${call} }` : call;
    /// }
    /// ```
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

    /// What:
    /// `wrap_in_place(field_name, call)` wraps a view call in `SlintPlace` reading the state's bounds.
    /// Why:
    /// Slint's x,
    /// y,
    /// width and height place an element inside its parent's box.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// wrapInPlace(statePath: string, call: string): string {
    ///   return `SlintPlace(${statePath}.x.value, ${statePath}.y.value, ${statePath}.width.value, ${statePath}.height.value) { ${call} }`;
    /// }
    /// ```
    fn wrap_in_place(
        &self,
        element: &ElementRc,
        field_name: &str,
        call: &str,
    ) -> String {
        // The state path is the root state or one child field on it.
        let state_path = if field_name.is_empty() {
            "state".to_string()
        } else {
            format!("state.{field_name}")
        };
        if self.deferred_places {
            return format!(
                "SlintPlaced({{ {state_path}.x.value }}, {{ {state_path}.y.value }}, {{ {state_path}.width.value }}, {{ {state_path}.height.value }}) {{\n{call}\n}}"
            );
        }
        let (width, height) = slint_place_size_arguments(&state_path, element);
        return format!(
            "SlintPlace({state_path}.x.value, {state_path}.y.value, {width}, {height}, widthPercent = {state_path}.widthPercent.value, heightPercent = {state_path}.heightPercent.value) {{\n{call}\n}}"
        );
    }

    /// What:
    /// `render_layout_children(parent, ctx, focus_path)` wraps each layout child in a `Cell`,
    /// applying its `visible` binding.
    /// Why:
    /// a hidden cell keeps its place and spacing while drawing,
    /// touching and speaking nothing,
    /// an absent `if` cell contributes neither a place nor spacing,
    /// and each child keeps its declaration-order path.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// renderLayoutChildren(parent: ElementRc, ctx: ComponentCtx, focusPath: string): string
    /// ```
    pub(super) fn render_layout_children(
        &mut self,
        parent: &ElementRc,
        ctx: &ComponentCtx,
        focus_path: &str,
    ) -> String {
        // Collect children before rendering.
        let children = parent.borrow().children.clone();
        let mut cells: Vec<String> = Vec::new();
        // The slot position in this layout, when this layout is the component's @children parent.
        let slot_index = self
            .current_slot
            .as_ref()
            .filter(|slot| return slot.parent_ptr == element_ptr(parent))
            .map(|slot| return slot.insertion_index);
        for (child_index, child_element) in children.iter().enumerate() {
            // Supplied children become cells at the slot's written place among the layout's own cells.
            if slot_index == Some(child_index) {
                cells.push("content()".to_string());
            }
            let child = child_element.clone();
            // This child's declaration-order segment below the layout's path.
            let child_path = format!("{focus_path} + listOf({child_index})");
            // A nested scope renders its own conditional branch or loop, already wrapped in a Cell.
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
                let text = self.render_nested_scope(scope_index, ctx, true, &child_path);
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
            // A timer is not a layout cell; its effect sits in the layout's content without taking space.
            let child_base = child.borrow().base_type.clone();
            if matches!(child_base, ElementType::Builtin(ref builtin) if builtin.name == "Timer") {
                let effect = self.render_view_call(&found_field, ctx, &child_path);
                if !effect.is_empty() {
                    cells.push(effect);
                }
                continue;
            }
            // The child's view call inside the cell.
            let inner = self.render_item(&found_field, ctx, true, &child_path);
            // The cell carries its state's layout info, written visibility, order and constraints.
            let receiver = format!("state.{}", found_field.field);
            let constraints = cell_constraint_arguments(&receiver, &found_field.element);
            let cell = format!(
                "Cell(source = {receiver}, visible = {receiver}.visible.value, layoutOrder = {receiver}.layoutOrder.value, {constraints}) {{\n{inner}\n}}"
            );
            cells.push(cell);
        }
        // A slot at the end of the layout's children comes after them all.
        if slot_index == Some(children.len()) {
            cells.push("content()".to_string());
        }
        return cells.join("\n");
    }
}

/// What:
/// `count_rows_expression(expression, ctx)` spells a count model as a non-negative Int row count.
/// Why:
/// a Float count needs no Float conversion,
/// while an Int count does before the ceiling and Int cast.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function countRowsExpression(expression: Expression, ctx: ComponentCtx): string {
///   const value = this.ex(expression, ctx);
///   return isFloatType(expression.ty()) ? `maxOf(0f, ${value}).toInt()` : `maxOf(0f, (${value}).toFloat()).toInt()`;
/// }
/// ```
impl Writer {
    /// What:
    /// `count_rows_expression` builds the Kotlin row count for one number model.
    /// Why:
    /// both a ListView and a repeated scope count rows the same way.
    pub(super) fn count_rows_expression(
        &mut self,
        expression: &Expression,
        ctx: &ComponentCtx,
    ) -> String {
        // The rendered count value before the non-negative ceiling.
        let value = self.ex(expression, ctx);
        // A Float count is already a Float; an Int count converts before the ceiling.
        if is_float_model_type(&expression.ty()) {
            return format!("maxOf(0f, {value}).toInt()");
        }
        return format!("maxOf(0f, ({value}).toFloat()).toInt()");
    }
}

/// What:
/// `model_loop(expression)` classifies a `for` model expression as a count or a list.
/// Why:
/// a number source repeats rows while an array,
/// model property or conditional list is walked as a Kotlin list.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function modelLoop(expression: Expression): ModelLoop | undefined
/// ```
pub(super) fn model_loop(expression: &Expression) -> Option<ModelLoop<'_>> {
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

/// What:
/// `has_accessibility_bindings(element)` says whether an element writes any accessible property or action.
/// Why:
/// only a layout with written accessibility needs the SlintSemantics wrapper around its layout call.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function hasAccessibilityBindings(element: ElementRc): boolean { return realBindings.some(([name, cell]) => name.startsWith('accessible-') && cell.borrow().from_source); }
/// ```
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

/// What:
/// `has_place_bindings(element)` says whether an element writes x,
/// y,
/// width or height.
/// Why:
/// only an element with a written place is wrapped in SlintPlace;
/// an unplaced text still draws.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function hasPlaceBindings(element: ElementRc): boolean { return ['x','y','width','height'].some(n => sourceBinding(element, n)); }
/// ```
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

/// What:
/// `element_has_length_binding(element, property)` says whether an element or an inherited component root writes a length binding.
/// Why:
/// only a written length fixes a placed element's size;
/// an unset or percent axis still fills the parent.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function elementHasLengthBinding(element: ElementRc, property: string): boolean { ... }
/// ```
fn element_has_length_binding(
    element: &ElementRc,
    property: &str,
) -> bool {
    // Walk the element and its component base roots for a source binding on the axis.
    let mut current = element.clone();
    loop {
        let borrowed = current.borrow();
        for (name, cell) in borrowed.real_bindings() {
            if name.as_str() == property {
                let binding = cell.borrow();
                if binding.from_source {
                    return true;
                }
            }
        }
        let base = borrowed.base_type.clone();
        drop(borrowed);
        // A component instance inherits its root element's written size.
        match base {
            ElementType::Component(component) => {
                current = component.root_element.clone();
            }
            _ => return false,
        }
    }
}

/// What:
/// `slint_place_size_arguments(state_path, element)` spells the width and height arguments of SlintPlace.
/// Why:
/// a written zero length must draw at zero,
/// while an unset or percent axis must still fill the parent.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function placeSizeArgs(statePath: string, element: ElementRc): [string, string] { ... }
/// ```
fn slint_place_size_arguments(
    state_path: &str,
    element: &ElementRc,
) -> (String, String) {
    // A written fixed length reads the element's Prop; an unset or percent axis passes NaN.
    let width = if element_has_length_binding(element, "width") {
        format!("{state_path}.width.value")
    } else {
        "Float.NaN".to_string()
    };
    let height = if element_has_length_binding(element, "height") {
        format!("{state_path}.height.value")
    } else {
        "Float.NaN".to_string()
    };
    return (width, height);
}

/// What:
/// `is_implicit_size_element(element)` says whether an element sizes itself from its content.
/// Why:
/// Slint centers an unplaced text or picture with implicit size in its parent.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function isImplicitSizeElement(element: ElementRc): boolean { return ['Text', 'SimpleText', 'ComplexText', 'Image', 'ImageItem'].includes(element.baseType); }
/// ```
fn is_implicit_size_element(element: &ElementRc) -> bool {
    // Inspect the element's base kind for an implicit-size builtin.
    let borrowed = element.borrow();
    return matches!(
        &borrowed.base_type,
        ElementType::Builtin(builtin)
            if matches!(
                builtin.name.as_str(),
                "Text" | "SimpleText" | "ComplexText" | "Image" | "ImageItem"
            )
    );
}
