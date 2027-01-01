//! Which elements have a binding that reads the place their layout gave them,
//! or their place in the window.
//!
//! What:
//! `collect_layout_place_readers` lists the elements of a component whose `x` or `y` is read,
//! `element_reads_layout_place` answers for one element through the components it inherits,
//! `element_place_bindings_read_layout_place` says whether an element is placed by such a read,
//! and `absolute_position_reader_elements` lists the elements whose place in the window is read or watched.
//! Why:
//! only an element whose place is read records it,
//! so every other element of a layout writes nothing.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // layout-place read helpers
//! ```

/// What:
/// `use super::element_sizes_and_addresses::element_ptr;` imports the element cell address helper.
/// Why:
/// an element whose place is read is remembered by its address.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { elementPtr } from './element_sizes_and_addresses';
/// ```
use super::element_sizes_and_addresses::element_ptr;

/// What:
/// `use i_slint_compiler::element_type::ElementType;` imports the base-kind enum.
/// Why:
/// a read of an instance's place can stand in the component it inherits.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { ElementType } from 'i-slint-compiler/element_type';
/// ```
use i_slint_compiler::element_type::ElementType;

/// What:
/// `use super::element::ComponentCtx;` imports the component scope table.
/// Why:
/// the absolute-position reader scan visits every element field of every scope.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { ComponentCtx } from './element';
/// ```
use super::element::ComponentCtx;

/// What:
/// `use i_slint_compiler::expression_tree::Expression;` imports Slint's expression record.
/// Why:
/// the scan walks each expression tree for a read of `absolute-position`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { Expression } from 'i-slint-compiler/expression_tree';
/// ```
use i_slint_compiler::expression_tree::Expression;

/// What:
/// `use i_slint_compiler::langtype::Type;` imports Slint's resolved type enum.
/// Why:
/// a width or height in percent is solved by the layout and reads no place.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { Type } from 'i-slint-compiler/langtype';
/// ```
use i_slint_compiler::langtype::Type;

/// What:
/// `use i_slint_compiler::object_tree::{Component, ElementRc};` imports one written component and one element's
/// shared compiler cell.
/// Why:
/// the walk visits every element of a component and of the components it inherits.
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
/// `use std::collections::BTreeSet;` imports the sorted set of element addresses.
/// Why:
/// it holds the elements whose place is read,
/// and the ones a walk has visited.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Set, sorted by element address.
/// ```
use std::collections::BTreeSet;

/// What:
/// `use std::rc::Rc;` imports the shared-pointer type compiler components live in.
/// Why:
/// a component is handed on without copying it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Objects are garbage collected; no reference-count type is needed.
/// ```
use std::rc::Rc;

/// What:
/// `element_place_bindings_read_layout_place(element)` says whether an element's own x,
/// y,
/// width or height binding
/// reads the x or y of a layout child.
/// Why:
/// such a placement reads a layout place in Compose's layout phase instead of composing the whole screen again.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function elementPlaceBindingsReadLayoutPlace(element: ElementRc): boolean {
///   let current = element;
///   while (current) {
///     for (const [name, cell] of current.bindings) {
///       if (!['x','y','width','height'].includes(name) || !cell.fromSource) continue;
///       if (name === 'width' || name === 'height') { if (cell.expression.type === 'percent') return false; }
///       let found = false;
///       cell.expression.visit_recursive(node => {
///         if (node.kind === 'PropertyReference' && (node.name === 'x' || node.name === 'y') && node.element.childOfLayout) found = true;
///       });
///       if (found) return true;
///     }
///     current = current.baseType.kind === 'component' ? current.baseType.component.rootElement : undefined;
///   }
///   return false;
/// }
/// ```
pub(crate) fn element_place_bindings_read_layout_place(element: &ElementRc) -> bool {
    let mut current = element.clone();
    let mut visited = BTreeSet::new();
    loop {
        if !visited.insert(element_ptr(&current)) {
            return false;
        }
        let borrowed = current.borrow();
        for (name, cell) in borrowed.real_bindings() {
            if !matches!(name.as_str(), "x" | "y" | "width" | "height") {
                continue;
            }
            let binding = cell.borrow();
            if !binding.from_source {
                continue;
            }
            if (name.as_str() == "width" || name.as_str() == "height")
                && binding.expression.ty() == Type::Percent
            {
                return false;
            }
            let mut found = false;
            binding.expression.visit_recursive(&mut |node| {
                if let Expression::PropertyReference(reference) = node {
                    let read_name = reference.declared_name();
                    if read_name.as_str() == "x" || read_name.as_str() == "y" {
                        let target = reference.element();
                        if target.borrow().child_of_layout {
                            found = true;
                        }
                    }
                }
            });
            if found {
                return true;
            }
        }
        let base = borrowed.base_type.clone();
        drop(borrowed);
        match base {
            ElementType::Component(component) => {
                current = component.root_element.clone();
            }
            _ => return false,
        }
    }
}

/// What:
/// `scan_expression_place_reads(expression, readers)` adds every element whose `x` or `y` an expression reads.
/// Why:
/// a layout cell reports its place only when some binding,
/// callback or state actually reads that place.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function scanExpressionPlaceReads(expression: Expression, readers: Set<number>): void {
///   expression.visit_recursive(node => {
///     if (node.kind === 'PropertyReference' && (node.name === 'x' || node.name === 'y')) readers.add(pointer(node.element));
///   });
/// }
/// ```
fn scan_expression_place_reads(
    expression: &Expression,
    readers: &mut BTreeSet<usize>,
) {
    expression.visit_recursive(&mut |node| {
        if let Expression::PropertyReference(reference) = node {
            let name = reference.declared_name();
            if name.as_str() == "x" || name.as_str() == "y" {
                readers.insert(element_ptr(&reference.element()));
            }
        }
    });
}

/// What:
/// `scan_element_place_reads(element, readers)` adds the targets of every `x` or `y` read in one element's bindings,
/// changed callbacks and states.
/// Why:
/// one element's source expressions are where a reading binding,
/// click handler or state condition lives.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function scanElementPlaceReads(element: Element, readers: Set<number>): void {
///   for (const binding of element.bindings) if (binding.fromSource) scanExpressionPlaceReads(binding.expression, readers);
///   for (const callbacks of element.changeCallbacks) for (const expression of callbacks) scanExpressionPlaceReads(expression, readers);
///   for (const state of element.states) { if (state.condition) scanExpressionPlaceReads(state.condition, readers); for (const change of state.propertyChanges) scanExpressionPlaceReads(change.expression, readers); }
/// }
/// ```
fn scan_element_place_reads(
    element: &i_slint_compiler::object_tree::Element,
    readers: &mut BTreeSet<usize>,
) {
    for (_name, cell) in element.real_bindings() {
        let binding = cell.borrow();
        if !binding.from_source {
            continue;
        }
        scan_expression_place_reads(&binding.expression, readers);
    }
    for callbacks in element.change_callbacks.values() {
        for expression in callbacks.borrow().iter() {
            scan_expression_place_reads(expression, readers);
        }
    }
    for state in &element.states {
        if let Some(condition) = state.condition.as_ref() {
            scan_expression_place_reads(condition, readers);
        }
        for (_reference, expression, _node) in &state.property_changes {
            scan_expression_place_reads(expression, readers);
        }
    }
}

/// What:
/// `collect_layout_place_readers(component)` collects every element in one component whose `x` or `y` is read.
/// Why:
/// a layout cell for such an element updates its state place;
/// a cell whose place nobody reads passes no callback.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function collectLayoutPlaceReaders(component: Component): Set<number> {
///   const readers = new Set<number>();
///   recurseElem(component.rootElement, element => scanElementPlaceReads(element, readers));
///   return readers;
/// }
/// ```
pub(crate) fn collect_layout_place_readers(component: &Rc<Component>) -> BTreeSet<usize> {
    let mut readers = BTreeSet::new();
    i_slint_compiler::object_tree::recurse_elem(
        &component.root_element,
        &(),
        &mut |element_cell, _| {
            scan_element_place_reads(&element_cell.borrow(), &mut readers);
        },
    );
    return readers;
}

/// What:
/// `component_reads_root_place(component)` says whether a component's own expressions read its root element's `x` or
/// `y`,
/// following inherited components.
/// Why:
/// a component instance placed in a parent layout needs its place updated when the component's own bindings read it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function componentReadsRootPlace(component: Component): boolean {
///   const roots = new Set<number>(); const chain: Component[] = []; let current = component;
///   while (current) { if (!roots.add(pointer(current.rootElement))) break; chain.push(current);
///     current = current.rootElement.baseType.kind === 'component' ? current.rootElement.baseType.component : undefined; }
///   const readers = new Set<number>(); for (const c of chain) recurseElem(c.rootElement, e => scanElementPlaceReads(e, readers));
///   return [...readers].some(pointer => roots.has(pointer));
/// }
/// ```
fn component_reads_root_place(component: &Rc<Component>) -> bool {
    let mut roots = BTreeSet::new();
    let mut chain: Vec<Rc<Component>> = Vec::new();
    let mut current: Option<Rc<Component>> = Some(component.clone());
    while let Some(entry) = current {
        if !roots.insert(element_ptr(&entry.root_element)) {
            break;
        }
        let next = match &entry.root_element.borrow().base_type {
            ElementType::Component(parent) => Some(parent.clone()),
            _ => None,
        };
        chain.push(entry);
        current = next;
    }
    let mut readers = BTreeSet::new();
    for entry in &chain {
        i_slint_compiler::object_tree::recurse_elem(
            &entry.root_element,
            &(),
            &mut |element_cell, _| {
                scan_element_place_reads(&element_cell.borrow(), &mut readers);
            },
        );
    }
    for pointer in &readers {
        if roots.contains(pointer) {
            return true;
        }
    }
    return false;
}

/// What:
/// `element_reads_layout_place(element, readers)` says whether any binding reads this element's `x` or `y`.
/// Why:
/// the generator passes a place callback to a layout cell only when the cell's place is read.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function elementReadsLayoutPlace(element: ElementRc, readers: Set<number>): boolean {
///   if (readers.has(pointer(element))) return true;
///   return element.baseType.kind === 'component' && componentReadsRootPlace(element.baseType.component);
/// }
/// ```
pub(crate) fn element_reads_layout_place(
    element: &ElementRc,
    readers: &BTreeSet<usize>,
) -> bool {
    if readers.contains(&element_ptr(element)) {
        return true;
    }
    let base_type = element.borrow().base_type.clone();
    if let ElementType::Component(component) = base_type {
        return component_reads_root_place(&component);
    }
    return false;
}

/// What:
/// `absolute_position_reader_elements(ctx)` collects every element whose written code reads `absolute-position` or watches it change.
/// Why:
/// only those elements need their window place recorded on every layout pass.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function absolutePositionReaderElements(ctx: ComponentCtx): Set<number> { ... }
/// ```
pub(crate) fn absolute_position_reader_elements(ctx: &ComponentCtx) -> BTreeSet<usize> {
    // The elements whose place the written code can notice.
    let mut readers: BTreeSet<usize> = BTreeSet::new();
    for scope in &ctx.scopes {
        for field in &scope.fields {
            // The element this state field stands for.
            let element = &field.element;
            // A changed absolute-position handler needs a notification when the place changes.
            let watches_position = element
                .borrow()
                .change_callbacks
                .contains_key("absolute-position");
            if watches_position {
                readers.insert(element_ptr(element));
            }
            // Every binding body and changed handler may read an element's absolute position.
            let mut expressions: Vec<Expression> = Vec::new();
            let borrowed = element.borrow();
            for (_name, cell) in borrowed.real_bindings() {
                expressions.push(cell.borrow().expression.clone());
            }
            for callbacks in borrowed.change_callbacks.values() {
                for expression in callbacks.borrow().iter() {
                    expressions.push(expression.clone());
                }
            }
            drop(borrowed);
            for expression in expressions {
                expression.visit_recursive(&mut |node| {
                    if let Expression::PropertyReference(reference) = node
                        && reference.declared_name() == "absolute-position"
                    {
                        readers.insert(element_ptr(&reference.element()));
                    }
                });
            }
        }
    }
    return readers;
}
