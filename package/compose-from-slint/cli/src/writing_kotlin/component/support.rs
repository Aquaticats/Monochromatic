//! Shared helpers for the component and scope writers.
//!
//! What:
//! `binding_field_name` names the Kotlin handler field of a written callback binding,
//! and `component_reaches_focus_scope` says whether a component tree contains a FocusScope.
//! Why:
//! the scope and binding writers need the same callback fields and one shared focus host decision.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! function bindingFieldName(name: string): string
//! function componentReachesFocusScope(element: ElementRc, visited: Set<number>): boolean
//! ```

/// What:
/// `use super::super::names;` imports Kotlin property-name helpers.
/// Why:
/// a callback's Kotlin field name is the camelCase of its written name.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as names from '../names';
/// ```
use super::super::names;

/// What:
/// `use i_slint_compiler::object_tree::{Component, ElementRc};` imports one written component's early record and one
/// element's shared compiler cell.
/// Why:
/// the root builtin walk follows a component's base chain and the drawing-only walk visits its elements.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { Component, ElementRc } from 'i-slint-compiler/object_tree';
/// ```
use i_slint_compiler::object_tree::{
    Component,
    ElementRc,
};

/// What:
/// `use i_slint_compiler::expression_tree::Expression;` imports Slint's expression record.
/// Why:
/// the drawing-only check walks a root binding to see whether it reads the size Compose assigned the component.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { Expression } from 'i-slint-compiler/expression_tree';
/// ```
use i_slint_compiler::expression_tree::Expression;

/// What:
/// `use i_slint_compiler::native_class::PropertyVisibility;` imports the visibility of a declared property.
/// Why:
/// a private property is read only inside the component,
/// while a public one can be read by the parent while the
/// component is not composed.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { PropertyVisibility } from 'i-slint-compiler/native_class';
/// ```
use i_slint_compiler::native_class::PropertyVisibility;

/// What:
/// `use i_slint_compiler::element_type::ElementType;` imports the base-kind enum.
/// Why:
/// the focus scope walk follows a component base into the component's root element.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { ElementType } from 'i-slint-compiler/element_type';
/// ```
use i_slint_compiler::element_type::ElementType;

/// What:
/// `use std::rc::Rc;` imports the shared pointer component records live in.
/// Why:
/// visited component roots are tracked by pointer address during the focus scope walk.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Objects are garbage collected; no reference-count type is needed.
/// ```
use std::rc::Rc;

/// What:
/// `binding_field_name(name)` names the Kotlin handler field of a written callback binding.
/// Why:
/// a callback such as `clicked` or `open-requested` lives under its camelCase field name.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function bindingFieldName(name: string): string { return ({ 'pressed': 'pressedCallback', 'released': 'releasedCallback' })[name] ?? camel(name); }
/// ```
pub(crate) fn binding_field_name(name: &str) -> String {
    // Built-in accessible actions and touch callbacks use their support field names.
    return match name {
        // Accessible actions live on the support item state under these names.
        "accessible-action-default" => "actionDefault".to_string(),
        "accessible-action-increment" => "actionIncrement".to_string(),
        "accessible-action-decrement" => "actionDecrement".to_string(),
        "accessible-action-set-value" => "actionSetValue".to_string(),
        "accessible-action-expand" => "actionExpand".to_string(),
        // The touch area's press and release callbacks avoid the pressed property name.
        "pressed" => "pressedCallback".to_string(),
        "released" => "releasedCallback".to_string(),
        // Other callbacks live under the camelCase of their written name.
        other => names::property_field(other),
    };
}

/// What:
/// `component_reaches_focus_scope(element, visited)` says whether an element or a component inside it has a
/// FocusScope in its tree.
/// Why:
/// only a screen with a focus scope needs a shared host,
/// so other screens keep their simple root layout.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function componentReachesFocusScope(element: ElementRc, visited: Set<number>): boolean { ... }
/// ```
pub(crate) fn component_reaches_focus_scope(
    element: &i_slint_compiler::object_tree::ElementRc,
    visited: &mut std::collections::BTreeSet<usize>,
) -> bool {
    // A builtin FocusScope or a component inheriting one is the scope this host must share.
    if element
        .borrow()
        .builtin_type()
        .is_some_and(|builtin| return builtin.name == "FocusScope")
    {
        return true;
    }
    // Read the base type and children before recursing so no borrow spans the walk.
    let (base_type, children) = {
        let borrowed = element.borrow();
        (borrowed.base_type.clone(), borrowed.children.clone())
    };
    // A component used as an element may hold a FocusScope inside its own definition.
    if let ElementType::Component(component) = &base_type {
        let address = Rc::as_ptr(component) as usize;
        if visited.insert(address)
            && component_reaches_focus_scope(&component.root_element, visited)
        {
            return true;
        }
    }
    // A plain container may hold a FocusScope below it.
    for child in children {
        if component_reaches_focus_scope(&child, visited) {
            return true;
        }
    }
    return false;
}

/// What:
/// `DrawingOnly` says how a component that draws nothing but rectangles shows:
/// only its own root,
/// or written
/// rectangle children too.
/// Why:
/// a component with no written child paints only its root fill,
/// border and shadow,
/// while one with rectangle children
/// still paints them whenever the root is shown.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type DrawingOnly = 'root-alone' | 'with-children';
/// ```
pub(crate) enum DrawingOnly {
    /// What:
    /// `RootAlone` is a component whose root has no written child,
    /// so its own rectangle is all it draws.
    /// Why:
    /// the caller skips it while its fill,
    /// border,
    /// shadow and opacity are invisible as well as when it is hidden.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// 'root-alone'
    /// ```
    RootAlone,
    /// What:
    /// `WithChildren` is a component whose root holds written rectangle children.
    /// Why:
    /// the caller skips it only while the root is hidden,
    /// because visible children paint even over a transparent root.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// 'with-children'
    /// ```
    WithChildren,
}

/// What:
/// `rectangle_builtin(element)` says whether an element is a plain rectangle.
/// Why:
/// only rectangles draw without pointer,
/// focus,
/// text or timer behaviour.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function rectangleBuiltin(element: ElementRc): boolean { return ['Rectangle', 'BasicBorderRectangle', 'BorderRectangle'].includes(element.baseType.name); }
/// ```
fn rectangle_builtin(element: &ElementRc) -> bool {
    // The base kind is checked without holding the element borrow past the call.
    return matches!(
        &element.borrow().base_type,
        ElementType::Builtin(builtin)
            if matches!(builtin.name.as_str(), "Rectangle" | "BasicBorderRectangle" | "BorderRectangle")
    );
}

/// What:
/// `plain_rectangle_element(element)` says whether an element is a rectangle with no behaviour of its own.
/// Why:
/// a changed callback,
/// a state,
/// a transition,
/// a repeat or a screen-reader property all do something while the
/// component is not drawn,
/// so such a component must keep being composed.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function plainRectangleElement(element: ElementRc): boolean {
///   return element.repeated == null && element.changeCallbacks.size === 0 && element.states.length === 0
///     && element.transitions.length === 0 && ![...element.realBindings()].some(([name, b]) => b.fromSource && name.startsWith('accessible-'));
/// }
/// ```
fn plain_rectangle_element(element: &ElementRc) -> bool {
    // Borrow the element only for the checks that read its own record.
    let borrowed = element.borrow();
    // A repeated element has its own scope sync, and a state, transition or changed callback runs without drawing.
    if borrowed.repeated.is_some()
        || !borrowed.change_callbacks.is_empty()
        || !borrowed.states.is_empty()
        || !borrowed.transitions.is_empty()
    {
        return false;
    }
    // A written accessibility property gives screen-reader content that a skipped composition would lose.
    for (name, cell) in borrowed.real_bindings() {
        if cell.borrow().from_source && name.as_str().starts_with("accessible-") {
            return false;
        }
    }
    return true;
}

/// What:
/// `expression_reads_root_size(expression, root)` says whether a binding expression reads its component root's own
/// `width` or `height`,
/// following the bindings of the root's properties.
/// Why:
/// a component skipped while hidden stops recording the size Compose assigned it,
/// so a binding that chooses its value
/// from that size has to keep it composed.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function expressionReadsRootSize(expression: Expression, root: ElementRc): boolean { ... }
/// ```
fn expression_reads_root_size(
    expression: &Expression,
    root: &ElementRc,
) -> bool {
    // Pending expressions to inspect, with every followed property remembered so a binding loop ends.
    let mut pending: Vec<Expression> = vec![expression.clone()];
    // Root properties already followed, by address and name.
    let mut followed: std::collections::BTreeSet<(usize, String)> =
        std::collections::BTreeSet::new();
    while let Some(current) = pending.pop() {
        // Set when this expression mentions the root's width or height.
        let mut reads_size = false;
        current.visit_recursive(&mut |node| {
            if reads_size {
                return;
            }
            let Expression::PropertyReference(reference) = node else {
                return;
            };
            // Only the component root's own size is assigned by Compose.
            if !Rc::ptr_eq(&reference.element(), root) {
                return;
            }
            let name = reference.declared_name().to_string();
            if name == "width" || name == "height" {
                reads_size = true;
                return;
            }
            // Follow the source binding of this root property so a helper such as `scrollable` reaches the size.
            if !followed.insert((Rc::as_ptr(root) as usize, name.clone())) {
                return;
            }
            let borrowed = root.borrow();
            for (binding_name, cell) in borrowed.real_bindings() {
                if binding_name.as_str() != name {
                    continue;
                }
                let binding = cell.borrow();
                if binding.from_source {
                    pending.push(binding.expression.clone());
                }
            }
        });
        if reads_size {
            return true;
        }
    }
    return false;
}

/// What:
/// `root_reads_own_size_while_hidden(root)` says whether any binding the parent can read while the component is hidden
/// depends on the size Compose assigns the component root.
/// Why:
/// a hidden component that is skipped composes no box to measure,
/// so its assigned size stays unknown;
/// a binding read
/// from outside,
/// such as `visible` or a public property,
/// must not depend on that.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function rootReadsOwnSizeWhileHidden(root: ElementRc): boolean { ... }
/// ```
fn root_reads_own_size_while_hidden(root: &ElementRc) -> bool {
    // The expressions the parent or the root's own visibility can evaluate while nothing shows.
    let mut expressions: Vec<Expression> = Vec::new();
    let borrowed = root.borrow();
    for (name, cell) in borrowed.real_bindings() {
        let binding = cell.borrow();
        if !binding.from_source {
            continue;
        }
        // A private property is read only inside the component; visible and the root's size are read from outside.
        let public = borrowed
            .property_declarations
            .get(name)
            .is_none_or(|declaration| {
                return declaration.visibility != PropertyVisibility::Private;
            });
        if public || matches!(name.as_str(), "visible" | "width" | "height") {
            expressions.push(binding.expression.clone());
        }
    }
    drop(borrowed);
    for expression in expressions {
        if expression_reads_root_size(&expression, root) {
            return true;
        }
    }
    return false;
}

/// What:
/// `drawing_only_component(component)` tells whether a component draws nothing but plain rectangles and so may skip
/// composition while it shows nothing.
/// Why:
/// a hover layer at rest and a focus ring without focus are such components,
/// and skipping them saves every list row a
/// composition each;
/// a component with input,
/// focus,
/// text,
/// timers or callbacks must keep composing.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function drawingOnlyComponent(component: Component): DrawingOnly | undefined { ... }
/// ```
pub(crate) fn drawing_only_component(component: &Rc<Component>) -> Option<DrawingOnly> {
    // Only a component directly rooted at a rectangle is checked; an inherited root keeps its own rendering path.
    if matches!(
        component.root_element.borrow().base_type,
        ElementType::Component(_)
    ) || !rectangle_builtin(&component.root_element)
    {
        return None;
    }
    // The root and every rectangle below it must carry no behaviour of their own.
    if !plain_rectangle_element(&component.root_element) {
        return None;
    }
    let root_children = component.root_element.borrow().children.clone();
    let has_children = !root_children.is_empty();
    // Walk the written rectangle tree with a stack of pending children.
    let mut pending = root_children;
    while let Some(element) = pending.pop() {
        if !rectangle_builtin(&element) || !plain_rectangle_element(&element) {
            return None;
        }
        let children = element.borrow().children.clone();
        pending.extend(children);
    }
    // A binding the parent reads while the component is hidden must not depend on the size Compose would assign it.
    if root_reads_own_size_while_hidden(&component.root_element) {
        return None;
    }
    return Some(if has_children {
        DrawingOnly::WithChildren
    } else {
        DrawingOnly::RootAlone
    });
}

/// What:
/// `content_parameter_text(accepted_slot, with_default)` spells the Kotlin content parameter of a component.
/// Why:
/// written wrappers,
/// app-drawn wrappers and app interfaces all keep the same slot shape.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function contentParameterText(acceptedSlot: SlotSpec | undefined, withDefault: boolean): string { ... }
/// ```
pub(crate) fn content_parameter_text(
    accepted_slot: &Option<crate::children_slots::SlotSpec>,
    with_default: bool,
) -> String {
    let default = if with_default { " = {}" } else { "" };
    return match accepted_slot {
        Some(slot) if slot.in_layout => {
            format!(", content: @Composable SlintBoxScope.() -> Unit{default}")
        }
        Some(_) => format!(", content: @Composable () -> Unit{default}"),
        None => String::new(),
    };
}

/// What:
/// `root_builtin_name(component)` reads the builtin class at the bottom of a component's base chain.
/// Why:
/// an app-drawn component's wrapper uses the same root support as a written component with that base.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function rootBuiltinName(component: Component): string { let root = component.rootElement; while (root.baseType is Component p) root = p.rootElement; return root.baseType.name ?? ''; }
/// ```
pub(crate) fn root_builtin_name(component: &Rc<Component>) -> String {
    let mut current = component.root_element.clone();
    let mut visited: std::collections::BTreeSet<usize> = std::collections::BTreeSet::new();
    loop {
        let address = Rc::as_ptr(&current) as usize;
        if !visited.insert(address) {
            return String::new();
        }
        let base_type = current.borrow().base_type.clone();
        match base_type {
            ElementType::Builtin(builtin) => return builtin.name.to_string(),
            ElementType::Component(parent) => {
                current = parent.root_element.clone();
            }
            _ => return String::new(),
        }
    }
}
