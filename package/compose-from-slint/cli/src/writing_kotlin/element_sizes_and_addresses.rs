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
/// `use i_slint_compiler::element_type::ElementType;` imports the base-kind enum.
/// Why:
/// the parent layout check tells a component root,
/// a builtin container and its kind apart.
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
/// `source_binding_is_length(element, property)` says whether the element or a component root it inherits writes a
/// non-percent binding.
/// Why:
/// a component instance reads the length its root wrote before its first measure,
/// while a Cell override and a placed size still need only authored fixed lengths.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function sourceBindingIsLength(element: ElementRc, property: string): boolean {
///   let current = element;
///   while (current) {
///     for (const [name, cell] of current.realBindings) {
///       if (name === property && cell.fromSource && cell.expression.ty() !== Type.Percent) return true;
///     }
///     current = current.baseType.kind === 'component' ? current.baseType.component.rootElement : undefined;
///   }
///   return false;
/// }
/// ```
pub(crate) fn source_binding_is_length(
    element: &ElementRc,
    property: &str,
) -> bool {
    // Walk this element and every component root it inherits.
    let mut current = element.clone();
    loop {
        let borrowed = current.borrow();
        // Inspect every source-written binding of this element.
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
        let base = borrowed.base_type.clone();
        drop(borrowed);
        // A component instance inherits its root element's written size.
        match base {
            ElementType::Component(component) => current = component.root_element.clone(),
            _ => return false,
        }
    }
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
/// `parent_element_of(element)` returns the element whose children list holds `element`.
/// Why:
/// `width: parent.width` and `height: parent.height` fill the parent only when the reference names that parent,
/// and a child that fills its parent must not fix its own size from the parent's previous assigned size.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function parentElementOf(element: ElementRc): ElementRc | undefined { ... }
/// ```
fn parent_element_of(element: &ElementRc) -> Option<ElementRc> {
    // The component root holds the tree below it.
    let component = element.borrow().enclosing_component.upgrade()?;
    let root = component.root_element.clone();
    return find_parent_in(&root, element);
}

/// `parent_carries_fill_size(element, parent)` says whether a parent's size is one its child fills.
/// Why:
/// a component root and a touch area size from their children and a list of them;
/// filling every inner rectangle
/// from a sibling's assigned size would change layouts that already size themselves.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function parentCarriesFillSize(element: ElementRc, parent: ElementRc): boolean { ... }
/// ```
fn parent_carries_fill_size(
    element: &ElementRc,
    parent: &ElementRc,
) -> bool {
    // The component root is the box whose content sets the row or heading height.
    let component = element.borrow().enclosing_component.upgrade();
    if component.is_some_and(|enclosing| return Rc::ptr_eq(&enclosing.root_element, parent)) {
        return true;
    }
    // A touch area is the tap target whose content layout sizes the row.
    let base = parent.borrow().base_type.clone();
    return matches!(&base, ElementType::Builtin(builtin) if builtin.name == "TouchArea");
}

/// `find_parent_in(parent, target)` searches `parent`'s children for `target`.
/// Why:
/// the element tree keeps only child links,
/// so the enclosing parent is found by walking down from the component root.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function findParentIn(parent: ElementRc, target: ElementRc): ElementRc | undefined { ... }
/// ```
fn find_parent_in(
    parent: &ElementRc,
    target: &ElementRc,
) -> Option<ElementRc> {
    // Walk each direct child before descending, so the nearest parent answers first.
    let children = parent.borrow().children.clone();
    for child in &children {
        if Rc::ptr_eq(child, target) {
            return Some(parent.clone());
        }
        if let Some(found) = find_parent_in(child, target) {
            return Some(found);
        }
    }
    return None;
}

/// `fills_parent_size(element, property, parent_layout)` says whether an element fills its parent on one axis.
/// Why:
/// a child written `width: parent.width` or `height: parent.height` takes the parent's final size by filling it,
/// so a content-driven parent in a list grows with its content instead of being fixed to its first assigned height;
/// the layout-slot rule also keeps such a child from capping a layout's first solve at zero.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function fillsParentSize(element: ElementRc, property: string, parentLayout?: ElementRc): boolean { ... }
/// ```
pub(crate) fn fills_parent_size(
    element: &ElementRc,
    property: &str,
    parent_layout: Option<&ElementRc>,
) -> bool {
    // The parent element whose assigned size the written `parent.width` or `parent.height` follows.
    let parent = parent_element_of(element);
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
            // A child whose written size follows the component root or its touch parent fills that parent's box.
            if parent.as_ref().is_some_and(|found| {
                return Rc::ptr_eq(found, &target) && parent_carries_fill_size(element, found);
            }) {
                return true;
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
/// `element_has_content_size(element)` says whether an element or something under it draws content that sizes a box.
/// Why:
/// a full-parent child with content keeps its content height when its parent is unbounded,
/// while a full-parent child without content is an overlay that must fill the parent's final box instead of zero.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function elementHasContentSize(element: ElementRc): boolean { ... }
/// ```
pub(crate) fn element_has_content_size(element: &ElementRc) -> bool {
    // The base kind decides whether this element itself draws content with a height.
    let base_type = element.borrow().base_type.clone();
    match &base_type {
        i_slint_compiler::element_type::ElementType::Builtin(builtin)
            if matches!(
                builtin.name.as_str(),
                "HorizontalLayout"
                    | "VerticalLayout"
                    | "FlexboxLayout"
                    | "Text"
                    | "SimpleText"
                    | "ComplexText"
                    | "StyledText"
                    | "TextInput"
                    | "Image"
                    | "ImageItem"
            ) =>
        {
            return true;
        }
        i_slint_compiler::element_type::ElementType::Component(component) => {
            // A component instance sizes from the content its own root draws.
            if element_has_content_size(&component.root_element) {
                return true;
            }
        }
        _ => {}
    }
    // A child that draws content sizes the box its parent is in.
    let children = element.borrow().children.clone();
    for child in &children {
        if element_has_content_size(child) {
            return true;
        }
    }
    return false;
}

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
/// `cell_sizes_argument(receiver, element, parent_layout)` spells the `sizes` argument of a drawn `Cell`:
/// a block that hands the sizes the child wrote to its cell.
/// Why:
/// the layout runs the block while it measures.
/// Plain arguments would be read while the screen is composed,
/// a second time beside the layout's own reading,
/// and a composition that Compose loses would leave the child at its old size.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function cellSizesArgument(receiver: string, element: ElementRc, parentLayout?: ElementRc): string {
///   return `sizes = { ${cellConstraintArguments(receiver, element, parentLayout).map(part => `this.${part}`).join('; ')} }`;
/// }
/// ```
pub(crate) fn cell_sizes_argument(
    receiver: &str,
    element: &ElementRc,
    parent_layout: Option<&ElementRc>,
) -> String {
    // One assignment to the cell for each named constraint.
    let assignments: Vec<String> = cell_constraint_arguments(receiver, element, parent_layout)
        .split(", ")
        .map(|part| return format!("this.{part}"))
        .collect();
    return format!("sizes = {{ {} }}", assignments.join("; "));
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
    // One that only follows its parent's cross size is left to the parent to solve.
    let width_fills = fills_parent_size(element, "width", parent_layout);
    let height_fills = fills_parent_size(element, "height", parent_layout);
    if source_binding_is_length(element, "width") && !width_fills {
        arguments.push(format!("width = {receiver}.width.value"))
    }
    if source_binding_is_length(element, "height") && !height_fills {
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
    // A child as large as its parent on the cross axis is stretched there,
    // also in a layout that places its children at the start:
    // nothing else gives it a size,
    // since its written one is left out.
    let parent_solves = |property: &str| {
        return parent_layout.is_none_or(|parent| {
            return is_cross_layout_base(&parent.borrow().base_type, property);
        });
    };
    if (width_fills && parent_solves("width")) || (height_fills && parent_solves("height")) {
        arguments.push("crossAxisAlignment = CrossAxisAlignment.Stretch".to_string());
        return arguments.join(", ");
    }
    // The Cell names the self-alignment parameter crossAxisAlignment.
    arguments.push(format!(
        "crossAxisAlignment = {receiver}.crossAxisSelfAlignment.value"
    ));
    return arguments.join(", ");
}
