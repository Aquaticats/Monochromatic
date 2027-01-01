//! Chooses the components and globals one generator run writes.
//!
//! What:
//! it turns `--component` and the root document's exports into the root components,
//! then follows every component instance and every global property reference to the set the writer emits.
//! Why:
//! one file holds one composable per written component it reaches,
//! and a global referenced by an expression needs its object in the same file.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! export function select(read: ReadSlint, options: GeneratorOptions): Rc<Component>[]
//! ```

/// What:
/// `use i_slint_compiler::element_type::ElementType;` imports the base-kind enum of an element.
/// Why:
/// selection follows a component's base chain to find every component and global a screen reaches.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { ElementType } from 'i-slint-compiler/element_type';
/// ```
use i_slint_compiler::element_type::ElementType;

/// What:
/// `use i_slint_compiler::expression_tree::{Callable, Expression};` imports the callable and expression records.
/// Why:
/// selection inspects each binding expression to find component instances and global references it reaches.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { Callable, Expression } from 'i-slint-compiler/expression_tree';
/// ```
use i_slint_compiler::expression_tree::{
    Callable,
    Expression,
};
/// What:
/// `use i_slint_compiler::object_tree::Component;` imports one component's early record.
/// Why:
/// selection returns the reachable components as `Rc<Component>` for the checker and the writer.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { Component } from 'i-slint-compiler/object_tree';
/// ```
use i_slint_compiler::object_tree::Component;

/// What:
/// `use std::rc::Rc;` imports the reference-counted pointer every compiler component lives in.
/// Why:
/// selected components are shared between the selection list and the writer.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Objects are garbage collected; no reference-count type is needed.
/// ```
use std::rc::Rc;

/// What:
/// `use crate::GeneratorOptions;` imports the command line's option record.
/// Why:
/// selection needs the requested component name.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { GeneratorOptions } from './lib';
/// ```
use crate::GeneratorOptions;

/// What:
/// `use crate::reading_a_slint_file::ReadSlint;` imports the raw loader wrapper.
/// Why:
/// components are looked up in the early documents of the root file and its imports.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { ReadSlint } from './reading_a_slint_file';
/// ```
use crate::reading_a_slint_file::ReadSlint;

/// What:
/// `pub fn select(read, options) -> Result<Vec<Rc<Component>>, String>` returns the root components,
/// every user component they instantiate and every global they reference.
/// Why:
/// the checker and the writer both walk exactly this set,
/// so they never disagree about the output.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export function select(read: ReadSlint, options: GeneratorOptions): Rc<Component>[]
/// ```
pub fn select(
    read: &ReadSlint,
    options: &GeneratorOptions,
) -> Result<Vec<Rc<Component>>, String> {
    // Every non-library component in every loaded early document, in a stable order.
    let mut library: Vec<Rc<Component>> = Vec::new();
    // Walk the documents sorted by path text so selection is deterministic.
    let mut documents = read.all_documents();
    documents.sort_by_key(|(path, _document)| return path.to_string());
    for (path, document) in documents {
        // Builtin style documents hold Slint's own widgets, which this generator replaces or maps itself.
        if path.is_builtin() {
            continue;
        }
        for component in &document.inner_components {
            // Style-library components are never written.
            if component.from_library.get() {
                continue;
            }
            // Record each component once by pointer identity.
            if !library
                .iter()
                .any(|found| return Rc::ptr_eq(found, component))
            {
                library.push(component.clone());
            }
        }
    }
    // A heading component named by `--heading` must be a component some loaded file declares.
    if let Some(heading) = &options.heading_component
        && !library
            .iter()
            .any(|component| return component.id == *heading)
    {
        return Err(format!(
            "{}: no component named `{}` is declared for --heading by this file",
            options.slint_file.display(),
            heading
        ));
    }
    // The selected roots, in the order the options ask for.
    let mut roots: Vec<Rc<Component>> = Vec::new();
    // Walk each requested component name; `*` expands to the root file's exported components.
    for requested in &options.components {
        if requested == "*" {
            // `*` selects every exported non-global component of the root file.
            let root_document = read.root_document().ok_or_else(|| {
                return format!(
                    "{}: the compiler returned no early document",
                    options.slint_file.display()
                );
            })?;
            let mut exported: Vec<Rc<Component>> = Vec::new();
            for root in root_document.exported_roots() {
                if !root.is_global() {
                    exported.push(root);
                }
            }
            // A root file with no exported component falls back to every component it declares.
            if exported.is_empty() {
                for component in &root_document.inner_components {
                    if !component.is_global() && !component.from_library.get() {
                        exported.push(component.clone());
                    }
                }
            }
            for root in exported {
                if !roots.iter().any(|found| return Rc::ptr_eq(found, &root)) {
                    roots.push(root);
                }
            }
        } else {
            // An explicit component name may be private or exported, in the root file or an import.
            let found = library
                .iter()
                .find(|component| return component.id == *requested);
            let Some(component) = found else {
                return Err(format!(
                    "{}: no component named `{}` is declared by this file",
                    options.slint_file.display(),
                    requested
                ));
            };
            if !roots
                .iter()
                .any(|existing| return Rc::ptr_eq(existing, component))
            {
                roots.push(component.clone());
            }
        }
    }
    // The output set: roots first, then every component and global they reach.
    let mut selected: Vec<Rc<Component>> = Vec::new();
    // The queue of components whose trees and expressions still need scanning.
    let mut queue: Vec<Rc<Component>> = Vec::new();
    for root in roots {
        if !selected.iter().any(|found| return Rc::ptr_eq(found, &root)) {
            selected.push(root.clone());
            queue.push(root);
        }
    }
    // The component names the app draws itself, whose bodies are not walked for selection.
    let app_drawn_ids: std::collections::BTreeSet<String> =
        options.app_drawn_components.iter().cloned().collect();
    // Scan until no newly found component or global is left.
    while let Some(component) = queue.pop() {
        // An app-drawn component's body is not written, so its children add no declaration.
        let skip_children = app_drawn_ids.contains(component.id.as_str());
        // Walk the component's element tree for component instances and base components.
        scan_element(
            &component.root_element,
            &library,
            &mut selected,
            &mut queue,
            skip_children,
        );
        // Walk every root binding expression for globals or component instances it reads.
        scan_element_expressions(
            &component.root_element,
            &library,
            &mut selected,
            &mut queue,
            skip_children,
        );
        // Walk base components in the inheritance chain, which hold inherited bindings.
        let mut base_element = {
            let root = component.root_element.borrow();
            match &root.base_type {
                ElementType::Component(base) => Some(base.clone()),
                _ => None,
            }
        };
        while let Some(base) = base_element {
            let base_root = base.root_element.clone();
            scan_element(&base_root, &library, &mut selected, &mut queue, false);
            scan_element_expressions(&base_root, &library, &mut selected, &mut queue, false);
            base_element = {
                let root = base_root.borrow();
                match &root.base_type {
                    ElementType::Component(next) => Some(next.clone()),
                    _ => None,
                }
            };
        }
        // Scan globals reachable from this component's expressions, now in the queue.
    }
    // Hand back the components and globals in selection order.
    return Ok(selected);
}

/// What:
/// `scan_element(element, library, selected, queue)` walks an element and its children.
/// Why:
/// every `Component(...)` base is a component instance or a base component the writer needs.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function scanElement(element, library, selected, queue): void
/// ```
fn scan_element(
    element: &Rc<std::cell::RefCell<i_slint_compiler::object_tree::Element>>,
    library: &[Rc<Component>],
    selected: &mut Vec<Rc<Component>>,
    queue: &mut Vec<Rc<Component>>,
    skip_children: bool,
) {
    // Read the element's base type and children, then release the borrow.
    let (base_component, children) = {
        let borrowed = element.borrow();
        let base_component = match &borrowed.base_type {
            ElementType::Component(component) => Some(component.clone()),
            _ => None,
        };
        (base_component, borrowed.children.clone())
    };
    // Add a reachable component from the library once.
    if let Some(component) = base_component
        && !component.is_global()
        && !component.from_library.get()
        // Slint's std-widget ScrollView is mapped by the generator's own support, not written from its style file.
        && component.id != "ScrollView"
        && library
            .iter()
            .any(|known| return Rc::ptr_eq(known, &component))
    {
        add_once(&component, selected, queue);
    }
    // Walk each child element unless this is an app-drawn component's unwritten body.
    if !skip_children {
        for child in children {
            scan_element(&child, library, selected, queue, false);
        }
    }
}

/// What:
/// `scan_element_expressions(element, library, selected, queue)` walks every binding expression on an element
/// and its children,
/// adding globals or component types those expressions name.
/// Why:
/// a global property read in a binding needs its Kotlin object generated in the same file.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function scanElementExpressions(element, library, selected, queue): void
/// ```
fn scan_element_expressions(
    element: &Rc<std::cell::RefCell<i_slint_compiler::object_tree::Element>>,
    library: &[Rc<Component>],
    selected: &mut Vec<Rc<Component>>,
    queue: &mut Vec<Rc<Component>>,
    skip_children: bool,
) {
    // Collect the expressions, two-way target properties and child elements before releasing the borrow.
    let (expressions, two_way_properties, children) = {
        let borrowed = element.borrow();
        let mut expressions = Vec::new();
        let mut two_way_properties = Vec::new();
        for (_name, cell) in borrowed.real_bindings() {
            let binding = cell.borrow();
            expressions.push(binding.expression.clone());
            for two_way in &binding.two_way_bindings {
                if let i_slint_compiler::expression_tree::TwoWayBinding::Property {
                    property,
                    ..
                } = two_way
                {
                    two_way_properties.push(property.clone());
                }
            }
        }
        for callbacks in borrowed.change_callbacks.values() {
            for expression in callbacks.borrow().iter() {
                expressions.push(expression.clone());
            }
        }
        (expressions, two_way_properties, borrowed.children.clone())
    };
    for property in &two_way_properties {
        add_global_of_reference(property, library, selected, queue);
    }
    for expression in expressions {
        // Every property or callable reference names an element and through it a component.
        expression.visit_recursive(&mut |node| {
            match node {
                // A property read names the element that declares that property.
                Expression::PropertyReference(reference) => {
                    add_global_of_reference(reference, library, selected, queue);
                }
                // A function or callback call names the element that declares it, where a global is not a property read.
                Expression::FunctionCall {
                    function: Callable::Callback(reference) | Callable::Function(reference),
                    ..
                } => {
                    add_global_of_reference(reference, library, selected, queue);
                }
                // Any other expression names no member to add here.
                _ => {}
            }
        });
    }
    if !skip_children {
        for child in children {
            scan_element_expressions(&child, library, selected, queue, false);
        }
    }
}

/// What:
/// `add_global_of_reference(reference, library, selected, queue)` adds the global a member reference names.
/// Why:
/// a global callback or function called by a component needs its object emitted in the same file.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function addGlobalOfReference(nr, library, selected, queue): void { const c = ownerComponent(nr.element()); if (c?.isGlobal) addOnce(c, selected, queue); }
/// ```
fn add_global_of_reference(
    reference: &i_slint_compiler::namedreference::NamedReference,
    library: &[Rc<Component>],
    selected: &mut Vec<Rc<Component>>,
    queue: &mut Vec<Rc<Component>>,
) {
    // The element holding the referenced member.
    let target = reference.element();
    // The component that owns the target element, when it still exists.
    let owner = target.borrow().enclosing_component.upgrade();
    // Only a global found in the loaded library is added.
    if let Some(component) = owner
        && component.is_global()
        && library
            .iter()
            .any(|known| return Rc::ptr_eq(known, &component))
    {
        add_once(&component, selected, queue);
    }
}

/// What:
/// `add_once(component, selected, queue)` adds a component when it is not yet selected.
/// Why:
/// cycles between components must terminate without duplicates.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function addOnce(component, selected, queue): void { if (!selected.includes(component)) { selected.push(component); queue.push(component); } }
/// ```
fn add_once(
    component: &Rc<Component>,
    selected: &mut Vec<Rc<Component>>,
    queue: &mut Vec<Rc<Component>>,
) {
    // Skip components already in the output set.
    if selected
        .iter()
        .any(|found| return Rc::ptr_eq(found, component))
    {
        return;
    }
    // Add and queue the new component.
    selected.push(component.clone());
    queue.push(component.clone());
}
