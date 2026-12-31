//! The Kotlin state field and state class of one written element.
//!
//! What:
//! it collects every element of a component's written tree into one field of the component state class,
//! under its written id or a name derived from its type,
//! and answers which Kotlin field and state class an element has.
//! Why:
//! expressions name element properties by element address,
//! and the composable names the same field when it calls an element's view.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! export function collectFields(component: Component, writer: Writer): ComponentContext
//! ```

// What: `use i_slint_compiler::element_type::ElementType;` imports the base-kind enum of elements.
// Why: the walk distinguishes builtin elements, user component instances and globals.
//
// In TS you'd write (pseudocode):
// ```ts
// import type { ElementType } from 'i-slint-compiler/element_type';
// ```
use i_slint_compiler::element_type::ElementType;

// What: `use i_slint_compiler::object_tree::{Component, ElementRc};` imports component and element records.
// Why: fields are collected from a component's root element and its children.
//
// In TS you'd write (pseudocode):
// ```ts
// import type { Component, ElementRc } from 'i-slint-compiler/object_tree';
// ```
use i_slint_compiler::object_tree::{
    Component,
    ElementRc,
};

// What: `use i_slint_compiler::langtype::{Function, Type};` imports callback signatures and property types.
// Why: a binding is written as a callback handler when its target property declares a callback type.
//
// In TS you'd write (pseudocode):
// ```ts
// import type { Function, Type } from 'i-slint-compiler/langtype';
// ```
use i_slint_compiler::langtype::{
    Function,
    Type,
};

// What: `use std::collections::{BTreeMap, BTreeSet};` imports sorted maps and sets.
// Why: field names are made unique in declaration order and looked up by element address.
//
// In TS you'd write (pseudocode):
// ```ts
// // Map and Set, deterministic in output order.
// ```
use std::collections::{
    BTreeMap,
    BTreeSet,
};

// What: `use std::rc::Rc;` imports the shared pointer of a compiler component.
// Why: a component context keeps the component it belongs to.
//
// In TS you'd write (pseudocode):
// ```ts
// // Objects are garbage collected; no reference-count type is needed.
// ```
use std::rc::Rc;

// What: `use super::{Writer, element_ptr, names};` imports the writer, address helper and naming helpers.
// Why: field names, state classes and refusals use the writer's naming rules.
//
// In TS you'd write (pseudocode):
// ```ts
// import { Writer, elementPtr, names } from './mod';
// ```
use super::{
    Writer,
    element_ptr,
    names,
};

// What: `pub(super) struct ElementField` is one element's Kotlin state field inside a component.
// Why: expressions, bindings and the tree all reach an element through its written name.
//
// In TS you'd write (pseudocode):
// ```ts
// type ElementField = { element: ElementRc; field: string; stateClass: string; isRoot: boolean };
// ```
#[derive(Clone)]
pub(super) struct ElementField {
    // The compiler element record.
    pub(super) element: ElementRc,
    // The Kotlin field name; empty for the component's root element, whose properties sit on the state class.
    pub(super) field: String,
    // The Kotlin state class of this element.
    pub(super) state_class: String,
    // Whether this is the component's root element.
    pub(super) is_root: bool,
}

// What: `pub(super) struct ComponentCtx` is one component's field table and name lookup.
// Why: every expression and binding in that component resolves elements against this table.
//
// In TS you'd write (pseudocode):
// ```ts
// class ComponentCtx { component; stateClass; baseClass; fields; byPtr; }
// ```
pub(super) struct ComponentCtx {
    // The Kotlin base class the state class extends.
    pub(super) base_class: String,
    // All elements in the component's written tree, root first.
    pub(super) fields: Vec<ElementField>,
    // Element address to index in `fields`.
    pub(super) by_ptr: BTreeMap<usize, usize>,
}

impl ComponentCtx {
    // What: `new(component, writer)` collects the root and every element beneath it into fields.
    // Why: the writer needs one stable field name per written element before emitting bindings.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // static new(component: Component, writer: Writer): ComponentCtx
    // ```
    pub(super) fn new(
        component: &Rc<Component>,
        writer: &mut Writer,
    ) -> ComponentCtx {
        // Whether this component is a global singleton.
        let is_global = component.is_global();
        // The base class: the inherited component's state class, or the support root state class.
        let base_class = match &component.root_element.borrow().base_type {
            // A component inheriting another component extends that component's state class.
            ElementType::Component(parent) => names::state_class(&parent.id),
            // Any other component inherits the root state properties.
            _ => "SlintRootState".to_string(),
        };
        // Start with the root element field.
        let mut fields: Vec<ElementField> = Vec::new();
        // Address lookup table.
        let mut by_ptr: BTreeMap<usize, usize> = BTreeMap::new();
        // Used field names start with the declared root property names so children cannot clash.
        let mut used: BTreeSet<String> = BTreeSet::new();
        for name in component.root_element.borrow().property_declarations.keys() {
            used.insert(names::property_field(name));
        }
        // Root field has an empty name: root properties are fields of the state class itself.
        let root_ptr = element_ptr(&component.root_element);
        by_ptr.insert(root_ptr, fields.len());
        fields.push(ElementField {
            element: component.root_element.clone(),
            field: String::new(),
            state_class: base_class.clone(),
            is_root: true,
        });
        // Walk every child element of the root when this is a drawn component.
        if !is_global {
            let children = component.root_element.borrow().children.clone();
            for child in children {
                collect_child(&child, writer, &mut fields, &mut by_ptr, &mut used);
            }
        }
        // Hand the assembled context back to the caller.
        return ComponentCtx {
            base_class,
            fields,
            by_ptr,
        };
    }

    // What: `lookup(element)` returns the field table entry of one element address.
    // Why: a property reference names its element by address and needs that field's Kotlin path.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // lookup(element: ElementRc): ElementField | undefined { return this.fields[this.byPtr.get(elementPtr(element))]; }
    // ```
    pub(super) fn lookup(
        &self,
        element: &ElementRc,
    ) -> Option<&ElementField> {
        // Find the index of this element address.
        let index = self.by_ptr.get(&element_ptr(element))?;
        // Return the field at that index.
        return self.fields.get(*index);
    }
}

// What: `collect_child` adds one child element and, for builtin containers, its children.
// Why: a user component instance is one field; its own tree belongs to that component's state class.
//
// In TS you'd write (pseudocode):
// ```ts
// function collectChild(element, writer, fields, byPtr, used): void
// ```
fn collect_child(
    element: &ElementRc,
    writer: &mut Writer,
    fields: &mut Vec<ElementField>,
    by_ptr: &mut BTreeMap<usize, usize>,
    used: &mut BTreeSet<String>,
) {
    // Read the base type once and derive the state class.
    let base_type = element.borrow().base_type.clone();
    let state_class = match &base_type {
        // A user component instance uses that component's state class.
        ElementType::Component(component) => names::state_class(&component.id),
        // A builtin element uses its support item state class.
        ElementType::Builtin(builtin) => match item_state_class(builtin.name.as_str()) {
            // A supported builtin has one Kotlin item state class.
            Some(name) => name.to_string(),
            // An unknown builtin was refused by the checker; refuse again here.
            None => {
                writer.refuse(format!(
                    "`{}` can't be written as Compose yet",
                    builtin.name
                ));
                "Any".to_string()
            }
        },
        // Globals and errors have no field.
        _ => return,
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
    // Make the field name unique inside this component.
    let mut field = base_name.clone();
    let mut suffix = 1usize;
    while used.contains(&field) {
        field = format!("{base_name}{suffix}");
        suffix += 1;
    }
    used.insert(field.clone());
    // Record the field and its address.
    let index = fields.len();
    by_ptr.insert(element_ptr(element), index);
    fields.push(ElementField {
        element: element.clone(),
        field,
        state_class,
        is_root: false,
    });
    // Builtin containers hold their own children; a user component's children live in its state class.
    let recurse = matches!(base_type, ElementType::Builtin(_));
    if recurse {
        let children = element.borrow().children.clone();
        for child in children {
            collect_child(&child, writer, fields, by_ptr, used);
        }
    }
}

// What: `lower_first(text)` lower-cases the first character of a Kotlin identifier.
// Why: an unnamed element of type `Text` becomes the field `text`.
//
// In TS you'd write (pseudocode):
// ```ts
// function lowerFirst(text: string): string { return text[0].toLowerCase() + text.slice(1); }
// ```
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

// What: `item_state_class(builtin_name)` maps a builtin element class to its Kotlin support state class.
// Why: each supported element kind has one state class holding its properties.
//
// In TS you'd write (pseudocode):
// ```ts
// function itemStateClass(name: string): string | undefined
// ```
pub(super) fn item_state_class(builtin_name: &str) -> Option<&'static str> {
    // Match each supported builtin element kind.
    match builtin_name {
        // Rectangles and their compiler variants share one state class.
        "Rectangle" | "BasicBorderRectangle" | "BorderRectangle" => return Some("RectangleState"),
        // Texts of every compiler class share one state class.
        "Text" | "SimpleText" | "ComplexText" => return Some("TextState"),
        // Pictures.
        "Image" | "ImageItem" => return Some("ImageState"),
        // Touch areas.
        "TouchArea" => return Some("TouchAreaState"),
        // Empty placeholders.
        "Empty" => return Some("EmptyState"),
        // Box layouts are written by the layout support package.
        "HorizontalLayout" => return Some("HorizontalLayoutState"),
        "VerticalLayout" => return Some("VerticalLayoutState"),
        // Windows are only component roots.
        "Window" | "WindowItem" => return Some("SlintRootState"),
        // Any other builtin was refused by the checker.
        _ => return None,
    }
}

// What: `callback_signature(ctx, element, name)` returns the declared callback signature when a binding targets one.
// Why: a callback binding is written as a lambda assigned to the handler field, not as a property binding.
//
// In TS you'd write (pseudocode):
// ```ts
// function callbackSignature(element: ElementRc, name: string): Function | undefined
// ```
pub(super) fn callback_signature(
    element: &ElementRc,
    name: &str,
) -> Option<Function> {
    // `accessible-action-*` bindings behave like callbacks the support item state declares.
    match name {
        // Default, increment and decrement actions take no arguments.
        "accessible-action-default"
        | "accessible-action-increment"
        | "accessible-action-decrement" => {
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
    // Inspect the element's base type.
    let base_type = element.borrow().base_type.clone();
    match base_type {
        // A builtin touch area has a no-argument clicked callback.
        ElementType::Builtin(builtin) => {
            if builtin.name == "TouchArea" && matches!(name, "clicked" | "pressed" | "released") {
                return Some(Function {
                    return_type: Type::Void,
                    args: Vec::new(),
                    arg_names: Vec::new(),
                });
            }
            return None;
        }
        // A user component looks up the callback in its own declaration chain.
        ElementType::Component(component) => return find_callback(&component, name),
        // Other bases declare no callbacks the writer writes.
        _ => return None,
    }
}

// What: `find_callback(component, name)` walks a component and its base components for a callback declaration.
// Why: `PlayerStop` inherits `activated` from `FocusStop`, so a binding on PlayerStop finds its signature there.
//
// In TS you'd write (pseudocode):
// ```ts
// function findCallback(component: Component, name: string): Function | undefined
// ```
pub(super) fn find_callback(
    component: &Rc<Component>,
    name: &str,
) -> Option<Function> {
    // Walk the inheritance chain from the component upward.
    let mut current: Option<Rc<Component>> = Some(component.clone());
    while let Some(current_component) = current {
        // Read the root element's declarations and base type.
        let (declared_type, next_base) = {
            let root = current_component.root_element.borrow();
            let declared_type = root
                .property_declarations
                .get(name)
                .map(|declaration| return declaration.property_type.clone());
            let next_base = match &root.base_type {
                ElementType::Component(base) => Some(base.clone()),
                _ => None,
            };
            (declared_type, next_base)
        };
        // A declared callback type gives the signature.
        if let Some(Type::Callback(signature)) = declared_type {
            return Some((*signature).clone());
        }
        // Continue to the base component.
        current = next_base;
    }
    // No callback declaration was found.
    return None;
}
