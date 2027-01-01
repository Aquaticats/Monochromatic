//! Pure naming and type preparation for child fields and nested scopes.
//!
//! What:
//! `prepare_nested_scope` computes a repeated or conditional scope's base class,
//! unique names,
//! outer field and row item and index fields,
//! `prepare_child_field` computes one child field's unique name and state class,
//! `model_item_type` types a row item,
//! and `add_inherited_property_fields` reserves inherited names.
//! Why:
//! these decisions need no recursion and stay apart from the recursive scope walk.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! function prepareNestedScope(element, componentType, usedScopes): NestedScopePreparation
//! function prepareChildField(element, componentType, scopeIndex, ctx, used): ChildFieldPreparation | undefined
//! ```

/// What:
/// `use i_slint_compiler::element_type::ElementType;` imports the base-kind enum.
/// Why:
/// a nested scope or child field's state class depends on whether its element is a builtin or a component.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { ElementType } from 'i-slint-compiler/element_type';
/// ```
use i_slint_compiler::element_type::ElementType;

/// What:
/// `use i_slint_compiler::expression_tree::Expression;` imports Slint's expression record.
/// Why:
/// a repeated row's item type is read from its model expression.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { Expression } from 'i-slint-compiler/expression_tree';
/// ```
use i_slint_compiler::expression_tree::Expression;

/// What:
/// `use i_slint_compiler::langtype::Type;` imports Slint's resolved type enum.
/// Why:
/// a repeated row's item type comes from its model's resolved type.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { Type } from 'i-slint-compiler/langtype';
/// ```
use i_slint_compiler::langtype::Type;

/// What:
/// `use i_slint_compiler::object_tree::{Component, ElementRc};` imports component and element records.
/// Why:
/// preparation reads one element's repeated record,
/// base type,
/// written id and inherited component roots.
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
/// `use std::collections::BTreeSet;` imports the sorted set type.
/// Why:
/// used field and scope names stay deterministic while suffixes are chosen.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Set, sorted for stable output.
/// ```
use std::collections::BTreeSet;

/// What:
/// `use std::rc::Rc;` imports the shared pointer component records live in.
/// Why:
/// inherited property lookup walks shared component roots and tracks visited addresses.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Objects are garbage collected; no reference-count type is needed.
/// ```
use std::rc::Rc;

/// What:
/// `use super::kinds::{item_state_class, lower_first};` imports builtin state class and naming helpers.
/// Why:
/// a builtin child extends its support state class and unnamed elements take a lowercase field name.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { itemStateClass, lowerFirst } from './kinds';
/// ```
use super::kinds::{
    item_state_class,
    lower_first,
};

/// What:
/// `use super::scope_types::{ComponentCtx, InlineElementState};` imports scope table records.
/// Why:
/// a child with inline properties registers its generated state class in the component context.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { ComponentCtx, InlineElementState } from './scope_types';
/// ```
use super::scope_types::{
    ComponentCtx,
    InlineElementState,
};

/// What:
/// `use crate::checking_what_can_be_written::list_view_delegate;` imports the ListView delegate lookup.
/// Why:
/// a ListView element uses the list support state class instead of a plain builtin state.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { listViewDelegate } from '../../checking_what_can_be_written';
/// ```
use crate::checking_what_can_be_written::list_view_delegate;

/// What:
/// `use super::super::names;` imports Kotlin name helpers.
/// Why:
/// property,
/// scope and field names are spelled as Kotlin identifiers from written names.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as names from '../names';
/// ```
use super::super::names;

/// What:
/// `struct PreparedNestedScope` is everything `add_nested_scope` needs before appending its scope.
/// Why:
/// the naming and field choices happen without recursive calls so the recursive walk stays separate.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type PreparedNestedScope = { isConditional: boolean; baseClass: string; viewName: string; stateClass: string; used: Set<string>; outerField: string; modelField: string; indexField: string; itemType?: Type };
/// ```
pub(crate) struct PreparedNestedScope {
    /// Whether this repeated element is an `if` element rather than a `for` row.
    pub(crate) is_conditional: bool,
    /// The Kotlin state class this scope extends.
    pub(crate) base_class: String,
    /// The generated composable name that draws this scope.
    pub(crate) view_name: String,
    /// The generated Kotlin state class name.
    pub(crate) state_class: String,
    /// Used names inside the new scope,
    /// including the outer field and row fields.
    pub(crate) used: BTreeSet<String>,
    /// The Kotlin property name holding the enclosing scope's state instance.
    pub(crate) outer_field: String,
    /// The Kotlin Prop field holding a repeated row's model item.
    pub(crate) model_field: String,
    /// The Kotlin Prop field holding a repeated row's index.
    pub(crate) index_field: String,
    /// The Slint type of a repeated row's item.
    pub(crate) item_type: Option<Type>,
}

/// What:
/// `state_class_for_base(element, base_type)` maps one element and its base type to its state class.
/// Why:
/// a ListView,
/// user component and builtin each extend a different support or generated state class.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function stateClassForBase(element: ElementRc, baseType: ElementType): string | undefined
/// ```
fn state_class_for_base(
    element: &ElementRc,
    base_type: &ElementType,
) -> Option<String> {
    return if list_view_delegate(&element.borrow()).is_some() {
        // A ListView element holds its live list properties over the runtime list state.
        Some("ListViewElementState".to_string())
    } else {
        match base_type {
            // A user component instance uses that component's state class.
            ElementType::Component(component) => Some(component_state_class(component)),
            // A builtin element uses its support item state class.
            ElementType::Builtin(builtin) => match item_state_class(builtin.name.as_str()) {
                // A supported builtin has one Kotlin item state class.
                Some(name) => Some(name.to_string()),
                // An unknown builtin was refused by the checker; a listing run needs no second noise line here.
                None => Some("Any".to_string()),
            },
            // Globals and errors have no state field.
            _ => None,
        }
    };
}

/// What:
/// `element_base_name(element, base_type)` names a field or scope from its written id or type.
/// Why:
/// a written id stays readable while an unnamed element still gets a stable Kotlin name.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function elementBaseName(element: ElementRc, baseType: ElementType): string
/// ```
fn element_base_name(
    element: &ElementRc,
    base_type: &ElementType,
) -> String {
    // The written id, or a name derived from the base type, is the readable part of the name.
    let written_id = element.borrow().id.to_string();
    return if !written_id.is_empty() {
        names::property_field(&written_id)
    } else {
        match base_type {
            // An unnamed component instance is named after its component type.
            ElementType::Component(component) => lower_first(&names::camel(&component.id)),
            // An unnamed builtin is named after its builtin class.
            ElementType::Builtin(builtin) => lower_first(&names::camel(builtin.name.as_str())),
            // Anything else gets a neutral name.
            _ => "element".to_string(),
        }
    };
}

/// What:
/// `make_unique_name(base_name, used)` appends a numeric suffix until the name is unused,
/// records it in `used` and returns it.
/// Why:
/// fields and scopes in one component need distinct Kotlin identifiers.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function makeUniqueName(baseName: string, used: Set<string>): string { ... }
/// ```
pub(crate) fn make_unique_name(
    base_name: &str,
    used: &mut BTreeSet<String>,
) -> String {
    let mut unique = base_name.to_string();
    let mut suffix = 1usize;
    while used.contains(&unique) {
        unique = format!("{base_name}{suffix}");
        suffix += 1;
    }
    used.insert(unique.clone());
    return unique;
}

/// What:
/// `prepare_nested_scope(element, component_type, used_scopes)` computes a nested scope's names and fields.
/// Why:
/// a repeated or conditional scope needs its base class,
/// item and index fields and outer field before its ScopeDef is appended.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function prepareNestedScope(element, componentType, usedScopes): PreparedNestedScope
/// ```
pub(crate) fn prepare_nested_scope(
    element: &ElementRc,
    component_type: &str,
    used_scopes: &mut BTreeSet<String>,
) -> PreparedNestedScope {
    // Read the repeated record before taking any mutable borrow.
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
    let base_class = state_class_for_base(element, &base_type)
        .unwrap_or_else(|| return "SlintRootState".to_string());
    // The readable name and then the unique scope name of this scope.
    let base_name = element_base_name(element, &base_type);
    let unique = make_unique_name(&base_name, used_scopes);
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
    let outer_field = make_unique_name("outer", &mut used);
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
        let model_field = make_unique_name(&model_base, &mut used);
        // The written index name, or `index` when the source gives none.
        let index_base = if index_id.is_empty() {
            "index".to_string()
        } else {
            names::property_field(&index_id)
        };
        let index_field = make_unique_name(&index_base, &mut used);
        // The item type comes from the model expression itself.
        let item_type = model_item_type(&model);
        (model_field, index_field, item_type)
    };
    return PreparedNestedScope {
        is_conditional,
        base_class,
        view_name,
        state_class,
        used,
        outer_field,
        model_field,
        index_field,
        item_type,
    };
}

/// What:
/// `prepare_child_field(element, component_type, scope_index, ctx, used)` computes one child field's
/// unique name and state class,
/// registering any inline state class in `ctx`.
/// Why:
/// a child element becomes one field of its scope unless its type has no field.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function prepareChildField(element, componentType, scopeIndex, ctx, used): [field: string, baseType: ElementType, stateClass: string] | undefined
/// ```
pub(crate) fn prepare_child_field(
    element: &ElementRc,
    component_type: &str,
    scope_index: usize,
    ctx: &mut ComponentCtx,
    used: &mut BTreeSet<String>,
) -> Option<(String, ElementType, String)> {
    // Read the base type once and derive the state class.
    let base_type = element.borrow().base_type.clone();
    let base_state_class = state_class_for_base(element, &base_type)?;
    // The written id, or a name derived from the element type, becomes the unique field name.
    let base_name = element_base_name(element, &base_type);
    let field = make_unique_name(&base_name, used);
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
    return Some((field, base_type, state_class));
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
pub(crate) fn model_item_type(model: &Expression) -> Option<Type> {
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
