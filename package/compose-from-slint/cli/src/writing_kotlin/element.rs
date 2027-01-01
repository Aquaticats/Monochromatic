//! The Kotlin state field,
//! scope state class and lookup table of one written element tree.
//!
//! What:
//! it collects every element of a component into one state scope per written tree,
//! where an `if` or `for` element starts a scope of its own,
//! under its written id or a name derived from its type,
//! and answers which Kotlin field and state class an element has from any scope.
//! Why:
//! expressions name element properties by element address,
//! the composable names the same field when it calls an element's view,
//! and an `if` or `for` element's state must exist only while that element exists.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! export function collectScopes(component: Component): ComponentCtx
//! ```

/// What:
/// `use i_slint_compiler::element_type::{ElementType, PropertyLookupMode};` imports the base-kind enum of elements.
/// Why:
/// the walk distinguishes builtin elements,
/// user component instances and globals.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { ElementType } from 'i-slint-compiler/element_type';
/// ```
use i_slint_compiler::element_type::{
    ElementType,
    PropertyLookupMode,
};

/// What:
/// `use i_slint_compiler::expression_tree::Expression;` imports the resolved expression enum.
/// Why:
/// the model expression of a repeated element gives the type of its row item.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { Expression } from 'i-slint-compiler/expression_tree';
/// ```
use i_slint_compiler::expression_tree::Expression;

/// What:
/// `use i_slint_compiler::langtype::{Function, Type};` imports callback signatures and property types.
/// Why:
/// a binding is written as a callback handler when its target property declares a callback type,
/// and a repeated row's item is typed from its model.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { Function, Type } from 'i-slint-compiler/langtype';
/// ```
use i_slint_compiler::langtype::{
    Function,
    Type,
};

/// What:
/// `use i_slint_compiler::object_tree::{Component, ElementRc};` imports component and element records.
/// Why:
/// fields and scopes are collected from a component's root element and its children.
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
/// `use std::collections::{BTreeMap, BTreeSet};` imports sorted maps and sets.
/// Why:
/// field and scope names are made unique in declaration order and looked up by element address.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Map and Set, deterministic in output order.
/// ```
use std::collections::{
    BTreeMap,
    BTreeSet,
};

/// What:
/// `use std::rc::Rc;` imports the shared pointer of a compiler component.
/// Why:
/// a component context keeps the component it belongs to.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Objects are garbage collected; no reference-count type is needed.
/// ```
use std::rc::Rc;

/// What:
/// `use super::{element_ptr, names};` imports the address helper and naming helpers.
/// Why:
/// field names and state classes use the writer's naming rules.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { elementPtr, names } from './mod';
/// ```
use super::{
    element_ptr,
    names,
};

/// What:
/// `use crate::checking_what_can_be_written::list_view_delegate;` imports the ListView delegate lookup.
/// Why:
/// a ListView's repeated child starts a scope of its own and owns the row state.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { listViewDelegate } from '../checking_what_can_be_written';
/// ```
use crate::checking_what_can_be_written::list_view_delegate;

/// What:
/// `pub(super) struct ElementField` is one element's Kotlin state field inside a scope.
/// Why:
/// expressions,
/// bindings and the tree all reach an element through its written name.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type ElementField = { element: ElementRc; field: string; stateClass: string; isRoot: boolean };
/// ```
#[derive(Clone)]
pub(super) struct ElementField {
    /// The compiler element record.
    pub(super) element: ElementRc,
    /// The Kotlin field name;
    /// empty for the scope's root element,
    /// whose properties sit on the scope class.
    pub(super) field: String,
    /// The Kotlin state class of this element.
    pub(super) state_class: String,
    /// Whether this is the scope's root element.
    pub(super) is_root: bool,
    /// Distance from the scope's root element,
    /// so init callbacks can run children before parents.
    pub(super) depth: usize,
}

/// What:
/// `pub(super) enum ScopeKind` says why a scope state class exists.
/// Why:
/// a component root scope is always there,
/// while an `if` creates its scope only while true and a
/// `for` creates one scope per row place.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type ScopeKind = 'component' | 'conditional' | 'repeater';
/// ```
#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum ScopeKind {
    /// The selected component's own state class.
    Component,
    /// The state class of one element written under `if`.
    Conditional,
    /// The state class of one row written under `for`.
    Repeater,
    /// The state class of a popup's children,
    /// made only while the popup is open.
    PopupContent,
    /// The state class of a tooltip's child,
    /// made only while the tip is visible.
    TooltipContent,
}

/// What:
/// `pub(super) struct ScopeDef` describes one generated state class and its element fields.
/// Why:
/// the writer emits one state class per scope,
/// and expressions resolve element addresses through the
/// scope chain up to the component root.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type ScopeDef = {
///   ownerElement: ElementRc; kind: ScopeKind; stateClass: string; viewName: string;
///   baseClass: string; parent?: number; outerField: string;
///   fields: ElementField[]; byPtr: Map<number, number>; nested: number[];
///   stateVar: string; modelField: string; indexField: string; itemType?: Type;
/// };
/// ```
pub(super) struct ScopeDef {
    /// The element whose properties are this scope class's own root properties.
    pub(super) owner_element: ElementRc,
    /// Whether this scope is the component root,
    /// an `if` element or a `for` row.
    pub(super) kind: ScopeKind,
    /// The generated Kotlin state class name.
    pub(super) state_class: String,
    /// The generated Kotlin composable name that draws this scope's root view and children.
    pub(super) view_name: String,
    /// The Kotlin class this state class extends.
    pub(super) base_class: String,
    /// The index of the enclosing scope,
    /// or `None` for the component root scope.
    pub(super) parent: Option<usize>,
    /// The Kotlin property name holding the enclosing scope's state instance.
    pub(super) outer_field: String,
    /// The root element and every element directly owned by this scope,
    /// root first.
    pub(super) fields: Vec<ElementField>,
    /// Element address to index in `fields`.
    pub(super) by_ptr: BTreeMap<usize, usize>,
    /// Nested `if` and `for` scopes in declaration order.
    pub(super) nested: Vec<usize>,
    /// The local Kotlin variable holding this scope's state in its parent composable.
    pub(super) state_var: String,
    /// The Kotlin Prop field holding a repeated row's model item,
    /// empty for other scopes.
    pub(super) model_field: String,
    /// The Kotlin Prop field holding a repeated row's index,
    /// empty for other scopes.
    pub(super) index_field: String,
    /// The Slint type of a repeated row's item,
    /// when the model gives one.
    pub(super) item_type: Option<Type>,
    /// Whether this scope is a ListView's lazy row delegate,
    /// whose rows the list runtime builds.
    pub(super) is_list_view_delegate: bool,
}

/// What:
/// `pub(super) struct ResolvedElement` is one element found from some scope,
/// with the access chain.
/// Why:
/// bindings in a nested scope read the enclosing component's properties through the stored outer state.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type ResolvedElement = { outerChain: string[]; field: string; isRoot: boolean };
/// ```
pub(super) struct ResolvedElement {
    /// The `outer` property names walked from the reading scope up to the element's scope.
    pub(super) outer_chain: Vec<String>,
    /// The element's field name inside its own scope;
    /// empty for that scope's root.
    pub(super) field: String,
    /// Whether the element is its scope's root element.
    pub(super) is_root: bool,
}

/// What:
/// `pub(super) struct ComponentCtx` is one component's scope tree and element lookup.
/// Why:
/// every expression and binding in that component resolves elements against this table.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class ComponentCtx { componentType; scopes; scopeOfOwner; }
/// ```
/// What:
/// `pub(super) struct InlineElementState` is one generated subclass for a child element with inline properties.
/// Why:
/// a builtin's shared support state class cannot hold properties written on one instance,
/// so that instance needs a generated state class with those fields.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type InlineElementState = { stateClass: string; baseClass: string; element: ElementRc };
/// ```
pub(super) struct InlineElementState {
    /// The generated Kotlin state class name of the child element.
    pub(super) state_class: String,
    /// The support or component state class it extends.
    pub(super) base_class: String,
    /// The child element whose inline declarations become fields.
    pub(super) element: ElementRc,
}

/// What:
/// `pub(super) struct ComponentCtx` is one component's scope tree and element lookup.
/// Why:
/// every expression and binding in that component resolves elements against this table.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class ComponentCtx { componentType; scopes; scopeOfOwner; }
/// ```
pub(super) struct ComponentCtx {
    /// Every scope of this component,
    /// the root scope at index zero.
    pub(super) scopes: Vec<ScopeDef>,
    /// Repeated or conditional element address to the scope it owns.
    pub(super) scope_of_owner: BTreeMap<usize, usize>,
    /// PopupWindow element address to the content scope its children live in.
    pub(super) popup_content_of: BTreeMap<usize, usize>,
    /// Tooltip element address to the content scope its child lives in.
    pub(super) tooltip_content_of: BTreeMap<usize, usize>,
    /// Generated subclasses for child elements that declare their own properties.
    pub(super) inline_states: Vec<InlineElementState>,
}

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
    pub(super) fn new(component: &Rc<Component>) -> ComponentCtx {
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
    pub(super) fn new_root_only(component: &Rc<Component>) -> ComponentCtx {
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
    pub(super) fn lookup(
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
    pub(super) fn resolve_element(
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
    pub(super) fn scope_for_repeater_element(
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
    pub(super) fn resolve_scope_chain(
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
fn collect_child_or_scope(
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
fn add_nested_scope(
    element: &ElementRc,
    parent_scope: usize,
    component_type: &str,
    ctx: &mut ComponentCtx,
    used_scopes: &mut BTreeSet<String>,
) {
    // Read the repeated record and the base type before taking any mutable borrow.
    let (is_conditional, model_data_id, index_id, model) = {
        let borrowed = element.borrow();
        let repeated = borrowed
            .repeated
            .as_ref()
            .expect("a nested scope starts only at a repeated element");
        (
            repeated.is_conditional_element,
            repeated.model_data_id.to_string(),
            repeated.index_id.to_string(),
            repeated.model.clone(),
        )
    };
    // The base type decides the state class this scope extends.
    let base_type = element.borrow().base_type.clone();
    let base_class = if list_view_delegate(&element.borrow()).is_some() {
        // A ListView element holds its live list properties over the runtime list state.
        "ListViewElementState".to_string()
    } else {
        match &base_type {
            // A user component instance extends that component's state class.
            ElementType::Component(component) => component_state_class(component),
            // A builtin extends its support item state class.
            ElementType::Builtin(builtin) => match item_state_class(builtin.name.as_str()) {
                // A supported builtin has one Kotlin item state class.
                Some(name) => name.to_string(),
                // An unknown builtin was refused by the checker; a listing run needs no second noise line here.
                None => "Any".to_string(),
            },
            // Any other base cannot be a repeated or conditional element.
            _ => "SlintRootState".to_string(),
        }
    };
    // The written id, or a name derived from the base type, is the readable part of the scope names.
    let written_id = element.borrow().id.to_string();
    let base_name = if !written_id.is_empty() {
        names::property_field(&written_id)
    } else {
        match &base_type {
            // An unnamed component instance is named after its component type.
            ElementType::Component(component) => lower_first(&names::camel(&component.id)),
            // An unnamed builtin is named after its builtin class.
            ElementType::Builtin(builtin) => lower_first(&names::camel(builtin.name.as_str())),
            // Anything else gets a neutral name.
            _ => "element".to_string(),
        }
    };
    // Make the scope name unique among the component's generated scope names.
    let mut unique = base_name.clone();
    let mut suffix = 1usize;
    while used_scopes.contains(&unique) {
        unique = format!("{base_name}{suffix}");
        suffix += 1;
    }
    used_scopes.insert(unique.clone());
    // The generated state class and composable names of this scope.
    let view_name = format!("Scope_{component_type}_{unique}");
    let state_class = format!("{view_name}State");
    // Used names inside the new scope start with the root element's own and inherited declared properties.
    let mut used: BTreeSet<String> = BTreeSet::new();
    for name in element.borrow().property_declarations.keys() {
        used.insert(names::property_field(name));
    }
    add_inherited_property_fields(element, &mut used);
    // The property holding the enclosing scope's state; chosen so it cannot clash with a written property.
    let mut outer_field = "outer".to_string();
    let mut outer_suffix = 1usize;
    while used.contains(&outer_field) {
        outer_field = format!("outer{outer_suffix}");
        outer_suffix += 1;
    }
    used.insert(outer_field.clone());
    // The item and index Prop names of a repeated row, in the written names or neutral defaults.
    let (model_field, index_field, item_type) = if is_conditional {
        (String::new(), String::new(), None)
    } else {
        // The written item name, or `item` when the source gives none.
        let model_base = if model_data_id.is_empty() {
            "item".to_string()
        } else {
            names::property_field(&model_data_id)
        };
        let mut model_field = model_base.clone();
        let mut model_suffix = 1usize;
        while used.contains(&model_field) {
            model_field = format!("{model_base}{model_suffix}");
            model_suffix += 1;
        }
        used.insert(model_field.clone());
        // The written index name, or `index` when the source gives none.
        let index_base = if index_id.is_empty() {
            "index".to_string()
        } else {
            names::property_field(&index_id)
        };
        let mut index_field = index_base.clone();
        let mut index_suffix = 1usize;
        while used.contains(&index_field) {
            index_field = format!("{index_base}{index_suffix}");
            index_suffix += 1;
        }
        used.insert(index_field.clone());
        // The item type comes from the model expression itself.
        let item_type = model_item_type(&model);
        (model_field, index_field, item_type)
    };
    // The scope root field has an empty name: root properties sit on the scope state class.
    let owner_ptr = element_ptr(element);
    let root_field = ElementField {
        element: element.clone(),
        field: String::new(),
        state_class: base_class.clone(),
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
        kind: if is_conditional {
            ScopeKind::Conditional
        } else {
            ScopeKind::Repeater
        },
        state_class,
        view_name: view_name.clone(),
        base_class,
        parent: Some(parent_scope),
        outer_field,
        fields: vec![root_field],
        by_ptr,
        nested: Vec::new(),
        state_var: lower_first(&view_name),
        model_field,
        index_field,
        item_type,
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
fn collect_field(
    element: &ElementRc,
    scope_index: usize,
    component_type: &str,
    ctx: &mut ComponentCtx,
    used_scopes: &mut BTreeSet<String>,
    used: &mut BTreeSet<String>,
    depth: usize,
) {
    // Read the base type once and derive the state class.
    let base_type = element.borrow().base_type.clone();
    let base_state_class = if list_view_delegate(&element.borrow()).is_some() {
        // A ListView element holds its live list properties over the runtime list state.
        "ListViewElementState".to_string()
    } else {
        match &base_type {
            // A user component instance uses that component's state class.
            ElementType::Component(component) => component_state_class(component),
            // A builtin element uses its support item state class.
            ElementType::Builtin(builtin) => match item_state_class(builtin.name.as_str()) {
                // A supported builtin has one Kotlin item state class.
                Some(name) => name.to_string(),
                // An unknown builtin was refused by the checker; a listing run needs no second noise line here.
                None => "Any".to_string(),
            },
            // Globals and errors have no field.
            _ => return,
        }
    };
    // The written id, or a name derived from the element type.
    let written_id = element.borrow().id.to_string();
    let base_name = if !written_id.is_empty() {
        names::property_field(&written_id)
    } else {
        match &base_type {
            // An unnamed instance is named after its component type.
            ElementType::Component(component) => lower_first(&names::camel(&component.id)),
            // An unnamed builtin is named after its builtin class.
            ElementType::Builtin(builtin) => lower_first(&names::camel(builtin.name.as_str())),
            _ => "element".to_string(),
        }
    };
    // Make the field name unique inside this scope.
    let mut field = base_name.clone();
    let mut suffix = 1usize;
    while used.contains(&field) {
        field = format!("{base_name}{suffix}");
        suffix += 1;
    }
    used.insert(field.clone());
    // A child that declares its own properties gets a generated state class holding them.
    let state_class = if has_written_property_declarations(element) {
        // The generated state class name is unique across the package by component, scope and field.
        let inline_class = format!(
            "Element_{component_type}_{scope_index}_{}State",
            names::pascal(&field)
        );
        ctx.inline_states.push(InlineElementState {
            state_class: inline_class.clone(),
            base_class: base_state_class.clone(),
            element: element.clone(),
        });
        inline_class
    } else {
        base_state_class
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
        ElementType::Builtin(_) | ElementType::Component(_)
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
fn add_content_scope(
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

/// What:
/// `model_item_type(model)` returns the Slint type of one row item from a `for` model expression.
/// Why:
/// the generated row state declares a Prop for the item with that type,
/// and a count model supplies Ints.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function modelItemType(model: Expression): Type | undefined
/// ```
fn model_item_type(model: &Expression) -> Option<Type> {
    // A cast to the model type carries the real source expression inside it.
    if let Expression::Cast {
        from,
        to: Type::Model,
        ..
    } = model
    {
        return model_item_type(from);
    }
    // A code block used as a model takes the type of its last expression.
    if let Expression::CodeBlock(statements) = model {
        return statements.last().and_then(model_item_type);
    }
    // Inspect the resolved type of the model expression.
    match model.ty() {
        // A number repeats its row count times, giving each row its index.
        Type::Float32 | Type::Int32 => return Some(Type::Int32),
        // An array model gives rows of its element type.
        Type::Array(inner) => return Some((*inner).clone()),
        // An untyped model and anything else leave the item type unknown.
        _ => return None,
    }
}

/// What:
/// `is_popup_window(element)` says whether an element is Slint's builtin PopupWindow.
/// Why:
/// popup children are collected into a content scope and the popup is drawn by SlintPopupWindow.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function isPopupWindow(element: ElementRc): boolean { return element.baseType === 'PopupWindow'; }
/// ```
pub(super) fn is_popup_window(element: &ElementRc) -> bool {
    return matches!(
        &element.borrow().base_type,
        ElementType::Builtin(builtin) if builtin.name == "PopupWindow"
    );
}

/// What:
/// `is_tooltip(element)` says whether an element is Slint's builtin Tooltip.
/// Why:
/// a tooltip wraps its owner instead of taking a layout field,
/// and its child is lazy tip content.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function isTooltip(element: ElementRc): boolean { return element.baseType === 'Tooltip'; }
/// ```
pub(super) fn is_tooltip(element: &ElementRc) -> bool {
    return matches!(
        &element.borrow().base_type,
        ElementType::Builtin(builtin) if builtin.name == "Tooltip"
    );
}

/// What:
/// `lower_first(text)` lower-cases the first character of a Kotlin identifier.
/// Why:
/// an unnamed element of type `Text` becomes the field `text`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function lowerFirst(text: string): string { return text[0].toLowerCase() + text.slice(1); }
/// ```
pub(super) fn lower_first(text: &str) -> String {
    // Lower-case the first character and keep the rest.
    let mut characters = text.chars();
    let Some(first) = characters.next() else {
        return String::new();
    };
    let mut out = String::new();
    out.push(first.to_lowercase().next().unwrap_or(first));
    out.push_str(characters.as_str());
    return out;
}

/// What:
/// `item_state_class(builtin_name)` maps a builtin element class to its Kotlin support state class.
/// Why:
/// each supported element kind has one state class holding its properties.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function itemStateClass(name: string): string | undefined
/// ```
pub(super) fn item_state_class(builtin_name: &str) -> Option<&'static str> {
    // Match each supported builtin element kind.
    match builtin_name {
        // Rectangles and their compiler variants share one state class.
        "Rectangle" | "BasicBorderRectangle" | "BorderRectangle" => return Some("RectangleState"),
        // Texts of every compiler class share one state class.
        "Text" | "SimpleText" | "ComplexText" => return Some("TextState"),
        // Styled texts draw an AnnotatedString under their defaults.
        "StyledText" => return Some("StyledTextState"),
        // Pictures.
        "Image" | "ImageItem" => return Some("ImageState"),
        // Touch areas use the real touch support wrapper state.
        "TouchArea" => return Some("SlintTouchAreaElementState"),
        // Focus scopes use the real focus support wrapper state.
        "FocusScope" => return Some("SlintFocusScopeElementState"),
        // Empty placeholders.
        "Empty" => return Some("EmptyState"),
        // Box layouts are written by the layout support package.
        "HorizontalLayout" => return Some("HorizontalLayoutState"),
        "VerticalLayout" => return Some("VerticalLayoutState"),
        // Paths and their component roots share one support state class.
        "Path" => return Some("PathState"),
        // Timers hold interval, running and triggered and run through a frame-clock effect.
        "Timer" => return Some("TimerState"),
        // A ListView element holds its live list properties over the runtime list state.
        "ListView" => return Some("ListViewElementState"),
        // Flexbox layouts use the flexbox layout support.
        "FlexboxLayout" => return Some("FlexboxLayoutState"),
        // Popup windows hold their place, size, close policy and open state.
        "PopupWindow" => return Some("PopupWindowState"),
        // A Flickable element holds its live scroll properties over the runtime scroll state.
        "Flickable" => return Some("FlickableElementState"),
        // Text inputs use the text field support wrapper.
        "TextInput" => return Some("TextInputState"),
        // Windows are only component roots.
        "Window" | "WindowItem" => return Some("SlintRootState"),
        // Any other builtin was refused by the checker.
        _ => return None,
    }
}

/// What:
/// `is_path_command_element(element)` says whether an element is a Path's geometry child command.
/// Why:
/// MoveTo,
/// LineTo,
/// ArcTo,
/// CubicTo,
/// QuadraticTo and Close carry path geometry,
/// not drawn item fields.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function isPathCommandElement(element: ElementRc): boolean { return element is MoveTo | LineTo | ArcTo | CubicTo | QuadraticTo | Close; }
/// ```
pub(super) fn is_path_command_element(element: &ElementRc) -> bool {
    // Read the element's builtin class name, if it is a builtin.
    let borrowed = element.borrow();
    let ElementType::Builtin(builtin) = &borrowed.base_type else {
        return false;
    };
    // Match the six shape commands of Slint's Path element.
    return matches!(
        builtin.name.as_str(),
        "MoveTo" | "LineTo" | "ArcTo" | "CubicTo" | "QuadraticTo" | "Close"
    );
}

/// What:
/// `callback_signature(ctx, element, name)` returns the declared callback signature when a binding targets one.
/// Why:
/// a callback binding is written as a lambda assigned to the handler field,
/// not as a property binding.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function callbackSignature(element: ElementRc, name: string): Function | undefined
/// ```
pub(super) fn callback_signature(
    element: &ElementRc,
    name: &str,
) -> Option<Function> {
    // `accessible-action-*` bindings behave like callbacks the support item state declares.
    match name {
        // Default, increment and decrement actions take no arguments.
        "accessible-action-default"
        | "accessible-action-increment"
        | "accessible-action-decrement"
        | "accessible-action-expand" => {
            return Some(Function {
                return_type: Type::Void,
                args: Vec::new(),
                arg_names: Vec::new(),
            });
        }
        // Setting a value takes the new value as text.
        "accessible-action-set-value" => {
            return Some(Function {
                return_type: Type::Void,
                args: vec![Type::String],
                arg_names: vec!["value".into()],
            });
        }
        // Other names are looked up on the element.
        _ => {}
    }
    // Look the member up through the element's base chain and builtins, which gives its callback signature.
    let borrowed = element.borrow();
    let lookup = borrowed.lookup_property(name, PropertyLookupMode::ComponentLocal);
    if let Type::Callback(signature) = lookup.property_type {
        return Some((*signature).clone());
    }
    return None;
}

/// What:
/// `component_state_class(component)` maps a component instance to the support state class it uses.
/// Why:
/// Slint's std-widget ScrollView is mapped to the support ScrollView state instead of its own Kotlin class.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function componentStateClass(component: Component): string { return component.id === 'ScrollView' ? 'ScrollViewElementState' : stateClass(component.id); }
/// ```
fn component_state_class(component: &Rc<Component>) -> String {
    // The mapped ScrollView component uses the support scroll view state.
    if component.id == "ScrollView" {
        return "ScrollViewElementState".to_string();
    }
    // Slint's AboutSlint has no Compose drawing yet and takes the empty placeholder state.
    if component.id == "AboutSlint" {
        return "EmptyState".to_string();
    }
    // Every other component uses its generated state class.
    return names::state_class(&component.id);
}

/// What:
/// `has_written_property_declarations(element)` says whether a child element declares properties of its own.
/// Why:
/// only such a child needs a generated state class extending its support state class.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function hasWrittenPropertyDeclarations(element: ElementRc): boolean {
///   return [...element.propertyDeclarations.keys()].some(n => !n.includes('layoutinfo') && !n.includes('layout-info'));
/// }
/// ```
fn has_written_property_declarations(element: &ElementRc) -> bool {
    // Any non-internal written declaration needs a field on the element's state class.
    return element.borrow().property_declarations.keys().any(|name| {
        return !name.contains("layoutinfo") && !name.contains("layout-info");
    });
}

/// What:
/// `add_inherited_property_fields(element, used)` reserves property names inherited from a component base.
/// Why:
/// a repeated row's item or index field must not hide a property inherited by its state class.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function addInheritedPropertyFields(element: ElementRc, used: Set<string>): void {
///   let base = element.baseType; while (base is Component) { for (n of base.root.propertyDeclarations.keys()) used.add(camel(n)); base = base.root.baseType; }
/// }
/// ```
fn add_inherited_property_fields(
    element: &ElementRc,
    used: &mut BTreeSet<String>,
) {
    // Walk the component inheritance chain from the element's base to its root.
    let mut base_type = element.borrow().base_type.clone();
    let mut visited: BTreeSet<usize> = BTreeSet::new();
    while let ElementType::Component(component) = base_type {
        let address = Rc::as_ptr(&component) as usize;
        if !visited.insert(address) {
            break;
        }
        for name in component.root_element.borrow().property_declarations.keys() {
            used.insert(names::property_field(name));
        }
        base_type = component.root_element.borrow().base_type.clone();
    }
}
