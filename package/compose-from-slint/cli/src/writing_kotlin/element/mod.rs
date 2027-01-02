//! Describes a component's scopes and element fields and looks elements up by address or source line.
//!
//! What:
//! this top file builds and queries `ComponentCtx`,
//! `scope_types.rs` holds the scope table record types,
//! `kinds.rs` recognizes element kinds and maps builtin state classes,
//! `collecting_fields.rs` names child fields and inline states,
//! and `collecting_scopes.rs` creates nested conditional and repeated scopes.
//! Why:
//! every expression and binding in a component resolves elements against this table.
//!
//! Files in this folder,
//! each using only files listed before it:
//!
//! - `scope_types.rs`
//! - `kinds.rs`
//! - `collecting_fields.rs`
//! - `collecting_scopes.rs`
//! - `mod.rs`
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // index.ts
//! export * from './scope_types';
//! export * from './kinds';
//! export * from './collecting_fields';
//! export * from './collecting_scopes';
//! ```

/// What:
/// `mod scope_types;` declares the sibling file with the scope table record types.
/// Why:
/// every writer module names these records when it walks a component's scopes.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // import './scope_types';
/// ```
mod scope_types;

/// What:
/// `mod kinds;` declares the sibling file with element-kind checks and support state class mappings.
/// Why:
/// scope collection and the tree writer identify builtins through one table.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // import './kinds';
/// ```
mod kinds;

/// What:
/// `mod collecting_scope_names;` declares the sibling file that names fields and nested scopes.
/// Why:
/// the recursive scope walk asks pure helpers for unique names and state classes.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // import './collecting_scope_names';
/// ```
mod collecting_scope_names;

/// What:
/// `mod collecting_scopes;` declares the sibling file that walks children and creates scopes.
/// Why:
/// an `if` or `for` element owns a state scope of its own.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // import './collecting_scopes';
/// ```
mod collecting_scopes;

/// What:
/// `pub(crate) use self::scope_types::{ComponentCtx, ElementField, InlineElementState, ResolvedElement, ScopeDef, ScopeKind};`
/// exposes the scope table record types to sibling writer modules.
/// Why:
/// every writer module names these records under `super::element`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export * from './scope_types';
/// ```
pub(crate) use self::scope_types::{
    ComponentCtx,
    ElementField,
    ResolvedElement,
    ScopeDef,
    ScopeKind,
};

/// What:
/// `pub(crate) use self::kinds::{callback_signature, is_path_command_element, is_popup_window, is_tooltip, item_state_class, lower_first};`
/// exposes the element kind helpers to sibling writer modules.
/// Why:
/// bindings,
/// views and component emission ask these helpers for element kinds and callbacks.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export * from './kinds';
/// ```
pub(crate) use self::kinds::{
    callback_signature,
    hidden_text_input_of,
    is_popup_window,
    is_tooltip,
    item_state_class,
    text_input_wrapper_for,
};

/// What:
/// `use self::collecting_scopes::collect_child_or_scope;` imports the child scope collector.
/// Why:
/// building a component context walks each root child through that collector.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { collectChildOrScope } from './collecting_scopes';
/// ```
use self::collecting_scopes::collect_child_or_scope;

/// What:
/// `use super::element_sizes_and_addresses::element_ptr;` imports the element address helper.
/// Why:
/// scopes index elements by their shared cell address.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { elementPtr } from '../element_sizes_and_addresses';
/// ```
use super::element_sizes_and_addresses::element_ptr;

/// What:
/// `use super::names;` imports Kotlin name helpers.
/// Why:
/// state classes and composables take their Kotlin names from written component ids.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as names from '../names';
/// ```
use super::names;

/// What:
/// `use i_slint_compiler::element_type::ElementType;` imports the base-kind enum.
/// Why:
/// the root's base class depends on whether it extends a component or a builtin.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { ElementType } from 'i-slint-compiler/element_type';
/// ```
use i_slint_compiler::element_type::ElementType;

/// What:
/// `use i_slint_compiler::object_tree::{Component, ElementRc};` imports component and element records.
/// Why:
/// the component context is built from one component and looks elements up by shared cell.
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
/// `use std::collections::{BTreeMap, BTreeSet};` imports sorted map and set types.
/// Why:
/// scope field lookups and used field names stay deterministic.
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
/// `use std::rc::Rc;` imports the shared pointer component records live in.
/// Why:
/// the component context builder receives a shared component record.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Objects are garbage collected; no reference-count type is needed.
/// ```
use std::rc::Rc;

/// What:
/// `impl ComponentCtx` here builds a component's root scope and looks elements and scopes up.
/// Why:
/// expressions,
/// bindings and views query one scope tree for element fields and outer chains.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // methods on ComponentCtx building and querying the scope tree
/// ```
impl ComponentCtx {
    /// What:
    /// `new(component)` builds the component root scope and every nested `if` and `for` scope.
    /// Why:
    /// the writer needs one stable field name per written element before emitting bindings and views.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// static new(component: Component): ComponentCtx
    /// ```
    pub(crate) fn new(component: &Rc<Component>) -> ComponentCtx {
        return ComponentCtx::build(component, true);
    }

    /// What:
    /// `new_root_only(component)` builds a scope table with only the component root and no body children.
    /// Why:
    /// an app-drawn component's body is not written,
    /// so its root bindings may not resolve child elements.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// static newRootOnly(component: Component): ComponentCtx { return ComponentCtx.build(component, false); }
    /// ```
    pub(crate) fn new_root_only(component: &Rc<Component>) -> ComponentCtx {
        return ComponentCtx::build(component, false);
    }

    /// What:
    /// `build(component, include_body)` creates the root scope and walks child elements only when asked.
    /// Why:
    /// written components collect their element tree while an app-drawn component keeps only its root state.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// static build(component: Component, includeBody: boolean): ComponentCtx { ... }
    /// ```
    fn build(
        component: &Rc<Component>,
        include_body: bool,
    ) -> ComponentCtx {
        // Whether this component is a global singleton.
        let is_global = component.is_global();
        // The Kotlin type name of the component's written name.
        let component_type = names::type_name(&component.id);
        // The base class: the inherited component's state class, or the support state class of its builtin root.
        let base_class = match &component.root_element.borrow().base_type {
            // A component inheriting another component extends that component's state class.
            ElementType::Component(parent) => names::state_class(&parent.id),
            // A component inheriting a builtin extends that builtin's support state class.
            ElementType::Builtin(builtin) => item_state_class(builtin.name.as_str()).map_or_else(
                || return "SlintRootState".to_string(),
                |name| return name.to_string(),
            ),
            // Any other root inherits the root state properties.
            _ => "SlintRootState".to_string(),
        };
        // The component root element address, used to map the root scope.
        let root_ptr = element_ptr(&component.root_element);
        // The root field has an empty name: root properties are fields of the state class itself.
        let root_field = ElementField {
            element: component.root_element.clone(),
            field: String::new(),
            state_class: base_class.clone(),
            is_root: true,
            depth: 0,
        };
        // One root lookup entry pointing at the root field.
        let mut root_by_ptr: BTreeMap<usize, usize> = BTreeMap::new();
        root_by_ptr.insert(root_ptr, 0);
        // The root scope is always index zero.
        let root_scope = ScopeDef {
            owner_element: component.root_element.clone(),
            kind: ScopeKind::Component,
            state_class: names::state_class(&component.id),
            view_name: names::compose_name(&component.id),
            base_class: base_class.clone(),
            parent: None,
            outer_field: String::new(),
            fields: vec![root_field],
            by_ptr: root_by_ptr,
            nested: Vec::new(),
            state_var: "state".to_string(),
            model_field: String::new(),
            index_field: String::new(),
            item_type: None,
            is_list_view_delegate: false,
        };
        // Used field names start with the declared root property names so children cannot clash.
        let mut used: BTreeSet<String> = BTreeSet::new();
        for name in component.root_element.borrow().property_declarations.keys() {
            used.insert(names::property_field(name));
        }
        // The assembled context before its children are walked.
        let mut ctx = ComponentCtx {
            scopes: vec![root_scope],
            scope_of_owner: BTreeMap::new(),
            popup_content_of: BTreeMap::new(),
            tooltip_content_of: BTreeMap::new(),
            inline_states: Vec::new(),
        };
        ctx.scope_of_owner.insert(root_ptr, 0);
        // Names of generated scope classes already used in this component.
        let mut used_scopes: BTreeSet<String> = BTreeSet::new();
        // Walk every child element of the root when this is a drawn component with its body included.
        if !is_global && include_body {
            let children = component.root_element.borrow().children.clone();
            for child in children {
                collect_child_or_scope(
                    &child,
                    0,
                    &component_type,
                    &mut ctx,
                    &mut used_scopes,
                    &mut used,
                    1,
                );
            }
        }
        // Hand the assembled context back to the caller.
        return ctx;
    }

    /// What:
    /// `lookup(element)` finds an element's field in any scope of this component.
    /// Why:
    /// the tree walk and layout cell list name a child's state field without knowing its scope index.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// lookup(element: ElementRc): ElementField | undefined { return this.scopes.flatMap(s => s.fields).find(...); }
    /// ```
    pub(crate) fn lookup(
        &self,
        element: &ElementRc,
    ) -> Option<&ElementField> {
        // The element address identifies one field across the component's scopes.
        let ptr = element_ptr(element);
        for scope in &self.scopes {
            if let Some(index) = scope.by_ptr.get(&ptr) {
                return scope.fields.get(*index);
            }
        }
        return None;
    }

    /// What:
    /// `resolve_element(from_scope, element)` finds an element from one scope or an enclosing scope.
    /// Why:
    /// expressions in a repeated row read both the row's own elements and the component's properties;
    /// change-callback expressions can point at a pre-snapshot copy,
    /// so a source location finds it then.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// resolveElement(fromScope: number, element: ElementRc): ResolvedElement | undefined
    /// ```
    pub(crate) fn resolve_element(
        &self,
        from_scope: usize,
        element: &ElementRc,
    ) -> Option<ResolvedElement> {
        // The element address answers most references directly.
        let ptr = element_ptr(element);
        // The written source location is the fallback for a snapshot expression whose element was not snapshotted.
        let written_location =
            crate::checking_what_can_be_written::location_of_element(&element.borrow());
        // Walk the scope chain from the reading scope toward the component root.
        let mut scope = from_scope;
        // The outer property name of each scope stepped out of.
        let mut outer_chain: Vec<String> = Vec::new();
        loop {
            // A field in this scope answers the lookup by address first.
            if let Some(index) = self.scopes.get(scope)?.by_ptr.get(&ptr) {
                let field = self.scopes[scope].fields.get(*index)?;
                return Some(ResolvedElement {
                    outer_chain,
                    field: field.field.clone(),
                    is_root: field.is_root,
                });
            }
            // A reference from the raw snapshot's change callbacks still points at the pre-snapshot element,
            // so match the written location inside this scope.
            for (index, field) in self.scopes.get(scope)?.fields.iter().enumerate() {
                let candidate_location = crate::checking_what_can_be_written::location_of_element(
                    &field.element.borrow(),
                );
                if candidate_location == written_location && !written_location.is_empty() {
                    let matched = self.scopes[scope].fields.get(index)?;
                    return Some(ResolvedElement {
                        outer_chain,
                        field: matched.field.clone(),
                        is_root: matched.is_root,
                    });
                }
            }
            // Without a field here, step to the enclosing scope.
            let parent = self.scopes.get(scope)?.parent?;
            outer_chain.push(self.scopes[scope].outer_field.clone());
            scope = parent;
        }
    }

    /// What:
    /// `scope_for_repeater_element(element)` finds the scope of a `for` element a model reference names.
    /// Why:
    /// the compiler's raw snapshot leaves `RepeaterModelReference` and `RepeaterIndexReference`
    /// pointing at the pre-snapshot element,
    /// so the address lookup fails and the source location identifies it.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// scopeForRepeaterElement(element: ElementRc): number | undefined
    /// ```
    pub(crate) fn scope_for_repeater_element(
        &self,
        element: &ElementRc,
    ) -> Option<usize> {
        // A snapshot element answers directly by address.
        if let Some(index) = self.scope_of_owner.get(&element_ptr(element)) {
            return Some(*index);
        }
        // Otherwise match the pre-snapshot element by its written source location.
        let location = crate::checking_what_can_be_written::location_of_element(&element.borrow());
        for (index, scope) in self.scopes.iter().enumerate() {
            if scope.kind == ScopeKind::Component {
                continue;
            }
            let candidate = crate::checking_what_can_be_written::location_of_element(
                &scope.owner_element.borrow(),
            );
            if candidate == location {
                return Some(index);
            }
        }
        return None;
    }

    /// What:
    /// `resolve_scope_chain(from_scope, target_scope)` gives the outer property names up to an ancestor.
    /// Why:
    /// a nested `if` reads the row item and index of the `for` scope that encloses it.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// resolveScopeChain(fromScope: number, targetScope: number): string[] | undefined
    /// ```
    pub(crate) fn resolve_scope_chain(
        &self,
        from_scope: usize,
        target_scope: usize,
    ) -> Option<Vec<String>> {
        // Walk upward until the target scope or the root is reached.
        let mut scope = from_scope;
        // The outer property name of each scope stepped out of.
        let mut outer_chain: Vec<String> = Vec::new();
        loop {
            // Reaching the target scope answers its chain.
            if scope == target_scope {
                return Some(outer_chain);
            }
            // Any other scope steps to its parent.
            let parent = self.scopes.get(scope)?.parent?;
            outer_chain.push(self.scopes.get(scope)?.outer_field.clone());
            scope = parent;
        }
    }
}
