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
/// `use i_slint_compiler::object_tree::Component;` imports one written component's early record.
/// Why:
/// the root builtin walk follows a component's base chain.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { Component } from 'i-slint-compiler/object_tree';
/// ```
use i_slint_compiler::object_tree::Component;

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
