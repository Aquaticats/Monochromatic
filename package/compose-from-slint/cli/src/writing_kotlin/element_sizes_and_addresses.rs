//! Element addresses,
//! unit bindings and the Cell arguments a layout reads from an element state.
//!
//! What:
//! `element_ptr` identifies one element cell by address,
//! `source_binding_is_percent` and `source_binding_is_length` classify a written width or height,
//! and `layout_cell` with `cell_constraint_arguments` spells a layout child's named constraints.
//! Why:
//! every writer module compares element addresses and passes the same sizes to layout cells.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // element address, binding classification and layout cell argument helpers
//! ```

/// What:
/// `use i_slint_compiler::langtype::Type;` imports Slint's resolved type enum.
/// Why:
/// a percent width or height binding is told apart from a length by its resolved type.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { Type } from 'i-slint-compiler/langtype';
/// ```
use i_slint_compiler::langtype::Type;

/// What:
/// `use i_slint_compiler::object_tree::ElementRc;` imports one element's shared compiler cell.
/// Why:
/// the cell helpers read an element's written width and constraint bindings.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { ElementRc } from 'i-slint-compiler/object_tree';
/// ```
use i_slint_compiler::object_tree::ElementRc;

/// What:
/// `use std::rc::Rc;` imports the shared-pointer type compiler elements live in.
/// Why:
/// `element_ptr` reads the cell address and identity checks compare pointers.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Objects are garbage collected; no reference-count type is needed.
/// ```
use std::rc::Rc;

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
/// `use i_slint_compiler::element_type::ElementType;` imports the base-kind enum.
/// Why:
/// the layout-info walk tells a component instance,
/// a builtin element and its kind apart.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { ElementType } from 'i-slint-compiler/element_type';
/// ```
use i_slint_compiler::element_type::ElementType;

/// What:
/// `pub(crate) fn element_ptr(element)` is the address of an element cell,
/// used as a map key.
/// Why:
/// NamedReference points to the same `Rc<RefCell<Element>>` cell,
/// so address lookup finds its Kotlin path.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function elementPtr(element: ElementRc): number { return identityHash(element); }
/// ```
pub(crate) fn element_ptr(
    element: &Rc<std::cell::RefCell<i_slint_compiler::object_tree::Element>>
) -> usize {
    // The pointer address identifies one element cell for the life of the walk.
    return Rc::as_ptr(element) as usize;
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

/// What:
/// `source_binding_is_percent(element, property)` says whether the element writes a percent binding.
/// Why:
/// a percent width or height becomes a percent cell bound rather than a fixed length.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function sourceBindingIsPercent(element: ElementRc, property: string): boolean {
///   return realBindings.some(([name, cell]) => name === property && cell.fromSource && cell.expression.ty() === Type.Percent);
/// }
/// ```
pub(crate) fn source_binding_is_percent(
    element: &ElementRc,
    property: &str,
) -> bool {
    // Inspect every source-written binding of this element.
    let borrowed = element.borrow();
    for (name, cell) in borrowed.real_bindings() {
        // Only a source binding of the named property decides.
        if name.as_str() != property {
            continue;
        }
        // Borrow the binding record for this check.
        let binding = cell.borrow();
        // A percent expression carries the unit's resolved type.
        if binding.from_source && binding.expression.ty() == Type::Percent {
            return true;
        }
    }
    return false;
}

/// What:
/// `source_binding_is_length(element, property)` says whether the element writes a non-percent binding.
/// Why:
/// only an authored fixed length is passed as a Cell width or height override.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function sourceBindingIsLength(element: ElementRc, property: string): boolean {
///   return realBindings.some(([name, cell]) => name === property && cell.fromSource && cell.expression.ty() !== Type.Percent);
/// }
/// ```
pub(crate) fn source_binding_is_length(
    element: &ElementRc,
    property: &str,
) -> bool {
    // Inspect every source-written binding of this element.
    let borrowed = element.borrow();
    for (name, cell) in borrowed.real_bindings() {
        // Only a source binding of the named property decides.
        if name.as_str() != property {
            continue;
        }
        // Borrow the binding record for this check.
        let binding = cell.borrow();
        // A non-percent source binding is a length.
        if binding.from_source && binding.expression.ty() != Type::Percent {
            return true;
        }
    }
    return false;
}

/// What:
/// `is_cross_layout_base(base_type, property)` says whether a layout base is the cross axis for that property.
/// Why:
/// a width fills the cross axis of a vertical layout and a height fills the cross axis of a horizontal one,
/// and a component whose root is a layout has the same axis.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function isCrossLayoutBase(baseType: ElementType, property: string): boolean { ... }
/// ```
fn is_cross_layout_base(
    base_type: &ElementType,
    property: &str,
) -> bool {
    match base_type {
        ElementType::Builtin(builtin)
            if builtin.name == "VerticalLayout" && property == "width" =>
        {
            return true;
        }
        ElementType::Builtin(builtin)
            if builtin.name == "HorizontalLayout" && property == "height" =>
        {
            return true;
        }
        ElementType::Component(component) => {
            return is_cross_layout_base(&component.root_element.borrow().base_type, property);
        }
        _ => return false,
    }
}

/// What:
/// `fills_parent_cross_axis(element, property, parent_layout)` says whether a layout child only fills its parent
/// on the cross axis.
/// Why:
/// a child written `width: parent.width`,
/// or `width: root.width` inside a layout slot,
/// reads the parent size the
/// layout is still solving;
/// passing that as a fixed Cell width makes the child's zero first reading cap the parent at zero.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function fillsParentCrossAxis(element: ElementRc, property: string, parentLayout?: ElementRc): boolean { ... }
/// ```
pub(crate) fn fills_parent_cross_axis(
    element: &ElementRc,
    property: &str,
    parent_layout: Option<&ElementRc>,
) -> bool {
    // The property name each parent layout owns on its cross axis.
    let borrowed = element.borrow();
    for (name, cell) in borrowed.real_bindings() {
        if name.as_str() != property {
            continue;
        }
        let binding = cell.borrow();
        if !binding.from_source {
            continue;
        }
        // Follow any cast the compiler wrapped around the property reference.
        let mut expression = &binding.expression;
        while let i_slint_compiler::expression_tree::Expression::Cast {
            from,
            ..
        } = expression
        {
            expression = from;
        }
        if let i_slint_compiler::expression_tree::Expression::PropertyReference(reference) =
            expression
            && reference.declared_name() == property
        {
            let target = reference.element();
            if std::rc::Rc::ptr_eq(&target, element) {
                continue;
            }
            let target_base = target.borrow().base_type.clone();
            let target_root_base = match &target_base {
                i_slint_compiler::element_type::ElementType::Component(component) => {
                    Some(component.root_element.borrow().base_type.clone())
                }
                _ => None,
            };
            if is_cross_layout_base(&target_base, property)
                || target_root_base
                    .as_ref()
                    .is_some_and(|base| return is_cross_layout_base(base, property))
            {
                return true;
            }
            // A child of a layout slot writing the enclosing component root's cross size fills the layout too.
            if let Some(layout_parent) = parent_layout {
                let parent_base = layout_parent.borrow().base_type.clone();
                if is_cross_layout_base(&parent_base, property) {
                    let enclosing_root = element
                        .borrow()
                        .enclosing_component
                        .upgrade()
                        .map(|component| return component.root_element.clone());
                    if enclosing_root.is_some_and(|root| return Rc::ptr_eq(&target, &root)) {
                        return true;
                    }
                }
            }
        }
    }
    return false;
}

/// What:
/// `layout_cell(field, element)` spells one child of a layout as the cell its pure info functions read.
/// Why:
/// a layout's own children and the contents a caller hands to its slot carry the same sizes.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function layoutCell(field: string, element: ElementRc): string {
///   return `SlintBoxCell(source = ${field}, ${cellConstraintArguments(field, element)})`;
/// }
/// ```
pub(crate) fn layout_cell(
    field: &str,
    element: &ElementRc,
    parent_layout: Option<&ElementRc>,
) -> String {
    // The sizes, stretch and self alignment the child wrote.
    let constraints = cell_constraint_arguments(field, element, parent_layout);
    return format!("SlintBoxCell(source = {field}, {constraints})");
}

/// What:
/// `cell_constraint_arguments(receiver, element)` spells the named Cell arguments for one child state.
/// Why:
/// the layout solver reads the child's limits,
/// stretch and self alignment from its Cell parent data.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function cellConstraintArguments(receiver: string, element: ElementRc): string {
///   const args: string[] = [];
///   if (sourceBindingIsLength(element, 'width')) args.push(`width = ${receiver}.width.value`);
///   if (sourceBindingIsLength(element, 'height')) args.push(`height = ${receiver}.height.value`);
///   for (const field of ['crossAxisAlignment', 'minWidth', ...]) args.push(`${field} = ${receiver}.${field}.value`);
///   return args.join(', ');
/// }
/// ```
pub(crate) fn cell_constraint_arguments(
    receiver: &str,
    element: &ElementRc,
    parent_layout: Option<&ElementRc>,
) -> String {
    // One named argument per written constraint, read from the child's state.
    let mut arguments: Vec<String> = Vec::new();
    // A written fixed width or height is an explicit override, never a zero default.
    if source_binding_is_length(element, "width")
        && !fills_parent_cross_axis(element, "width", parent_layout)
    {
        arguments.push(format!("width = {receiver}.width.value"))
    }
    if source_binding_is_length(element, "height")
        && !fills_parent_cross_axis(element, "height", parent_layout)
    {
        arguments.push(format!("height = {receiver}.height.value"))
    }
    // Every stretch, bound and alignment property reaches the cell from its state.
    for field in [
        "minWidth",
        "maxWidth",
        "preferredWidth",
        "minHeight",
        "maxHeight",
        "preferredHeight",
        "horizontalStretch",
        "verticalStretch",
        "widthPercent",
        "heightPercent",
    ] {
        arguments.push(format!("{field} = {receiver}.{field}.value"));
    }
    // The Cell names the self-alignment parameter crossAxisAlignment.
    arguments.push(format!(
        "crossAxisAlignment = {receiver}.crossAxisSelfAlignment.value"
    ));
    return arguments.join(", ");
}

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
