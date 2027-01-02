//! Writes one component's or global's Kotlin state class and composable.
//!
//! What:
//! this top file emits the global object and component class and composable,
//! `support.rs` names callback fields and finds focus scopes,
//! `path_elements.rs` writes a Path's child command list,
//! `layout_cells_and_counted_children.rs` writes layout cell and counted-child callbacks,
//! `fields_and_bindings.rs` declares fields and installs bindings,
//! `runtime_attachments.rs` attaches list and scroll runtimes,
//! `popup_content.rs` installs popup bindings and init when it opens,
//! and `scopes.rs` writes nested scope classes and views.
//! Why:
//! fields,
//! bindings,
//! elements and the tree stay together per component.
//!
//! Files in this folder,
//! each using only files listed before it:
//!
//! - `support.rs`
//! - `path_elements.rs`
//! - `runtime_attachments.rs`
//! - `popup_content.rs`
//! - `layout_cells_and_counted_children.rs`
//! - `fields_and_bindings.rs`
//! - `scopes.rs`
//! - `app_drawn.rs`
//! - `mod.rs`
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // index.ts
//! export * from './support';
//! export * from './path_elements';
//! export * from './runtime_attachments';
//! export * from './popup_content';
//! export * from './fields_and_bindings';
//! export * from './scopes';
//! ```

/// What:
/// `mod support;` declares the sibling file with callback field names and the focus scope walk.
/// Why:
/// the scope writers and binding writers need the same callback field names and focus host decision.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // import './support';
/// ```
mod support;

/// What:
/// `mod path_elements;` declares the sibling file that writes a Path's child commands as a list.
/// Why:
/// MoveTo,
/// LineTo,
/// ArcTo,
/// CubicTo and Close bind into a Path's elements Prop.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // import './path_elements';
/// ```
mod path_elements;

/// What:
/// `mod runtime_attachments;` declares the sibling file that attaches list and scroll runtimes.
/// Why:
/// a ListView,
/// Flickable or ScrollView needs its live state before any binding reads it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // import './runtime_attachments';
/// ```
mod runtime_attachments;

/// What:
/// `mod popup_content;` declares the sibling file that installs popup bindings and init when it opens.
/// Why:
/// a popup's place,
/// size,
/// close policy and init run with its content scope.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // import './popup_content';
/// ```
mod popup_content;

/// What:
/// `mod layout_cells_and_counted_children;` declares the sibling file that writes layout cell
/// and counted-child callbacks.
/// Why:
/// a layout's cells,
/// a component slot's content cells,
/// and a non-layout element's counted children are installed beside the bindings.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // import './layout_cells_and_counted_children';
/// ```
mod layout_cells_and_counted_children;

/// What:
/// `mod states_that_record_their_window_place;` declares the sibling file that marks those states.
/// Why:
/// only an element whose `absolute-position` is read or watched records it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // import './states_that_record_their_window_place';
/// ```
mod states_that_record_their_window_place;

/// What:
/// `mod declared_fields;` declares the sibling file that writes one field per declared property and callback.
/// Why:
/// every binding is installed on a field that stands already.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // import './declared_fields';
/// ```
mod declared_fields;

/// What:
/// `mod fields_and_bindings;` declares the sibling file that installs the bindings on those fields.
/// Why:
/// each written binding becomes a Prop call or a handler.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // import './fields_and_bindings';
/// ```
mod fields_and_bindings;

/// What:
/// `mod scopes;` declares the sibling file that writes nested scope state classes and views.
/// Why:
/// an `if` or `for` element owns its state and view separately from the component that uses it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // import './scopes';
/// ```
mod scopes;

/// What:
/// `mod app_drawn;` declares the sibling file that writes an app-drawn component's state and wrapper.
/// Why:
/// the app draws such a component's body while the generator keeps its public state and root around it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // import './app_drawn';
/// ```
mod app_drawn;

/// What:
/// `pub(crate) use self::support::{component_reaches_focus_scope, drawing_only_component, DrawingOnly};` exposes the
/// component focus scope walk and the drawing-only classification.
/// Why:
/// a component opens a shared focus host only when its tree reaches a focus scope,
/// and a parent skips composing a
/// drawing-only component while it shows nothing.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export { componentReachesFocusScope, drawingOnlyComponent, DrawingOnly } from './support';
/// ```
pub(crate) use self::support::{
    DrawingOnly,
    component_reaches_focus_scope,
    drawing_only_component,
};

/// What:
/// `use super::names;` imports Kotlin name helpers.
/// Why:
/// global objects,
/// state classes and composables take their Kotlin names from written component ids.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as names from '../names';
/// ```
use super::names;

/// What:
/// `use super::writer_state::Writer;` imports the writer state whose binding and tree writers fill the component.
/// Why:
/// component methods render bindings,
/// fields and views through the writer's shared methods.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Writer } from '../mod';
/// ```
use super::writer_state::Writer;

/// What:
/// `use super::element::ComponentCtx;` imports the component scope table.
/// Why:
/// each global or component builds its scope table before writing its state class.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { ComponentCtx } from '../element';
/// ```
use super::element::ComponentCtx;

/// What:
/// `use super::element_layout_place_reads::absolute_position_reader_elements;` imports the place-reader scan.
/// Why:
/// only elements whose written code reads or watches `absolute-position` record their place.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { absolutePositionReaderElements } from './element_layout_place_reads';
/// ```
use super::element_layout_place_reads::absolute_position_reader_elements;

/// What:
/// `use crate::checking_what_can_be_written::location_of_element;` formats an element's written line.
/// Why:
/// component and global refusals name the written `.slint` file and line.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { locationOfElement } from '../checking_what_can_be_written';
/// ```
use crate::checking_what_can_be_written::location_of_element;

/// What:
/// `use i_slint_compiler::element_type::ElementType;` imports the base-kind enum.
/// Why:
/// a component extending a builtin inherits the root state class and draws its builtin root.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { ElementType } from 'i-slint-compiler/element_type';
/// ```
use i_slint_compiler::element_type::ElementType;

/// What:
/// `use i_slint_compiler::object_tree::Component;` imports one written component's early record.
/// Why:
/// the global and component emitters take a shared component record.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { Component } from 'i-slint-compiler/object_tree';
/// ```
use i_slint_compiler::object_tree::Component;

/// What:
/// `use std::fmt::Write;` brings `writeln!` for building component Kotlin lines in a String.
/// Why:
/// state classes and composables are appended as formatted text.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // template literals
/// ```
use std::fmt::Write;

/// What:
/// `use std::rc::Rc;` imports the shared pointer component records live in.
/// Why:
/// component emitters accept shared component records and compare their addresses.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Objects are garbage collected; no reference-count type is needed.
/// ```
use std::rc::Rc;

/// What:
/// `impl Writer` here emits a global object or a component state class and its composable.
/// Why:
/// every written component gets one stable state class and one composable under its written name.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // methods on Writer emitting globals and components
/// ```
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
    pub(crate) fn emit_global(
        &mut self,
        component: &Rc<Component>,
        out: &mut String,
    ) {
        // The Kotlin object name from the written global name.
        let object_name = names::type_name(&component.id);
        // Build the component's scope table; globals have only their root scope.
        let ctx = ComponentCtx::new(component);
        // Note which elements' written code reads absolute-position.
        self.absolute_position_readers = absolute_position_reader_elements(&ctx);
        // Globals need no app-drawn interfaces and have no layout cells.
        self.current_component_uses = std::collections::BTreeSet::new();
        self.layout_place_readers = std::collections::BTreeSet::new();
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
        self.emit_absolute_position_readers(&ctx, 0, out, "        ");
        out.push_str("    }\n");
        // Close the object.
        out.push_str("}\n\n");
    }

    /// What:
    /// `emit_layout_place_reads(ctx, scope_index, out, indent)` allocates place state for elements of one scope
    /// whose `x` or `y` is read.
    /// Why:
    /// a reader must subscribe to its place state before the layout writes it,
    /// while an unread element allocates
    /// no place state.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// emitLayoutPlaceReads(ctx, scopeIndex, out, indent): void {
    ///   for (const field of ctx.scopes[scopeIndex].fields) {
    ///     if (!this.placeRead(field.element)) continue;
    ///     out += `${indent}${field.isRoot ? '' : field.field + '.'}readPlace()\n`;
    ///   }
    /// }
    /// ```
    pub(crate) fn emit_layout_place_reads(
        &self,
        ctx: &ComponentCtx,
        scope_index: usize,
        out: &mut String,
        indent: &str,
    ) {
        for field in &ctx.scopes[scope_index].fields {
            if !self.place_read(&field.element) {
                continue;
            }
            if field.is_root {
                writeln!(out, "{indent}readPlace()").expect("writing into a String cannot fail");
            } else {
                writeln!(out, "{indent}{}.readPlace()", field.field)
                    .expect("writing into a String cannot fail");
            }
        }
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
    pub(crate) fn emit_component(
        &mut self,
        component: &Rc<Component>,
        out: &mut String,
    ) {
        // Collect the component's scopes and element lookup table.
        let ctx = ComponentCtx::new(component);
        // Note which elements' written code reads absolute-position.
        self.absolute_position_readers = absolute_position_reader_elements(&ctx);
        // The app-drawn interfaces every state class of this component hands down.
        self.current_component_uses = self
            .component_app_drawn_uses
            .get(component.id.as_str())
            .cloned()
            .unwrap_or_default();
        // Animated components read element bounds in layout lambdas rather than recomposing per frame.
        self.deferred_places = super::animation::component_has_animation(component);
        // Remember which elements of this component read their layout place.
        self.layout_place_readers =
            super::element_layout_place_reads::collect_layout_place_readers(component);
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
        // Whether this component is the one `--heading` named, so its text carries the heading semantics.
        let is_heading_component = self.heading_component.as_deref() == Some(component.id.as_str());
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
        // The init code of the children waits until this state has handed them their values.
        out.push_str("    init {\n        SlintInitCode.begins()\n    }\n");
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
        // Allocate place state only for elements whose x or y is read.
        self.emit_layout_place_reads(&ctx, 0, out, "        ");
        // Link two-way properties before ordinary bindings, as Slint does.
        self.emit_two_way_links_for_scope(&ctx, 0, out, "        ", false);
        for index in 0..ctx.scopes[0].fields.len() {
            self.emit_bindings_for_field(&ctx, 0, index, out, "        ");
        }
        // Register changed callbacks after the bindings and run init callbacks inside out.
        self.emit_change_callbacks_for_scope(&ctx, 0, out, "        ");
        self.emit_init_callbacks_for_scope(&ctx, 0, out, "        ");
        self.emit_absolute_position_readers(&ctx, 0, out, "        ");
        out.push_str("        SlintInitCode.ends()\n    }\n");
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
            // A component inheriting Text draws through the support text view.
            ElementType::Builtin(builtin)
                if matches!(builtin.name.as_str(), "Text" | "SimpleText" | "ComplexText") =>
            {
                if is_heading_component {
                    writeln!(
                        out,
                        "    Text(state, modifier, extraSemantics = {{ heading() }})"
                    )
                    .expect("writing into a String cannot fail");
                } else {
                    writeln!(out, "    Text(state, modifier)")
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
                // A component's root layout leaves its written place to the parent that placed the component, so its
                // y or x is applied once instead of twice.
                let layout_call = match builtin.name.as_str() {
                    "HorizontalLayout" => {
                        "SlintHorizontalLayout(state, modifier, placeSelf = false)"
                    }
                    "VerticalLayout" => "SlintVerticalLayout(state, modifier, placeSelf = false)",
                    _ => "SlintFlexboxLayout(state, modifier, placeSelf = false)",
                };
                let layout_view = format!("{layout_call} {{\n{body}\n    }}");
                let call =
                    self.wrap_layout_semantics(&component.root_element, "state", layout_view);
                writeln!(out, "    {call}").expect("writing into a String cannot fail");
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
                // A component without children hands none over, so nothing has to wait for its size.
                if body.trim().is_empty() {
                    writeln!(
                        out,
                        "    SlintComponent(state = state, modifier = modifier)"
                    )
                    .expect("writing into a String cannot fail");
                } else {
                    writeln!(
                        out,
                        "    SlintComponent(state = state, modifier = modifier) {{\n{body}\n    }}"
                    )
                    .expect("writing into a String cannot fail");
                }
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
}
