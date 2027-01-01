//! Finds a component's default children slot and refuses slots beyond the default one.
//!
//! What:
//! a component with `@children` inserts supplied children at one parent element and index,
//! a component whose root is a builtin item takes them at the end of its root's children,
//! and a component inheriting another component takes the slot its base defines.
//! Why:
//! the writer emits one content parameter per slot-taking component,
//! and the checker refuses named slots and forwarding instead of dropping them.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! export function ownDefaultSlot(component: Component): SlotSpec | undefined
//! export function acceptedDefaultSlot(component: Component): SlotSpec | undefined
//! ```

/// What:
/// `DEFAULT_SLOT_NAME` is Slint's written name for the default children placeholder.
/// Why:
/// a component's insertion-point map is keyed by written slot names,
/// and this one is the default slot.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const DEFAULT_SLOT_NAME = '@children';
/// ```
const DEFAULT_SLOT_NAME: &str = "@children";

/// What:
/// `use i_slint_compiler::diagnostics::Spanned;` brings source locations for slot syntax nodes.
/// Why:
/// a refused named slot must name the file and line a person edits.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// interface Spanned { toSourceLocation(): SourceLocation }
/// ```
use i_slint_compiler::diagnostics::Spanned;

/// What:
/// `use i_slint_compiler::element_type::ElementType;` imports the base-kind enum.
/// Why:
/// the slot kind depends on whether an element is a builtin,
/// a component instance or a global.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { ElementType } from 'i-slint-compiler/element_type';
/// ```
use i_slint_compiler::element_type::ElementType;

/// What:
/// `use i_slint_compiler::object_tree::{Component, ElementRc};` imports component and element records.
/// Why:
/// the slot lookup follows component bases and reads insertion points by element pointer.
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
/// components that receive supplied children are collected once in a stable set.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Set, sorted for stable iteration.
/// ```
use std::collections::BTreeSet;

/// What:
/// `use std::rc::Rc;` imports the shared pointer every compiler component lives in.
/// Why:
/// components are passed around as `Rc<Component>`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Objects are garbage collected; no reference-count type is needed.
/// ```
use std::rc::Rc;

/// What:
/// `use crate::checking_what_can_be_written::format_location;` formats a source span as `file:line`.
/// Why:
/// a slot refusal must use the same location text as every other refusal.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { formatLocation } from './checking_what_can_be_written';
/// ```
use crate::checking_what_can_be_written::format_location;

/// What:
/// `pub(crate) struct SlotSpec` says where a component inserts supplied children.
/// Why:
/// the writer needs the parent's address,
/// its child index and whether that parent is a layout.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type SlotSpec = { parentPtr: number; insertionIndex: number; inLayout: boolean };
/// ```
#[derive(Clone)]
pub(crate) struct SlotSpec {
    /// The parent's address,
    /// compared without holding a borrow while rendering.
    pub(crate) parent_ptr: usize,
    /// The position among the parent's written children where supplied children go.
    pub(crate) insertion_index: usize,
    /// Whether the parent is a box or flexbox layout whose supplied children become cells.
    pub(crate) in_layout: bool,
}

/// What:
/// `is_layout_element(element)` says whether an element is one of the three supported layouts.
/// Why:
/// a layout slot's content lambda receives the layout's `SlintBoxScope` and its children are cells.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function isLayoutElement(element: ElementRc): boolean { return ['HorizontalLayout', 'VerticalLayout', 'FlexboxLayout'].includes(element.baseType); }
/// ```
pub(crate) fn is_layout_element(element: &ElementRc) -> bool {
    // Read the base kind without holding the borrow past this check.
    let base_type = element.borrow().base_type.clone();
    return matches!(
        base_type,
        ElementType::Builtin(builtin)
            if matches!(
                builtin.name.as_str(),
                "HorizontalLayout" | "VerticalLayout" | "FlexboxLayout"
            )
    );
}

/// What:
/// `own_written_default_slot(component)` returns the slot a written `@children` gives the component.
/// Why:
/// an explicit placeholder always takes a content parameter,
/// even when no selected screen passes children yet.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function ownWrittenDefaultSlot(component: Component): SlotSpec | undefined {
///   const cip = component.childInsertionPoints.get('@children');
///   if (!cip) return undefined;
///   return slotSpec(cip.parent, cip.insertionIndex);
/// }
/// ```
pub(crate) fn own_written_default_slot(component: &Rc<Component>) -> Option<SlotSpec> {
    // A written @children placeholder gives its exact parent and position.
    let insertion = component
        .child_insertion_points
        .borrow()
        .get(DEFAULT_SLOT_NAME)
        .map(|cip| return (cip.parent.clone(), cip.insertion_index));
    let (parent, insertion_index) = insertion?;
    // Record the parent's address and whether its children become layout cells.
    let parent_ptr = Rc::as_ptr(&parent) as usize;
    let in_layout = is_layout_element(&parent);
    return Some(SlotSpec {
        parent_ptr,
        insertion_index,
        in_layout,
    });
}

/// What:
/// `own_default_slot(component)` returns the written or implicit default slot the component itself owns.
/// Why:
/// a builtin-rooted component accepts children after its own children,
/// as Slint's inlining does.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function ownDefaultSlot(component: Component): SlotSpec | undefined {
///   const written = ownWrittenDefaultSlot(component);
///   if (written) return written;
///   if (!component.isGlobal() && isBuiltinItem(component.rootElement.baseType)) return slotSpec(component.rootElement, component.rootElement.children.length);
///   return undefined;
/// }
/// ```
pub(crate) fn own_default_slot(component: &Rc<Component>) -> Option<SlotSpec> {
    // A written @children placeholder answers first.
    if let Some(spec) = own_written_default_slot(component) {
        return Some(spec);
    }
    // A builtin item root accepts children implicitly after its written children.
    if component.is_global() {
        return None;
    }
    let root_element = component.root_element.clone();
    let accepts_implicit_children = {
        let root = root_element.borrow();
        matches!(
            &root.base_type,
            ElementType::Builtin(builtin) if !builtin.is_non_item_type
        )
    };
    if !accepts_implicit_children {
        return None;
    }
    // The implicit slot sits after every written child of the root.
    let insertion_index = root_element.borrow().children.len();
    let parent_ptr = Rc::as_ptr(&root_element) as usize;
    let in_layout = is_layout_element(&root_element);
    return Some(SlotSpec {
        parent_ptr,
        insertion_index,
        in_layout,
    });
}

/// What:
/// `has_written_default_slot_in_chain(component)` says whether the component or a base declares `@children`.
/// Why:
/// such a component always takes a content parameter,
/// even when no selected screen passes children.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function hasWrittenDefaultSlotInChain(component: Component): boolean {
///   if (component.childInsertionPoints.has('@children')) return true;
///   const base = component.rootElement.baseType;
///   return base.kind === 'component' && hasWrittenDefaultSlotInChain(base);
/// }
/// ```
pub(crate) fn has_written_default_slot_in_chain(component: &Rc<Component>) -> bool {
    // A written @children placeholder answers yes.
    if component
        .child_insertion_points
        .borrow()
        .contains_key(DEFAULT_SLOT_NAME)
    {
        return true;
    }
    // Otherwise an inherited component may declare it.
    let base_component = {
        let root = component.root_element.borrow();
        match &root.base_type {
            ElementType::Component(parent) => Some(parent.clone()),
            _ => None,
        }
    };
    if let Some(parent) = base_component {
        return has_written_default_slot_in_chain(&parent);
    }
    return false;
}

/// What:
/// `accepted_default_slot(component)` returns the slot a caller's children land in,
/// following inheritance.
/// Why:
/// a component inheriting a slot-taking base forwards supplied children to that base's slot.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function acceptedDefaultSlot(component: Component): SlotSpec | undefined {
///   const own = ownDefaultSlot(component);
///   if (own) return own;
///   const base = component.rootElement.baseType;
///   return base.kind === 'component' ? acceptedDefaultSlot(base) : undefined;
/// }
/// ```
pub(crate) fn accepted_default_slot(component: &Rc<Component>) -> Option<SlotSpec> {
    // The component's own slot answers first.
    if let Some(spec) = own_default_slot(component) {
        return Some(spec);
    }
    // A component inheriting another component takes that component's slot.
    let base_component = {
        let root = component.root_element.borrow();
        match &root.base_type {
            ElementType::Component(parent) => Some(parent.clone()),
            _ => None,
        }
    };
    if let Some(parent) = base_component {
        return accepted_default_slot(&parent);
    }
    return None;
}

/// What:
/// `components_that_receive_children(components)` lists components called with children in the selected trees.
/// Why:
/// only those builtin-rooted components need a content parameter for their implicit slot.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function componentsThatReceiveChildren(components: Component[]): Set<number> { ... }
/// ```
pub(crate) fn components_that_receive_children(components: &[Rc<Component>]) -> BTreeSet<usize> {
    // One set of component addresses that receive supplied children.
    let mut receiving: BTreeSet<usize> = BTreeSet::new();
    for component in components {
        // Walk every element of this selected component's tree.
        i_slint_compiler::object_tree::recurse_elem(
            &component.root_element,
            &(),
            &mut |element_cell, _parent| {
                // Read the base component and the children without holding a borrow during recursion.
                let (base_component, has_children) = {
                    let element = element_cell.borrow();
                    let base_component = match &element.base_type {
                        ElementType::Component(base) => Some(base.clone()),
                        _ => None,
                    };
                    (base_component, !element.children.is_empty())
                };
                let Some(first_base) = base_component else {
                    return;
                };
                if !has_children {
                    return;
                }
                // Mark the called component and every base it forwards its content to.
                let mut current = Some(first_base);
                while let Some(called_component) = current {
                    receiving.insert(Rc::as_ptr(&called_component) as usize);
                    let parent = {
                        let root = called_component.root_element.borrow();
                        match &root.base_type {
                            ElementType::Component(parent) => Some(parent.clone()),
                            _ => None,
                        }
                    };
                    current = parent;
                }
            },
        );
    }
    return receiving;
}

/// What:
/// `collect_slot_refusals(component, refusals)` refuses named slots and slot forwarding by name and line.
/// Why:
/// Slint allows named slots behind its named-slots feature,
/// and the writer only places the default `@children`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function collectSlotRefusals(component: Component, refusals: string[]): void {
///   for (const [name, node] of Object.entries(component.childInsertionPoints)) {
///     if (name !== '@children') refusals.push(`${loc(node)}: named slot \`${name}\` can't be written as Compose yet`);
///   }
/// }
/// ```
pub(crate) fn collect_slot_refusals(
    component: &Rc<Component>,
    refusals: &mut Vec<String>,
) {
    // A named insertion point or forwarding is not written by this piece.
    let insertion_points: Vec<(String, String, String)> = component
        .child_insertion_points
        .borrow()
        .iter()
        .filter(|(name, _cip)| return name.as_str() != DEFAULT_SLOT_NAME)
        .map(|(name, cip)| {
            let location = format_location(&cip.node.syntax_node().to_source_location());
            let kind = format!("{:?}", cip.node);
            return (name.to_string(), location, kind);
        })
        .collect();
    for (name, location, kind) in insertion_points {
        if kind.starts_with("SlotForwarding") {
            refusals.push(format!(
                "{location}: forwarding the named slot `{name}` can't be written as Compose yet"
            ));
        } else {
            refusals.push(format!(
                "{location}: named slot `{name}` can't be written as Compose yet"
            ));
        }
    }
    // A declared named slot has no Kotlin content parameter of its own yet.
    let declared: Vec<(String, String)> = component
        .declared_slots
        .borrow()
        .iter()
        .map(|slot| {
            let location = format_location(&slot.name_node.to_source_location());
            return (slot.name.to_string(), location);
        })
        .collect();
    for (name, location) in declared {
        refusals.push(format!(
            "{location}: named slot `{name}` can't be written as Compose yet"
        ));
    }
}
