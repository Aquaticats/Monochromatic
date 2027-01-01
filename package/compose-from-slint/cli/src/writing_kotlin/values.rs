//! Kotlin property references,
//! assignments and preferred-size lookups.
//!
//! What:
//! turns one property reference into the Kotlin `Prop.value` read,
//! the field path for assignment or a call
//! to the element's pure `infoH`/`infoV` function.
//! Why:
//! property reads are the most frequent expression and always go through the `Prop` value.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // methods on Writer resolving property references
//! ```

/// What:
/// `use super::element::ComponentCtx;` imports the component scope table.
/// Why:
/// property references resolve element fields and outer scopes through their component context.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { ComponentCtx } from './element';
/// ```
use super::element::ComponentCtx;

/// What:
/// `use super::element::is_popup_window;` recognizes Slint's PopupWindow element.
/// Why:
/// a popup's `is-open` output reads its open state directly.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { isPopupWindow } from './element';
/// ```
use super::element::is_popup_window;

/// What:
/// `use super::element_sizes_and_addresses::{element_ptr, source_binding_is_length};` imports address and binding helpers.
/// Why:
/// references compare element addresses and layout sizes read written length bindings.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { elementPtr, sourceBindingIsLength } from './element_sizes_and_addresses';
/// ```
use super::element_sizes_and_addresses::{
    element_ptr,
    source_binding_is_length,
};

/// What:
/// `use super::names;` imports Kotlin name helpers.
/// Why:
/// property and field names are spelled as Kotlin identifiers from written names.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as names from './names';
/// ```
use super::names;

/// What:
/// `use super::writer_state::Writer;` imports the generation run's state record.
/// Why:
/// property reference resolution is a method on the shared writer state.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Writer } from './writer_state';
/// ```
use super::writer_state::Writer;

/// What:
/// `use i_slint_compiler::expression_tree::Expression;` imports Slint's expression record.
/// Why:
/// a layout size read without its own binding inspects the element's written width expression.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { Expression } from 'i-slint-compiler/expression_tree';
/// ```
use i_slint_compiler::expression_tree::Expression;

/// What:
/// `use std::rc::Rc;` imports the reference-counted pointer compiler elements live in.
/// Why:
/// a stored element record is shared by every reference that points at it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Objects are garbage collected; no reference-count type is needed.
/// ```
use std::rc::Rc;

/// What:
/// `impl Writer` here holds property reference resolution:
/// `property_value`,
/// `property_path`,
/// `element_prefix`,
/// `element_state_path` and `resolved_element_prefix`.
/// Why:
/// every expression and assignment asks these methods how one Slint reference becomes a Kotlin path or read.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // methods on Writer resolving property references
/// ```
impl Writer {
    /// What:
    /// `property_value(reference, ctx)` reads a property's `Prop` value,
    /// or calls an info function.
    /// Why:
    /// `preferred-width` and `preferred-height` are pure info functions,
    /// not stored properties.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// propertyValue(reference: NamedReference, ctx: ComponentCtx): string
    /// ```
    pub(crate) fn property_value(
        &mut self,
        reference: &i_slint_compiler::namedreference::NamedReference,
        ctx: &ComponentCtx,
    ) -> String {
        // The written property name.
        let name = reference.declared_name().to_string();
        // Slint's standard Palette global's color-scheme asks the host's system appearance instead of an emitted object.
        let palette_scheme = {
            let owner = reference.element().borrow().enclosing_component.upgrade();
            name == "color-scheme"
                && owner.is_some_and(|component| {
                    return component.is_global() && component.id == "Palette";
                })
        };
        if palette_scheme {
            return "(if (SlintPlatform.systemDark) E_ColorScheme.Dark else E_ColorScheme.Light)"
                .to_string();
        }
        // A Platform global property reads the host's answer instead of a screen property.
        let platform_element = reference.element();
        let is_platform = matches!(
            &platform_element.borrow().base_type,
            i_slint_compiler::element_type::ElementType::Builtin(builtin)
                if builtin.name == "Platform"
        );
        if is_platform && name == "os" {
            return "SlintPlatform.os".to_string();
        }
        // Slint's is-open output reads the popup's open state directly.
        if name == "is-open" && is_popup_window(&reference.element()) {
            let element = reference.element();
            let Some(prefix) = self.element_prefix(&element, ctx) else {
                return "false".to_string();
            };
            return format!("{prefix}isOpen");
        }
        // A reserved layout size or stretch read without its own written constraint reads the element's
        // computed layout info, as Slint's lowered references do. A preferred size leaves out the element's own
        // written width or height, because Slint's preferred size reads the content's size and not its fixed size;
        // reading the fixed size would make a parent's height follow its child while the child fills that height.
        let layout_info_field = match name.as_str() {
            "min-width" | "min-height" => Some((true, "min")),
            "max-width" | "max-height" => Some((true, "max")),
            "preferred-width" | "preferred-height" => Some((true, "preferred")),
            "horizontal-stretch" | "vertical-stretch" => Some((true, "stretch")),
            _ => None,
        };
        if let Some((_, field)) = layout_info_field {
            let element = reference.element();
            // A written constraint on this element keeps its own Prop expression, as Slint forwards its binding.
            let has_own_binding = element
                .borrow()
                .real_bindings()
                .any(|(binding_name, cell)| {
                    return binding_name.as_str() == name && cell.borrow().from_source;
                });
            if !has_own_binding {
                let Some(prefix) = self.element_prefix(&element, ctx) else {
                    return "0f".to_string();
                };
                // Horizontal fields come from the horizontal info function with no settled height.
                if matches!(
                    name.as_str(),
                    "min-width" | "max-width" | "preferred-width" | "horizontal-stretch"
                ) {
                    // Slint's preferred width is the content's preferred width, not a written fixed width.
                    if name == "preferred-width" {
                        return format!("{prefix}intrinsicInfoH().{field}");
                    }
                    return format!("{prefix}infoH().{field}");
                }
                // Height-for-width: ask for vertical info at the element's width binding, or the width Compose assigned it.
                let width_expression = {
                    let borrowed = element.borrow();
                    let mut found: Option<Expression> = None;
                    for (binding_name, cell) in borrowed.real_bindings() {
                        if binding_name == "width" {
                            let binding = cell.borrow();
                            if binding.from_source {
                                found = Some(binding.expression.clone());
                            }
                        }
                    }
                    found
                };
                let width_text = match width_expression {
                    // A percent width resolves to the size the parent assigned this element.
                    Some(expression)
                        if expression.ty() == i_slint_compiler::langtype::Type::Percent =>
                    {
                        format!("{prefix}assignedWidth")
                    }
                    Some(expression) => self.ex(&expression, ctx),
                    // Slint reads the element's own width when its vertical layout info is asked without a width constraint.
                    None => format!("{prefix}assignedWidth"),
                };
                // Slint's preferred height is the content's preferred height, not a written fixed height.
                if name == "preferred-height" {
                    return format!("{prefix}intrinsicInfoV({width_text}).{field}");
                }
                return format!("{prefix}infoV({width_text}).{field}");
            }
        }
        // A global property reads from its Kotlin object.
        let element = reference.element();
        if let Some(object_name) = self.global_object_for(&element) {
            return format!("{object_name}.{}.value", names::property_field(&name));
        }
        // Slint's `absolute-position` is a struct of the element's window position.
        if name == "absolute-position" {
            let Some((prefix, _is_root)) = self.resolved_element_prefix(&element, ctx) else {
                self.refuse(
                    "property `absolute-position` on an element outside this component can't be written as Compose yet"
                        .to_string(),
                );
                return "LogicalPosition(0f, 0f)".to_string();
            };
            return format!(
                "LogicalPosition(x = {prefix}absoluteX.value, y = {prefix}absoluteY.value)"
            );
        }
        // A component element property reads from its state field, possibly through enclosing scopes.
        let Some((prefix, is_root)) = self.resolved_element_prefix(&element, ctx) else {
            self.refuse(format!(
                "property `{name}` on an element outside this component can't be written as Compose yet"
            ));
            return "0f".to_string();
        };
        // A layout child's x and y read the place the layout gave it, or the written place when no layout placed it.
        if name == "x" || name == "y" {
            let read_field = if name == "x" { "placedX" } else { "placedY" };
            return format!("{prefix}{read_field}");
        }
        // Width and height are either an authored length or the size Compose assigned to the element.
        if name == "width" || name == "height" {
            let assigned = if name == "width" {
                format!("{prefix}assignedWidth")
            } else {
                format!("{prefix}assignedHeight")
            };
            // A component root has the size its caller gave it, whatever length it wrote for itself;
            // the root of a repeated or conditional scope keeps its written length;
            // a component instance reads the length its own root wrote before its first measure.
            let component_root = is_root
                && element
                    .borrow()
                    .enclosing_component
                    .upgrade()
                    .is_some_and(|component| return Rc::ptr_eq(&component.root_element, &element));
            if component_root || !source_binding_is_length(&element, &name) {
                return assigned;
            }
            return format!("{prefix}{}.value", names::property_field(&name));
        }
        return format!("{prefix}{}.value", names::property_field(&name));
    }

    /// What:
    /// `use_deferred_place(element)` says whether an element's place reads in Compose's layout phase.
    /// Why:
    /// a place binding that reads a layout child's x or y must not recompose the whole screen when the layout
    /// writes that place;
    /// an animated component already places every element this way.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// useDeferredPlace(element: ElementRc): boolean { return this.deferredPlaces || elementPlaceBindingsReadLayoutPlace(element); }
    /// ```
    pub(crate) fn use_deferred_place(
        &self,
        element: &i_slint_compiler::object_tree::ElementRc,
    ) -> bool {
        if self.deferred_places {
            return true;
        }
        return super::element_layout_place_reads::element_place_bindings_read_layout_place(
            element,
        );
    }

    /// What:
    /// `place_read(element)` says whether any binding in this component reads the element's `x` or `y`.
    /// Why:
    /// a layout cell updates an element's place only when some read can see it;
    /// everyone else passes no callback.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// placeRead(element: ElementRc): boolean { return elementReadsLayoutPlace(element, this.layoutPlaceReaders); }
    /// ```
    pub(crate) fn place_read(
        &self,
        element: &i_slint_compiler::object_tree::ElementRc,
    ) -> bool {
        return super::element_layout_place_reads::element_reads_layout_place(
            element,
            &self.layout_place_readers,
        );
    }

    /// What:
    /// `scope_value_path(outer_chain, field)` reads one row model or index Prop from an enclosing scope.
    /// Why:
    /// a nested `if` reads the item and index of the `for` scope that encloses it.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// scopeValuePath(outerChain: string[], field: string): string
    /// ```
    pub(crate) fn scope_value_path(
        &self,
        outer_chain: &[String],
        field: &str,
    ) -> String {
        // The composable names its own state `state`; the state class names it directly.
        let mut path = String::new();
        if self.in_composable {
            path.push_str("state.");
        }
        // Each skipped scope is read through its `outer` property.
        for hop in outer_chain {
            path.push_str(hop);
            path.push('.');
        }
        // Finish with the row's model or index Prop read.
        path.push_str(field);
        path.push_str(".value");
        return path;
    }

    /// What:
    /// `property_path(reference, ctx)` names the Kotlin property field without `.value`.
    /// Why:
    /// assignments call `.set(...)` on the field,
    /// and callback calls read `.f`.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// propertyPath(reference: NamedReference, ctx: ComponentCtx): string
    /// ```
    pub(crate) fn property_path(
        &mut self,
        reference: &i_slint_compiler::namedreference::NamedReference,
        ctx: &ComponentCtx,
    ) -> String {
        // The written property name.
        let name = reference.declared_name().to_string();
        // The element that declares the property.
        let element = reference.element();
        // A global property lives on its Kotlin object.
        if let Some(object_name) = self.global_object_for(&element) {
            return format!("{object_name}.{}", names::property_field(&name));
        }
        // A component element property lives on its state field.
        let Some(prefix) = self.element_prefix(&element, ctx) else {
            self.refuse(format!(
                "property `{name}` on an element outside this component can't be written as Compose yet"
            ));
            return "0f".to_string();
        };
        return format!("{prefix}{}", names::property_field(&name));
    }

    /// What:
    /// `element_prefix(element, ctx)` returns the Kotlin path prefix to an element's state object.
    /// Why:
    /// root properties are fields of the scope class itself and child properties sit on the child's field,
    /// while an enclosing scope is reached through its `outer` property.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// elementPrefix(element: ElementRc, ctx: ComponentCtx): string | undefined
    /// ```
    pub(crate) fn element_prefix(
        &self,
        element: &i_slint_compiler::object_tree::ElementRc,
        ctx: &ComponentCtx,
    ) -> Option<String> {
        // A global element's prefix is its object name.
        if let Some(object_name) = self.global_object_for(element) {
            return Some(format!("{object_name}."));
        }
        return Some(self.resolved_element_prefix(element, ctx)?.0);
    }

    /// What:
    /// `global_object_for(element)` names the Kotlin object holding a global element,
    /// by address or by its owner.
    /// Why:
    /// a reference may come from the raw snapshot with another element address,
    /// while the global's id still names it.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// globalObjectFor(element: ElementRc): string | undefined
    /// ```
    pub(crate) fn global_object_for(
        &self,
        element: &i_slint_compiler::object_tree::ElementRc,
    ) -> Option<String> {
        // The selected component table answers by address for most references.
        if let Some(object_name) = self.global_objects.get(&element_ptr(element)) {
            return Some(object_name.clone());
        }
        // Otherwise the owning component's written name still names the global object.
        let owner = element.borrow().enclosing_component.upgrade();
        if let Some(component) = owner
            && component.is_global()
        {
            return Some(names::type_name(&component.id));
        }
        return None;
    }

    /// What:
    /// `element_state_path(element, ctx)` names the Kotlin state object of one element as a value.
    /// Why:
    /// an element reference hands the element's state to a builtin or a function call.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// elementStatePath(element: ElementRc, ctx: ComponentCtx): string | undefined {
    ///   const p = resolvedElementPrefix(element, ctx); return p.isRoot ? (inComposable ? 'state' : 'this') : p.prefix.replace(/\.$/, '');
    /// }
    /// ```
    pub(crate) fn element_state_path(
        &self,
        element: &i_slint_compiler::object_tree::ElementRc,
        ctx: &ComponentCtx,
    ) -> Option<String> {
        // A global element is its singleton object.
        if let Some(object_name) = self.global_object_for(element) {
            return Some(object_name);
        }
        // Resolve the element inside the current scope chain.
        let (mut prefix, is_root) = self.resolved_element_prefix(element, ctx)?;
        // A scope root is the state object itself.
        if is_root {
            if self.in_composable {
                return Some("state".to_string());
            }
            return Some("this".to_string());
        }
        // A child field path ends with a dot because property paths add a property name; drop it here.
        if prefix.ends_with('.') {
            prefix.pop();
        }
        return Some(prefix);
    }

    /// What:
    /// `resolved_element_prefix(element, ctx)` builds the access path and says whether it is a scope root.
    /// Why:
    /// a scope root's width and height read the size Compose assigned rather than a Prop binding.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// resolvedElementPrefix(element: ElementRc, ctx: ComponentCtx): [string, boolean] | undefined
    /// ```
    pub(crate) fn resolved_element_prefix(
        &self,
        element: &i_slint_compiler::object_tree::ElementRc,
        ctx: &ComponentCtx,
    ) -> Option<(String, bool)> {
        // Find the element from the scope whose code is being written, walking up enclosing scopes.
        let resolved = ctx.resolve_element(self.current_scope, element)?;
        // The composable names its own state `state`; the state class names it directly.
        let mut prefix = String::new();
        if self.in_composable {
            prefix.push_str("state.");
        }
        // Each enclosing scope is read through its `outer` property.
        for hop in &resolved.outer_chain {
            prefix.push_str(hop);
            prefix.push('.');
        }
        // A child field sits on the state object; a scope root's properties sit on the state class itself.
        if !resolved.is_root {
            prefix.push_str(&resolved.field);
            prefix.push('.');
        }
        return Some((prefix, resolved.is_root));
    }
}
