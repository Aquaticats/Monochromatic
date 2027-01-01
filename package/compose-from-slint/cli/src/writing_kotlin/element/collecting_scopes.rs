//! Walks a component's elements and creates child fields and nested conditional,
//! repeated and lazy content scopes.
//!
//! What:
//! `collect_child_or_scope` routes one child to a nested scope,
//! a content scope or a field,
//! `add_nested_scope` appends an `if` or `for` scope and walks its children,
//! `collect_field` records one child field and walks its container children,
//! and `add_content_scope` adds a popup's or tooltip's lazy content scope.
//! Why:
//! every written child needs one stable field name and repeated or conditional elements own scopes.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! function collectChildOrScope(element, scopeIndex, componentType, ctx, usedScopes, used): void
//! function addNestedScope(element, parentScope, componentType, ctx, usedScopes): void
//! ```

/// What:
/// `use i_slint_compiler::object_tree::ElementRc;` imports one element's shared compiler cell.
/// Why:
/// the scope walk reads and records one repeated or child element record.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { ElementRc } from 'i-slint-compiler/object_tree';
/// ```
use i_slint_compiler::object_tree::ElementRc;

/// What:
/// `use std::collections::{BTreeMap, BTreeSet};` imports sorted map and set types.
/// Why:
/// scope element lookups and used names in one scope stay deterministic.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Map and Set, sorted for stable output.
/// ```
use std::collections::{
    BTreeMap,
    BTreeSet,
};

/// What:
/// `use super::collecting_scope_names::{prepare_child_field, prepare_nested_scope};` imports the naming helpers.
/// Why:
/// each recursive walk step asks the pure helpers for a unique name and state class before recording it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { prepareChildField, prepareNestedScope } from './collecting_scope_names';
/// ```
use super::collecting_scope_names::{
    prepare_child_field,
    prepare_nested_scope,
};

/// What:
/// `use super::kinds::{is_path_command_element, is_popup_window, is_tooltip, lower_first};`
/// imports the element kind checks and naming helper.
/// Why:
/// path commands are geometry data,
/// tooltips have lazy content and popups need content scopes,
/// and scope state variables are lowercase view names.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { isPathCommandElement, isPopupWindow, isTooltip, lowerFirst } from './kinds';
/// ```
use super::kinds::{
    is_path_command_element,
    is_popup_window,
    is_tooltip,
    lower_first,
};

/// What:
/// `use super::scope_types::{ComponentCtx, ElementField, ScopeDef, ScopeKind};` imports scope table records.
/// Why:
/// each child field or nested scope appends one record to its component context.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { ComponentCtx, ElementField, ScopeDef, ScopeKind } from './scope_types';
/// ```
use super::scope_types::{
    ComponentCtx,
    ElementField,
    ScopeDef,
    ScopeKind,
};

/// What:
/// `use super::super::element_sizes_and_addresses::element_ptr;` imports the element address helper.
/// Why:
/// scope and field records are indexed by element address.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { elementPtr } from '../element_sizes_and_addresses';
/// ```
use super::super::element_sizes_and_addresses::element_ptr;

/// What:
/// `use super::super::names;` imports Kotlin name helpers.
/// Why:
/// content scope names come from written ids and are spelled as Kotlin identifiers.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as names from '../names';
/// ```
use super::super::names;

/// What:
/// `collect_child_or_scope` adds one child element as a field or starts a nested scope for it.
/// Why:
/// a repeated or conditional child owns its own state class while every other child is a field of
/// the scope that contains it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function collectChildOrScope(element, scopeIndex, componentType, ctx, usedScopes, used): void
/// ```
pub(crate) fn collect_child_or_scope(
    element: &ElementRc,
    scope_index: usize,
    component_type: &str,
    ctx: &mut ComponentCtx,
    used_scopes: &mut BTreeSet<String>,
    used: &mut BTreeSet<String>,
    depth: usize,
) {
    // Path command children are geometry data of their parent Path, not item fields or scopes.
    if is_path_command_element(element) {
        return;
    }
    // A Tooltip is never drawn in its owner's tree; its child lives in a content scope shown only while hovering.
    if is_tooltip(element) {
        add_content_scope(
            element,
            scope_index,
            ScopeKind::TooltipContent,
            component_type,
            ctx,
            used_scopes,
        );
        return;
    }
    // A repeated or conditional child starts a scope state class of its own.
    if element.borrow().repeated.is_some() {
        add_nested_scope(element, scope_index, component_type, ctx, used_scopes);
        return;
    }
    // Any other child becomes one field of the current scope.
    collect_field(
        element,
        scope_index,
        component_type,
        ctx,
        used_scopes,
        used,
        depth,
    );
}

/// What:
/// `add_nested_scope` creates the state scope of an `if` or `for` element under an enclosing scope.
/// Why:
/// the element's state,
/// its children's state and its bindings exist only while that element exists.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function addNestedScope(element, parentScope, componentType, ctx, usedScopes): void
/// ```
pub(crate) fn add_nested_scope(
    element: &ElementRc,
    parent_scope: usize,
    component_type: &str,
    ctx: &mut ComponentCtx,
    used_scopes: &mut BTreeSet<String>,
) {
    // Compute the names,
    // base class and row fields without recursing into children.
    let prepared = prepare_nested_scope(element, component_type, used_scopes);
    let mut used = prepared.used;
    // The scope root field has an empty name: root properties sit on the scope state class.
    let owner_ptr = element_ptr(element);
    let root_field = ElementField {
        element: element.clone(),
        field: String::new(),
        state_class: prepared.base_class.clone(),
        is_root: true,
        depth: 0,
    };
    // Root lookup entry pointing at the root field.
    let mut by_ptr: BTreeMap<usize, usize> = BTreeMap::new();
    by_ptr.insert(owner_ptr, 0);
    // The new scope starts with its root field and is appended to the parent's nested list.
    let scope_index = ctx.scopes.len();
    let new_scope = ScopeDef {
        owner_element: element.clone(),
        kind: if prepared.is_conditional {
            ScopeKind::Conditional
        } else {
            ScopeKind::Repeater
        },
        state_class: prepared.state_class,
        view_name: prepared.view_name.clone(),
        base_class: prepared.base_class,
        parent: Some(parent_scope),
        outer_field: prepared.outer_field,
        fields: vec![root_field],
        by_ptr,
        nested: Vec::new(),
        state_var: lower_first(&prepared.view_name),
        model_field: prepared.model_field,
        index_field: prepared.index_field,
        item_type: prepared.item_type,
        is_list_view_delegate: element
            .borrow()
            .repeated
            .as_ref()
            .is_some_and(|repeated| return repeated.is_listview.is_some()),
    };
    ctx.scopes.push(new_scope);
    // The parent scope records this nested scope for its tree walk alongside its own fields.
    ctx.scopes[parent_scope].nested.push(scope_index);
    // Element address to owning scope.
    ctx.scope_of_owner.insert(owner_ptr, scope_index);
    // A repeated or conditional PopupWindow's children live in a content scope made only while it is open.
    if is_popup_window(element) {
        add_content_scope(
            element,
            scope_index,
            ScopeKind::PopupContent,
            component_type,
            ctx,
            used_scopes,
        );
        return;
    }
    // Walk the nested element's children as fields or further nested scopes.
    let children = element.borrow().children.clone();
    for child in children {
        collect_child_or_scope(
            &child,
            scope_index,
            component_type,
            ctx,
            used_scopes,
            &mut used,
            1,
        );
    }
}

/// What:
/// `collect_field` adds one child element field to a scope and recurses into builtin containers.
/// Why:
/// a user component instance is one field;
/// its own tree belongs to that component's state class.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function collectField(element, scopeIndex, componentType, ctx, usedScopes, used): void
/// ```
pub(crate) fn collect_field(
    element: &ElementRc,
    scope_index: usize,
    component_type: &str,
    ctx: &mut ComponentCtx,
    used_scopes: &mut BTreeSet<String>,
    used: &mut BTreeSet<String>,
    depth: usize,
) {
    // Compute the field name,
    // base type and state class without recursing into children.
    let Some((field, base_type, state_class)) =
        prepare_child_field(element, component_type, scope_index, ctx, used)
    else {
        return;
    };
    // Record the field and its address in this scope.
    let index = ctx.scopes[scope_index].fields.len();
    ctx.scopes[scope_index]
        .by_ptr
        .insert(element_ptr(element), index);
    ctx.scopes[scope_index].fields.push(ElementField {
        element: element.clone(),
        field,
        state_class,
        is_root: false,
        depth,
    });
    // A PopupWindow's children live in a content scope made only while the popup is open.
    if is_popup_window(element) {
        add_content_scope(
            element,
            scope_index,
            ScopeKind::PopupContent,
            component_type,
            ctx,
            used_scopes,
        );
        return;
    }
    // Builtin containers hold their own children, as the mapped ScrollView and ListView do,
    // and children written on a component instance are the slot content the caller supplies,
    // so all of them are fields of the caller's scope.
    let recurse = matches!(
        base_type,
        i_slint_compiler::element_type::ElementType::Builtin(_)
            | i_slint_compiler::element_type::ElementType::Component(_)
    );
    if recurse {
        let children = element.borrow().children.clone();
        for child in children {
            collect_child_or_scope(
                &child,
                scope_index,
                component_type,
                ctx,
                used_scopes,
                used,
                depth + 1,
            );
        }
    }
}

/// What:
/// `add_content_scope` creates the lazy content scope of a PopupWindow or Tooltip.
/// Why:
/// a popup's children exist only while it is open and a tip's child only while the tip is visible.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function addContentScope(element, parentScope, kind, componentType, ctx, usedScopes): void
/// ```
pub(crate) fn add_content_scope(
    element: &ElementRc,
    parent_scope: usize,
    kind: ScopeKind,
    component_type: &str,
    ctx: &mut ComponentCtx,
    used_scopes: &mut BTreeSet<String>,
) {
    // The written id or the element kind names the content scope readably and uniquely.
    let written_id = element.borrow().id.to_string();
    let base_name = if !written_id.is_empty() {
        names::property_field(&written_id)
    } else {
        match kind {
            ScopeKind::TooltipContent => "tooltip".to_string(),
            _ => "popup".to_string(),
        }
    };
    let kind_suffix = match kind {
        ScopeKind::TooltipContent => "Tip",
        _ => "Popup",
    };
    let mut unique = base_name.clone();
    let mut suffix = 1usize;
    while used_scopes.contains(&unique) {
        unique = format!("{base_name}{suffix}");
        suffix += 1;
    }
    used_scopes.insert(unique.clone());
    // The generated writable state class and content composable names.
    let root_name = format!("{unique}{kind_suffix}");
    let view_name = format!("Scope_{component_type}_{root_name}");
    let state_class = format!("{view_name}State");
    // A content scope has no written properties of its own; its enclosing state is reached through `outer`.
    let outer_field = "outer".to_string();
    let content_scope = ctx.scopes.len();
    let new_scope = ScopeDef {
        owner_element: element.clone(),
        kind,
        state_class,
        view_name: view_name.clone(),
        base_class: "ItemState".to_string(),
        parent: Some(parent_scope),
        outer_field: outer_field.clone(),
        fields: Vec::new(),
        by_ptr: BTreeMap::new(),
        nested: Vec::new(),
        state_var: lower_first(&view_name),
        model_field: String::new(),
        index_field: String::new(),
        item_type: None,
        is_list_view_delegate: false,
    };
    ctx.scopes.push(new_scope);
    let ptr = element_ptr(element);
    match kind {
        ScopeKind::PopupContent => {
            ctx.popup_content_of.insert(ptr, content_scope);
        }
        ScopeKind::TooltipContent => {
            ctx.tooltip_content_of.insert(ptr, content_scope);
        }
        _ => {}
    }
    // Names inside the content scope avoid its enclosing-state field name.
    let mut used: BTreeSet<String> = BTreeSet::new();
    used.insert(outer_field);
    let children = element.borrow().children.clone();
    for child in children {
        collect_child_or_scope(
            &child,
            content_scope,
            component_type,
            ctx,
            used_scopes,
            &mut used,
            1,
        );
    }
}
