//! Which children count toward an element's layout info.
//!
//! What:
//! `source_binding_exists` walks written bindings through component roots,
//! `element_is_layout` and `builtin_name_of` classify an element's base kind,
//! `element_has_explicit_position` finds a written place,
//! and `element_contributes_layout_info` with its recursive helpers says whether an
//! unplaced child contributes layout info to its parent.
//! Why:
//! a parent non-layout element merges only the unplaced children Slint counts,
//! so the generated layout info matches Slint's.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // layout-info contribution helpers
//! ```

/// What:
/// `use super::element_sizes_and_addresses::element_ptr;` imports the element cell address helper.
/// Why:
/// the recursion remembers each visited element by address so no cycle can spin.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { elementPtr } from './element_sizes_and_addresses';
/// ```
use super::element_sizes_and_addresses::element_ptr;

/// What:
/// `use i_slint_compiler::element_type::ElementType;` imports the base-kind enum.
/// Why:
/// the walk tells a component instance,
/// a builtin element and its kind apart.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { ElementType } from 'i-slint-compiler/element_type';
/// ```
use i_slint_compiler::element_type::ElementType;

/// What:
/// `use i_slint_compiler::object_tree::ElementRc;` imports one element's shared compiler cell.
/// Why:
/// every helper reads an element's written properties or base kind.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { ElementRc } from 'i-slint-compiler/object_tree';
/// ```
use i_slint_compiler::object_tree::ElementRc;

/// What:
/// `use std::collections::BTreeSet;` imports the sorted set of visited element addresses.
/// Why:
/// the layout-info contribution walk checks child information recursively and must stop on a cycle.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Set, sorted by element address.
/// ```
use std::collections::BTreeSet;

/// What:
/// `use std::rc::Rc;` imports the shared-pointer type compiler elements live in.
/// Why:
/// the child-info walk compares a component root's cell with its element by pointer.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Objects are garbage collected; no reference-count type is needed.
/// ```
use std::rc::Rc;

/// What:
/// `source_binding_exists(element, names)` says whether the element or a component root it inherits
/// writes any named property in the source.
/// Why:
/// Slint decides whether a child takes part in a parent's layout info and whether it has an explicit
/// place or constraint from these written bindings.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function sourceBindingExists(element: ElementRc, names: string[]): boolean {
///   let current = element;
///   while (true) {
///     for (const [name, cell] of current.realBindings()) if (names.includes(name) && cell.fromSource) return true;
///     if (current.baseType !== 'component') return false;
///     current = current.baseType.rootElement;
///   }
/// }
/// ```
fn source_binding_exists(
    element: &ElementRc,
    names: &[&str],
) -> bool {
    // Walk this element and every component root its base type inherits.
    let mut current = element.clone();
    loop {
        let borrowed = current.borrow();
        for (name, cell) in borrowed.real_bindings() {
            if names.contains(&name.as_str()) && cell.borrow().from_source {
                return true;
            }
        }
        let base_type = borrowed.base_type.clone();
        drop(borrowed);
        match base_type {
            ElementType::Component(component) => current = component.root_element.clone(),
            _ => return false,
        }
    }
}

/// What:
/// `element_is_layout(element)` says whether the element or the component root it inherits is a box or
/// flexbox layout.
/// Why:
/// a layout already computes its own info from its cells,
/// so it gets no separate child-budget supplier.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function elementIsLayout(element: ElementRc): boolean {
///   if (element.baseType === 'HorizontalLayout' || ...) return true;
///   return element.baseType === 'component' && elementIsLayout(element.baseType.rootElement);
/// }
/// ```
pub(crate) fn element_is_layout(element: &ElementRc) -> bool {
    match &element.borrow().base_type {
        ElementType::Builtin(builtin)
            if matches!(
                builtin.name.as_str(),
                "HorizontalLayout" | "VerticalLayout" | "FlexboxLayout"
            ) =>
        {
            return true;
        }
        ElementType::Component(component) => return element_is_layout(&component.root_element),
        _ => return false,
    }
}

/// What:
/// `builtin_name_of(element)` returns the builtin name at the root of this element's inheritance chain.
/// Why:
/// Slint reports content-sized text,
/// fields,
/// pictures and lists from their builtin kind even through a
/// component that inherits them.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function builtinNameOf(element: ElementRc): string | undefined { ... }
/// ```
fn builtin_name_of(element: &ElementRc) -> Option<String> {
    // Walk component roots until a builtin element is found.
    let mut current = element.clone();
    loop {
        let borrowed = current.borrow();
        let base_type = borrowed.base_type.clone();
        drop(borrowed);
        match base_type {
            ElementType::Builtin(builtin) => return Some(builtin.name.to_string()),
            ElementType::Component(component) => current = component.root_element.clone(),
            _ => return None,
        }
    }
}

/// What:
/// `element_has_explicit_position(element)` says whether the element or a component root it inherits
/// writes `x` or `y`.
/// Why:
/// a child with a written place is left out of its parent's layout info by Slint,
/// while an unplaced
/// child's budget merges into it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function elementHasExplicitPosition(element: ElementRc): boolean { return sourceBindingExists(element, ['x', 'y']); }
/// ```
pub(crate) fn element_has_explicit_position(element: &ElementRc) -> bool {
    return source_binding_exists(element, &["x", "y"]);
}

/// What:
/// `element_contributes_layout_info(element, horizontal)` says whether a parent non-layout element
/// takes this unplaced child's budget on that axis.
/// Why:
/// Slint merges child layout info for layouts,
/// content-sized builtins,
/// elements with written axis
/// constraints and elements that have their own contributing children,
/// and skips plain leaf shapes.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function elementContributesLayoutInfo(element: ElementRc, horizontal: boolean): boolean {
///   const visited = new Set<number>();
///   return elementContributesAxis(element, horizontal, visited);
/// }
/// ```
pub(crate) fn element_contributes_layout_info(
    element: &ElementRc,
    horizontal: bool,
) -> bool {
    let mut visited = BTreeSet::new();
    return element_contributes_axis(element, horizontal, &mut visited);
}

/// What:
/// `element_contributes_axis(element, horizontal, visited)` checks one axis of a child's layout-info contribution.
/// Why:
/// the recursion through children and component roots shares one visited set so no cycle can spin.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function elementContributesAxis(element, horizontal, visited): boolean { ... }
/// ```
fn element_contributes_axis(
    element: &ElementRc,
    horizontal: bool,
    visited: &mut BTreeSet<usize>,
) -> bool {
    let address = element_ptr(element);
    if !visited.insert(address) {
        return false;
    }
    if element_is_layout(element) {
        return true;
    }
    if let Some(name) = builtin_name_of(element)
        && matches!(
            name.as_str(),
            "Text"
                | "SimpleText"
                | "ComplexText"
                | "StyledText"
                | "TextInput"
                | "Image"
                | "ImageItem"
                | "ListView"
        )
    {
        return true;
    }
    let axis_names: &[&str] = if horizontal {
        &[
            "min-width",
            "max-width",
            "preferred-width",
            "horizontal-stretch",
            "width",
        ]
    } else {
        &[
            "min-height",
            "max-height",
            "preferred-height",
            "vertical-stretch",
            "height",
        ]
    };
    if source_binding_exists(element, axis_names) {
        return true;
    }
    return element_has_child_info(element, visited);
}

/// What:
/// `element_has_child_info(element, visited)` says whether any of the element's children contributes
/// layout info to it.
/// Why:
/// Slint creates a layout-info value for a non-layout element as soon as one unplaced child contributes on
/// either axis,
/// so the element itself then contributes both axes to its own parent.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function elementHasChildInfo(element, visited): boolean { ... }
/// ```
fn element_has_child_info(
    element: &ElementRc,
    visited: &mut BTreeSet<usize>,
) -> bool {
    let children = element.borrow().children.clone();
    for child in &children {
        if element_has_explicit_position(child) {
            continue;
        }
        if let Some(child_repeated) = child.borrow().repeated.clone() {
            if child_repeated.is_listview.is_none() {
                return true;
            }
            continue;
        }
        let mut horizontal_seen = visited.clone();
        if element_contributes_axis(child, true, &mut horizontal_seen) {
            return true;
        }
        let mut vertical_seen = visited.clone();
        if element_contributes_axis(child, false, &mut vertical_seen) {
            return true;
        }
    }
    let base_type = element.borrow().base_type.clone();
    if let ElementType::Component(component) = base_type {
        let root = component.root_element.clone();
        if !Rc::ptr_eq(&root, element) && element_has_child_info(&root, visited) {
            return true;
        }
    }
    return false;
}
