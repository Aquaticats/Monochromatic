//! Refuses every element kind,
//! property,
//! function or expression the writer cannot write.
//!
//! What:
//! the check walks the typed `.slint` document before the compiler lowers it,
//! so every refusal
//! carries the source location of the element or binding that caused it.
//! Why:
//! the plan says a gap stops the run with file and line,
//! with no mode that continues without it;
//! after lowering,
//! written property names and binding spans are gone.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! export function checkDocument(document: Document): void
//! ```

// What: `use i_slint_compiler::diagnostics::Spanned` imports the trait that turns a syntax node into a
// source location (`file:line`).
// Why: a refusal must carry the line of the element a person edits, and only the syntax node knows it.
//
// In TS you'd write (pseudocode):
// ```ts
// interface Spanned { toSourceLocation(): SourceLocation }
// ```
use i_slint_compiler::diagnostics::Spanned;
// What: `use i_slint_compiler::expression_tree::Expression as TreeExpression` imports the typed
// expression tree under an alias, because the low-level form has an `Expression` of its own.
// Why: the check inspects what a binding is made of and needs the typed tree's variant names.
//
// In TS you'd write (pseudocode):
// ```ts
// import type { Expression as TreeExpression } from 'i-slint-compiler/expression_tree';
// ```
use i_slint_compiler::expression_tree::Expression as TreeExpression;
// What: `use i_slint_compiler::langtype::Type` imports Slint's type enum (strings, numbers, structs,
// enums and so on).
// Why: a cast only has Kotlin text for a few target types, and the check names the rest.
//
// In TS you'd write (pseudocode):
// ```ts
// import type { Type } from 'i-slint-compiler/langtype';
// ```
use i_slint_compiler::langtype::Type;

// What: `pub const REFUSED_LAYOUTS` lists the layout element kinds the generator leaves out for now.
// Why: the owner's plan settles how layouts are read after this package; until then every layout is a
// refusal named at its line instead of a silent miss.
//
// In TS you'd write (pseudocode):
// ```ts
// const REFUSED_LAYOUTS = ['VerticalLayout', 'HorizontalLayout', 'FlexboxLayout', 'GridLayout'];
// ```
const REFUSED_LAYOUTS: &[&str] = &[
    "VerticalLayout",
    "HorizontalLayout",
    "FlexboxLayout",
    "GridLayout",
];

// What: `pub const ALLOWED_ELEMENTS` lists the builtin element kinds the writer knows, by the compiler's
// class name.
// Why: an element kind outside the list is refused with its line; only these have item classes in the
// Kotlin support files.
//
// In TS you'd write (pseudocode):
// ```ts
// const ALLOWED_ELEMENTS = ['Window', 'WindowItem', 'Rectangle', 'Text', 'SimpleText', 'Image', 'ImageItem', 'TouchArea', 'Empty'];
// ```
pub const ALLOWED_ELEMENTS: &[&str] = &[
    "Window",
    "WindowItem",
    "Rectangle",
    "BasicBorderRectangle",
    "BorderRectangle",
    "Text",
    "SimpleText",
    "ComplexText",
    "Image",
    "ImageItem",
    "TouchArea",
    "Empty",
];

// What: `pub const SUPPORTED_FUNCTIONS` names the builtin functions the writer turns into Kotlin calls.
// Why: any other builtin function is refused at its call line instead of reaching the writer unknown.
//
// In TS you'd write (pseudocode):
// ```ts
// const SUPPORTED_FUNCTIONS = new Set(['ColorWithAlpha', 'ReducedMotion', ...]);
// ```
pub const SUPPORTED_FUNCTIONS: &[&str] = &[
    "ColorWithAlpha",
    "ColorBrighter",
    "ColorDarker",
    "ColorTransparentize",
    "ReducedMotion",
    "GetWindowScaleFactor",
    "GetWindowDefaultFontSize",
    "DefaultWindowTitle",
];

// What: `EXTRA_SUPPORTED` lists the names of Slint's extra builtin functions the Kotlin support files
// implement.
// Why: string and math helpers the screens use need a Kotlin function of their own.
//
// In TS you'd write (pseudocode):
// ```ts
// const EXTRA_SUPPORTED = ['Abs', 'Ceil', 'Floor', 'Round', 'Mod', ...];
// ```
pub(crate) const EXTRA_SUPPORTED: &[&str] = &[
    "Abs",
    "Ceil",
    "Floor",
    "Round",
    "Mod",
    "Sqrt",
    "Sin",
    "Cos",
    "StringCharacterCount",
    "StringIsEmpty",
    "StringReplaceAll",
    "StringToFloat",
    "StringIsFloat",
    "StringToStyledText",
    "Pow",
    "ColorMix",
];

// What: `type Refusals = Vec<String>` is the list of refusal lines collected for one document.
// Why: one run reports every gap, not only the first.
//
// In TS you'd write (pseudocode):
// ```ts
// type Refusals = string[];
// ```
type Refusals = Vec<String>;

// What: `pub fn check_document(document: &Document) -> Result<(), String>` walks every used component and
// its elements, collecting a refusal for each unsupported element, property, expression or function.
// Why: calling this once before lowering makes every gap stop the run with the file and line where it is.
//
// In TS you'd write (pseudocode):
// ```ts
// export function checkDocument(document: Document): void {
//   const refusals: string[] = [];
//   document.visitAllUsedComponents(c => recurse(c, e => checkElement(e, refusals)));
//   if (refusals.length > 0) throw new Error(refusals.join('\n'));
// }
// ```
pub fn check_document(document: &i_slint_compiler::object_tree::Document) -> Result<(), String> {
    // What: `let mut refusals: Refusals = Vec::new()` collects the refusal lines of this run.
    // Why: each found gap adds one line and the caller gets them all joined.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const refusals: string[] = [];
    // ```
    let mut refusals: Refusals = Vec::new();
    // What: `document.visit_all_used_components` calls its closure for every component the root file uses,
    // including imported user components.
    // Why: a gap inside an imported file must stop the run at that file's line.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // document.visitAllUsedComponents(component => { ... });
    // ```
    document.visit_all_used_components(|component| {
        // What: `recurse_elem_including_sub_components` walks the element tree and descends into
        // sub-components and elements of used user components.
        // Why: that is where every written element and binding appears.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // component.recurseElements(element => checkElement(element, refusals));
        // ```
        i_slint_compiler::object_tree::recurse_elem_including_sub_components(
            component,
            &(),
            &mut |element, _parent| {
                // `borrow()` lends the shared element cell for this visit.
                let element = element.borrow();
                // Check this element's kind, written properties and the expressions inside its bindings.
                check_element(&element, &mut refusals);
            },
        );
    });
    // What: `if !refusals.is_empty()` asks whether any gap was found.
    // Why: a clean document returns `Ok(())`; a gap returns the whole block of lines.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (refusals.length > 0) throw new Error(refusals.join('\n'));
    // ```
    if !refusals.is_empty() {
        // `join` puts one newline between refusal lines.
        return Err(refusals.join("\n"));
    }
    // What: `Ok(())` is the success variant: every element, property and expression is writable.
    // Why: the reader goes on to lower and write the file.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return;
    // ```
    Ok(())
}

// What: `fn check_element(element: &Element, refusals: &mut Refusals)` checks one element's kind, each
// binding written on it and each expression in those bindings.
// Why: an element is refused as a whole first; only a known element has its properties compared.
//
// In TS you'd write (pseudocode):
// ```ts
// function checkElement(element: Element, refusals: string[]): void
// ```
fn check_element(
    element: &i_slint_compiler::object_tree::Element,
    refusals: &mut Refusals,
) {
    // What: the compiler's debug info marks a lowered layout on the empty element that replaced it.
    // Why: after the compiler's passes a layout is an `Empty` item, so its kind is only known from that
    // mark; refusing here names the layout's own line.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const lowered = element.debug.find(d => d.layout !== undefined);
    // if (lowered) { refusals.push(`${loc(element)}: a layout can't be written yet`); return; }
    // ```
    if let Some(lowered) = element.debug.iter().find(|debug| debug.layout.is_some()) {
        // Name the layout as the debug record remembers it.
        let kind = format!("{:?}", lowered.layout.as_ref().unwrap());
        // Name the layout's kind and line in the refusal.
        refusals.push(format!(
            "{}: a layout (`{}`) can't be written as Compose yet",
            location_of_element(element),
            kind.split(|c: char| !c.is_alphanumeric())
                .next()
                .unwrap_or("layout")
        ));
        // Its properties belong to the layout work, so stop checking this element.
        return;
    }
    // What: `class_name` is the element's builtin class name, or a user component's id.
    // Why: the allowlists are keyed by class name; a user component has no fixed property table.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // let className: string;
    // ```
    let class_name: String = match &element.base_type {
        // What: `ElementType::Builtin(builtin)` is a compiler-provided element such as `Rectangle`.
        // Why: those are the element kinds the generator must know.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // case 'builtin': return builtin.name;
        // ```
        i_slint_compiler::element_type::ElementType::Builtin(builtin) => builtin.name.to_string(),
        // What: `ElementType::Component(component)` is an instance of a user-defined component.
        // Why: user components become composables of their own; their internals are walked by the
        // recursion above.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // case 'component': return component.id;
        // ```
        i_slint_compiler::element_type::ElementType::Component(component) => {
            // `id` is the component's name as written in the `.slint` file; `clone` copies the string.
            component.id.to_string()
        }
        // What: `ElementType::Global` and `ElementType::Interface` are global singletons' and interfaces'
        // roots, not items drawn on screen.
        // Why: their properties are global members the writer handles separately, so the item allowlists
        // do not apply to them.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // case 'global': case 'interface': return;
        // ```
        i_slint_compiler::element_type::ElementType::Global
        | i_slint_compiler::element_type::ElementType::Interface(_) => {
            // `return` skips globals and interfaces: they have no item kind and are not drawn directly.
            return;
        }
        // What: any other base type (an error placeholder) has no Kotlin text.
        // Why: it cannot be written, and its line tells the person where the file has a problem.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // default: refusals.push(`${loc}: an element of this kind can't be written yet`);
        // ```
        _ => {
            // Push the refusal at this element's source line.
            refusals.push(format!(
                "{}: an element of this kind can't be written as Compose yet",
                location_of_element(element)
            ));
            // Stop checking this element: its properties cannot be looked up without a kind.
            return;
        }
    };
    // What: a layout element is refused with a sentence naming the plan's open layout work.
    // Why: layouts are settled after this package; the refusal says so at the layout's line.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (REFUSED_LAYOUTS.includes(className)) refuse(`\`${className}\` is a layout ...`);
    // ```
    if REFUSED_LAYOUTS.contains(&class_name.as_str()) {
        // Push the layout refusal naming the class and the element's line.
        refusals.push(format!(
            "{}: `{class_name}` is a layout, and layouts can't be written as Compose yet",
            location_of_element(element)
        ));
        // A layout's own properties belong to the layout work, so nothing more is reported for it.
        return;
    }
    // What: `ListView` is refused although std-widgets compiles it to ordinary elements.
    // Why: refusing here names the app's own line rather than a line inside `std-widgets.slint`.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (className === 'ListView') refuse('`ListView` can\'t be written yet');
    // ```
    if class_name == "ListView" {
        // Push the ListView refusal at the use site's line.
        refusals.push(format!(
            "{}: `ListView` can't be written as Compose yet",
            location_of_element(element)
        ));
        // Its internals (a flickable and a repeater) belong to the list work, so stop here.
        return;
    }
    // What: `builtin` records whether the element is a compiler-provided one.
    // Why: only builtins have a property allowlist; user components declare their own members.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const builtin = element.baseType.kind === 'builtin';
    // ```
    let builtin = matches!(
        element.base_type,
        i_slint_compiler::element_type::ElementType::Builtin(_)
    );
    // What: a builtin element outside the allowlist is refused by its class name at its line.
    // Why: every allowed class has Kotlin item text; an unknown builtin would have none.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (builtin && !ALLOWED_ELEMENTS.includes(className)) refuse(`\`${className}\` can't be written yet`);
    // ```
    if builtin && !ALLOWED_ELEMENTS.contains(&class_name.as_str()) {
        // Push the element-kind refusal at the element's source line.
        refusals.push(format!(
            "{}: `{class_name}` can't be written as Compose yet",
            location_of_element(element)
        ));
        // No property table exists for this class, so its bindings are not checked one by one.
        return;
    }
    // What: `properties` is the property allowlist for a builtin element, or `None` for a user component.
    // Why: each written binding is compared against that list.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const properties = propertiesOf(element.baseType);
    // ```
    let properties = properties_of(&element.base_type);
    // What: `callbacks` is the list of builtin callback names this element class accepts.
    // Why: a callback outside the list is refused at its binding line.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const callbacks = callbacksOf(className);
    // ```
    let callbacks = callbacks_of(&class_name);
    // What: `for (name, cell) in element.bindings.real_bindings()` walks every binding the source wrote on
    // this element (the compiler stores callbacks in the same map).
    // Why: a property or callback name the writer does not know must refuse, never be dropped.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // for (const [name, cell] of element.realBindings()) { ... }
    // ```
    for (name, cell) in element.real_bindings() {
        // What: `binding = cell.borrow()` borrows the binding record to read its span and expression.
        // Why: one binding is checked at a time and the borrow ends with the loop iteration.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const binding = cell.borrow();
        // ```
        let binding = cell.borrow();
        // What: `binding.from_source` is false for bindings the compiler's own passes invented.
        // Why: only names a person wrote in the `.slint` file belong to the allowlists.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (!binding.fromSource) continue;
        // ```
        if !binding.from_source {
            // `continue` moves past a binding no file line names.
            continue;
        }
        // What: `name_str = name.as_str()` is the written property or callback name.
        // Why: it is compared with the allowlists and printed in a refusal.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const nameStr = name;
        // ```
        let name_str = name.as_str();
        // What: `allowed` records whether this written name can be written.
        // Why: names outside the tables are refused; compiler-made and user-component members are allowed.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const allowed = properties == null || properties.includes(name) || callbacks.includes(name) || element.propertyDeclarations.has(name);
        // ```
        let allowed = properties.is_none()
            || allowed_name(properties, name_str)
            || callbacks.contains(&name_str)
            || element.property_declarations.contains_key(name_str);
        // `if !allowed` pushes one refusal naming the property and its line.
        if !allowed {
            // Push the property refusal at the binding's span, or the element's line when absent.
            refusals.push(format!(
                "{}: property `{name_str}` of `{class_name}` can't be written as Compose yet",
                location_of_binding(&binding, element)
            ));
            // The expression inside an unknown property is not checked further.
            continue;
        }
        // What: `check_expression` walks the binding's expression tree.
        // Why: an expression the writer does not know must stop the run at the binding's line.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // checkExpression(binding.expression, binding.span, element, refusals);
        // ```
        check_expression(
            &binding.expression,
            binding.span.as_ref(),
            element,
            refusals,
        );
        // What: `binding.animation` is `Some` when the file wrote `animate ...` for this property.
        // Why: animation is not written yet, so it is refused at the binding's line.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (binding.animation) refuse(`animation on \`${nameStr}\` can't be written yet`);
        // ```
        if binding.animation.is_some() {
            // Both a static animation and a state transition stop the run here.
            refusals.push(format!(
                "{}: animation on `{name_str}` can't be written as Compose yet",
                location_of_binding(&binding, element)
            ));
        }
        // What: `binding.two_way_bindings` lists two-way (`<=>`) partners of this binding.
        // Why: this piece writes one-way bindings only; a two-way link would silently lose writes.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (binding.twoWayBindings.length > 0) refuse('two-way bindings can\'t be written yet');
        // ```
        if !binding.two_way_bindings.is_empty() {
            // Push one refusal per property that has a two-way partner, at its line.
            refusals.push(format!(
                "{}: two-way binding on `{name_str}` can't be written as Compose yet",
                location_of_binding(&binding, element)
            ));
        }
    }
    // What: `element.repeated` is `Some` when the element stands inside a `for` repeater.
    // Why: repeaters are not written in this piece, so the check refuses at the element's line.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (element.repeated) refuse('a `for` repeater can\'t be written yet');
    // ```
    if element.repeated.is_some() {
        // Push the repeater refusal at the repeated element's source line.
        refusals.push(format!(
            "{}: a `for` repeater can't be written as Compose yet",
            location_of_element(element)
        ));
    }
    // What: `element.states` holds the state blocks written on this element.
    // Why: states are written by the emitter, which refuses a state feature it cannot express; this
    // check adds nothing for a plain state.
    //
    // In TS you'd write (pseudocode):
    // // states are lowered and written by the emitter
    // What: `element.transitions` holds `animate ... { transition ... }` blocks.
    // Why: transitions are not written yet, so each is refused at the element's line.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // for (const transition of element.transitions) refuse('a transition can\'t be written yet');
    // ```
    for _transition in &element.transitions {
        // Push the transition refusal at the element's source line.
        refusals.push(format!(
            "{}: a transition can't be written as Compose yet",
            location_of_element(element)
        ));
    }
}

// What: `fn properties_of(base_type: &ElementType) -> Option<&'static [&'static str]>` returns the list of
// properties the writer knows for a builtin element class.
// Why: any other written property is a refusal at its line, so the output never drops a setting.
//
// In TS you'd write (pseudocode):
// ```ts
// function propertiesOf(baseType: ElementType): string[] | undefined
// ```
pub fn properties_of(
    base_type: &i_slint_compiler::element_type::ElementType
) -> Option<&'static [&'static str]> {
    // What: `if let ElementType::Builtin(builtin)` matches a compiler-provided element.
    // Why: only builtins have a fixed property table here; user components declare their own members.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (baseType.kind !== 'builtin') return undefined;
    // ```
    if let i_slint_compiler::element_type::ElementType::Builtin(builtin) = base_type {
        // `as_str()` borrows the class name as a plain string for the comparisons below.
        let name = builtin.name.as_str();
        // The window root accepts the window's own properties plus common item properties.
        if name == "Window" || name == "WindowItem" {
            // What: `Some(&WINDOW_PROPERTIES)` wraps the list for a window.
            // Why: a window's title and preferred size are Compose window settings.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // return WINDOW_PROPERTIES;
            // ```
            return Some(&WINDOW_PROPERTIES);
        }
        // Rectangles carry fill, border and corner properties.
        if name == "Rectangle" || name == "BasicBorderRectangle" || name == "BorderRectangle" {
            // What: `Some(&RECTANGLE_PROPERTIES)` wraps the rectangle property list.
            // Why: fills, borders and corner radii are what a rectangle draws.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // return RECTANGLE_PROPERTIES;
            // ```
            return Some(&RECTANGLE_PROPERTIES);
        }
        // Texts carry the character and font properties.
        if name == "Text" || name == "SimpleText" || name == "ComplexText" {
            // `Some(&TEXT_PROPERTIES)` wraps the text property list.
            return Some(&TEXT_PROPERTIES);
        }
        // Images carry the picture source and fit.
        if name == "Image" || name == "ImageItem" {
            // `Some(&IMAGE_PROPERTIES)` wraps the image property list.
            return Some(&IMAGE_PROPERTIES);
        }
        // Touch areas carry pointer state and no drawing properties.
        if name == "TouchArea" {
            // `Some(&TOUCH_AREA_PROPERTIES)` wraps the touch-area property list.
            return Some(&TOUCH_AREA_PROPERTIES);
        }
        // Empty placeholders carry only the common item properties.
        if name == "Empty" {
            // `Some(&ITEM_PROPERTIES)` wraps the common item property list.
            return Some(&ITEM_PROPERTIES);
        }
    }
    // What: `None` means the class has no property table here, so the caller refuses the element itself.
    // Why: an unknown element is already an error; the check does not also report each of its properties.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return undefined;
    // ```
    None
}

// What: `fn item_properties()` is the common property list every element class shares: place, size,
// visibility, opacity and what a screen reader hears.
// Why: one list pasted into each class table would drift; a constant is compared with itself.
//
// In TS you'd write (pseudocode):
// ```ts
// const ITEM_PROPERTIES = ['x', 'y', 'width', 'height', 'visible', 'opacity', ...] as const;
// ```
const ITEM_PROPERTY_NAMES: &[&str] = &[
    "x",
    "y",
    "width",
    "height",
    "visible",
    "opacity",
    "accessible-role",
    "accessible-label",
    "accessible-description",
    "accessible-action-default",
    "accessible-action-increment",
    "accessible-action-decrement",
    "accessible-action-set-value",
    "accessible-checkable",
    "accessible-checked",
    "accessible-value",
    "accessible-value-minimum",
    "accessible-value-maximum",
    "accessible-value-step",
];

// What: `ITEM_PROPERTIES` is the common list as a static slice for the window and placeholder tables.
// Why: the tables are returned by reference and must be `'static`.
//
// In TS you'd write (pseudocode):
// ```ts
// const ITEM_PROPERTIES = ITEM_PROPERTY_NAMES;
// ```
const ITEM_PROPERTIES: &[&str] = ITEM_PROPERTY_NAMES;

// What: `RECTANGLE_PROPERTIES` lists every property a rectangle may set in the supported subset.
// Why: background, borders, radii and clipping cover the rectangular fills and outlines the screens draw.
//
// In TS you'd write (pseudocode):
// ```ts
// const RECTANGLE_PROPERTIES = [...ITEM_PROPERTIES, 'background', 'border-color', ...];
// ```
const RECTANGLE_PROPERTIES: &[&str] = &[
    "x",
    "y",
    "width",
    "height",
    "visible",
    "opacity",
    "accessible-role",
    "accessible-label",
    "accessible-description",
    "accessible-action-default",
    "accessible-action-increment",
    "accessible-action-decrement",
    "accessible-action-set-value",
    "accessible-checkable",
    "accessible-checked",
    "accessible-value",
    "accessible-value-minimum",
    "accessible-value-maximum",
    "accessible-value-step",
    "background",
    "border-color",
    "border-width",
    "border-radius",
    "border-top-left-radius",
    "border-top-right-radius",
    "border-bottom-left-radius",
    "border-bottom-right-radius",
    "clip",
];

// What: `TEXT_PROPERTIES` lists the properties a text element may set: the common ones and the text's
// characters, font, color, alignment, wrapping and overflow.
// Why: those are what Compose's text draws and what a screen reader reads.
//
// In TS you'd write (pseudocode):
// ```ts
// const TEXT_PROPERTIES = [...ITEM_PROPERTIES, 'text', 'color', 'font-size', ...];
// ```
const TEXT_PROPERTIES: &[&str] = &[
    "x",
    "y",
    "width",
    "height",
    "visible",
    "opacity",
    "accessible-role",
    "accessible-label",
    "accessible-description",
    "accessible-action-default",
    "accessible-action-increment",
    "accessible-action-decrement",
    "accessible-action-set-value",
    "accessible-checkable",
    "accessible-checked",
    "accessible-value",
    "accessible-value-minimum",
    "accessible-value-maximum",
    "accessible-value-step",
    "text",
    "color",
    "font-size",
    "font-weight",
    "font-italic",
    "letter-spacing",
    "horizontal-alignment",
    "vertical-alignment",
    "wrap",
    "overflow",
    "line-height-factor",
];

// What: `IMAGE_PROPERTIES` lists the properties a picture element may set: the common ones and its
// source and fit.
// Why: those decide which image is drawn and how it fills its cell.
//
// In TS you'd write (pseudocode):
// ```ts
// const IMAGE_PROPERTIES = [...ITEM_PROPERTIES, 'source', 'image-fit'];
// ```
const IMAGE_PROPERTIES: &[&str] = &[
    "x",
    "y",
    "width",
    "height",
    "visible",
    "opacity",
    "accessible-role",
    "accessible-label",
    "accessible-description",
    "accessible-action-default",
    "accessible-action-increment",
    "accessible-action-decrement",
    "accessible-action-set-value",
    "accessible-checkable",
    "accessible-checked",
    "accessible-value",
    "accessible-value-minimum",
    "accessible-value-maximum",
    "accessible-value-step",
    "source",
    "image-fit",
];

// What: `TOUCH_AREA_PROPERTIES` lists the properties a touch area may set: the common ones, `enabled`
// and the pressed state a binding may read.
// Why: a touch area draws nothing; it reports presses, clicks and hold state.
//
// In TS you'd write (pseudocode):
// ```ts
// const TOUCH_AREA_PROPERTIES = [...ITEM_PROPERTIES, 'enabled', 'pressed'];
// ```
const TOUCH_AREA_PROPERTIES: &[&str] = &[
    "x",
    "y",
    "width",
    "height",
    "visible",
    "opacity",
    "accessible-role",
    "accessible-label",
    "accessible-description",
    "accessible-action-default",
    "accessible-action-increment",
    "accessible-action-decrement",
    "accessible-action-set-value",
    "accessible-checkable",
    "accessible-checked",
    "accessible-value",
    "accessible-value-minimum",
    "accessible-value-maximum",
    "accessible-value-step",
    "enabled",
    "pressed",
];

// What: `WINDOW_PROPERTIES` lists what a window root may set: common item properties, background and
// clip, title, preferred size and default font size.
// Why: a window's size and title are Compose window settings; the rest draws as the root item does.
//
// In TS you'd write (pseudocode):
// ```ts
// const WINDOW_PROPERTIES = [...ITEM_PROPERTIES, 'background', 'clip', 'title', ...];
// ```
const WINDOW_PROPERTIES: &[&str] = &[
    "x",
    "y",
    "width",
    "height",
    "visible",
    "opacity",
    "background",
    "clip",
    "accessible-role",
    "accessible-label",
    "accessible-description",
    "accessible-action-default",
    "accessible-action-increment",
    "accessible-action-decrement",
    "accessible-action-set-value",
    "accessible-checkable",
    "accessible-checked",
    "accessible-value",
    "accessible-value-minimum",
    "accessible-value-maximum",
    "accessible-value-step",
    "title",
    "preferred-width",
    "preferred-height",
    "default-font-size",
];

// What: `fn callbacks_of(class_name: &str) -> &'static [&'static str]` lists the builtin callbacks an
// element class may bind.
// Why: a callback outside the list is refused at its binding line.
//
// In TS you'd write (pseudocode):
// ```ts
// function callbacksOf(className: string): string[] { return className === 'TouchArea' ? ['clicked', 'pressed', 'released'] : []; }
// ```
fn callbacks_of(class_name: &str) -> &'static [&'static str] {
    // A touch area answers a click, a press and a release with no arguments.
    if class_name == "TouchArea" {
        // `&[...]` promotes a constant array to a static slice.
        return &["clicked", "pressed", "released"];
    }
    // Other supported elements have no builtin callbacks.
    &[]
}

// What: `fn feature_behind_function(function: &str) -> Option<&'static str>` names the left-out feature a
// builtin function belongs to.
// Why: a refusal saying "popups and menus" tells a reader which feature is missing, where "function X"
// would not.
//
// In TS you'd write (pseudocode):
// ```ts
// function featureBehind(name: string): string | undefined
// ```
fn feature_behind_function(function: &str) -> Option<&'static str> {
    // `match` compares the function's variant name with the features the plan left out.
    match function {
        // Focus moves a keyboard selection; FocusScope is not written yet.
        "SetFocusItem" | "ClearFocusItem" => Some("keyboard focus"),
        // Popups and menus are windows of their own, written later.
        "ShowPopupWindow"
        | "ClosePopupWindow"
        | "ShowPopupMenu"
        | "ShowPopupMenuInternal"
        | "ContextMenuClose"
        | "ContextMenuIsOpen"
        | "ClosePopup" => Some("popups and menus"),
        // Text input editing belongs to the template editor, a later step of the plan.
        "SetSelectionOffsets"
        | "TextInputSelectAll"
        | "TextInputCopy"
        | "TextInputCut"
        | "TextInputPaste"
        | "TextInputUndo"
        | "TextInputRedo"
        | "HasSelection" => Some("text input editing"),
        // Layout info and item geometry are read by the layout engine the generator does not write yet.
        "ImplicitLayoutInfo" | "ItemAbsolutePosition" => Some("layouts"),
        // Timers drive animation and delayed work, not written yet.
        "RestartTimer" | "UpdateTimers" => Some("timers"),
        // Fonts registered at runtime are a later step.
        "RegisterCustomFontByPath" | "RegisterCustomFontByMemory" => Some("custom fonts"),
        // Opening a URL asks the host app; later.
        "OpenUrl" => Some("opening a URL"),
        // A picture's measured size feeds layouts; pictures themselves are written.
        "ImageSize" => Some("a picture's measured size"),
        // Any other function has no named feature behind it.
        _ => None,
    }
}

// What: `fn check_expression(...)` walks one typed expression and pushes a refusal for anything whose
// Kotlin text the writer cannot produce.
// Why: expressions are where most gaps hide; refusing them here guarantees the writer never sees one.
//
// In TS you'd write (pseudocode):
// ```ts
// function checkExpression(expression: TreeExpression, span, element, refusals): void
// ```
fn check_expression(
    expression: &TreeExpression,
    span: Option<&i_slint_compiler::diagnostics::SourceLocation>,
    element: &i_slint_compiler::object_tree::Element,
    refusals: &mut Refusals,
) {
    // What: `location` is the text prefix every refusal inside this expression carries.
    // Why: computing it once per expression keeps the recursive calls short.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const location = span ? formatLocation(span) : locationOfElement(element);
    // ```
    let location = match span {
        // `Some` uses the expression's own span.
        Some(source) => format_location(source),
        // Without one the element's line stands in.
        None => location_of_element(element),
    };
    // What: `match expression` selects the typed expression's variant.
    // Why: each variant either has a Kotlin form (then its children are checked) or is refused here.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // switch (expression.kind) { ... }
    // ```
    match expression {
        // Literals and references to parameters or locals have no children to judge.
        TreeExpression::StringLiteral(_)
        | TreeExpression::NumberLiteral(_, _)
        | TreeExpression::BoolLiteral(_)
        | TreeExpression::FunctionParameterReference {
            ..
        }
        | TreeExpression::ReadLocalVariable {
            ..
        }
        | TreeExpression::EnumerationValue(_)
        | TreeExpression::PropertyReference(_)
        | TreeExpression::ElementReference(_) => {}
        // A local variable store checks its value.
        TreeExpression::StoreLocalVariable {
            value,
            ..
        } => {
            // The stored value must be writable Kotlin.
            check_expression(value, span, element, refusals);
        }
        // A struct field access checks the struct expression below it.
        TreeExpression::StructFieldAccess {
            base,
            ..
        } => {
            // The base builds the struct the field is read from.
            check_expression(base, span, element, refusals);
        }
        // A struct construction checks each field value.
        TreeExpression::Struct {
            values,
            ..
        } => {
            // Walk the map's values; keys are field names the struct type already carries.
            for value in values.values() {
                // Each field value is an expression of its own.
                check_expression(value, span, element, refusals);
            }
        }
        // An array literal checks each element.
        TreeExpression::Array {
            values,
            ..
        } => {
            // Each element's expression must be writable.
            for value in values {
                // Array elements become list items in Kotlin.
                check_expression(value, span, element, refusals);
            }
        }
        // An array index checks the array and the index.
        TreeExpression::ArrayIndex {
            array,
            index,
        } => {
            // The indexed array must be writable.
            check_expression(array, span, element, refusals);
            // The index expression must be writable.
            check_expression(index, span, element, refusals);
        }
        // A cast checks the value inside it and refuses target types the writer does not know.
        TreeExpression::Cast {
            from,
            to,
        } => {
            // Check the cast's inner expression first.
            check_expression(from, span, element, refusals);
            // `if !supported_cast_target(to)` pushes a refusal for an unknown target type.
            if !supported_cast_target(to) {
                // Push the refusal naming the target type at the cast's line.
                refusals.push(format!(
                    "{location}: a cast to `{to}` can't be written as Compose yet"
                ));
            }
        }
        // A code block checks every statement in order.
        TreeExpression::CodeBlock(statements) => {
            // `for statement in statements` walks each statement expression.
            for statement in statements {
                // A block runs statement by statement; each must be writable.
                check_expression(statement, span, element, refusals);
            }
        }
        // A binary operation checks both operands.
        TreeExpression::BinaryExpression {
            lhs,
            rhs,
            ..
        } => {
            // Check the left operand's expression tree.
            check_expression(lhs, span, element, refusals);
            // Check the right operand's expression tree.
            check_expression(rhs, span, element, refusals);
        }
        // A unary operation checks its operand.
        TreeExpression::UnaryOp {
            sub,
            ..
        } => {
            // The operand may itself be a call or a path.
            check_expression(sub, span, element, refusals);
        }
        // A property assignment (inside a callback) checks its value.
        TreeExpression::SelfAssignment {
            lhs,
            rhs,
            ..
        } => {
            // The target of the assignment must be a writable reference.
            check_expression(lhs, span, element, refusals);
            // The stored value must be writable.
            check_expression(rhs, span, element, refusals);
        }
        // A condition (`cond ? a : b`) checks all three parts.
        TreeExpression::Condition {
            condition,
            true_expr,
            false_expr,
            ..
        } => {
            // The condition decides which branch runs.
            check_expression(condition, span, element, refusals);
            // The branch taken when the condition holds.
            check_expression(true_expr, span, element, refusals);
            // The branch taken when it does not.
            check_expression(false_expr, span, element, refusals);
        }
        // A `min`/`max` call checks both sides.
        TreeExpression::MinMax {
            lhs,
            rhs,
            ..
        } => {
            // The left side of the comparison.
            check_expression(lhs, span, element, refusals);
            // The right side of the comparison.
            check_expression(rhs, span, element, refusals);
        }
        // A `return` inside a function checks its value.
        TreeExpression::ReturnStatement(value) => {
            // `if let Some(value)` reaches the returned expression when there is one.
            if let Some(value) = value {
                // The returned expression must be writable.
                check_expression(value, span, element, refusals);
            }
        }
        // A function or callback call checks its arguments and, for a builtin, its name.
        TreeExpression::FunctionCall {
            function,
            arguments,
            ..
        } => {
            // What: `Callable::Builtin` is a builtin function; callbacks and user functions are written.
            // Why: only a builtin's name decides whether the writer has a Kotlin text for it.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // if (function.kind === 'builtin') checkBuiltinFunction(function.name, location, refusals);
            // ```
            if let i_slint_compiler::expression_tree::Callable::Builtin(builtin) = function {
                // `format!("{builtin:?}")` gives the variant name the allowlists use.
                let name = format!("{builtin:?}");
                // Check the function's name against the supported and refused lists.
                check_builtin_function_name(&name, &location, refusals);
            }
            // Check every argument's expression tree.
            for argument in arguments {
                // Arguments may hold nested calls or paths the writer does not know.
                check_expression(argument, span, element, refusals);
            }
        }
        // An image reference is written for a plain file path; embedded data is refused by the writer.
        TreeExpression::ImageReference {
            ..
        } => {}
        // A gradient checks its color stops.
        TreeExpression::LinearGradient {
            stops,
            ..
        } => {
            // Each stop's color expression must be writable.
            for (color, _position) in stops {
                // The color may be a call or a property reference.
                check_expression(color, span, element, refusals);
            }
        }
        // What: every remaining variant (layouts, paths, models, repeaters) is refused by variant name.
        // Why: this catch-all guarantees nothing reaches the writer without a Kotlin form.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // default: refusals.push(`${location}: expression ${variantName} can't be written yet`);
        // ```
        other => {
            // Push the refusal naming the variant at the expression's line.
            refusals.push(format!(
                "{location}: expression `{}` can't be written as Compose yet",
                variant_name_of(other)
            ));
        }
    }
}

// What: `fn check_builtin_function_name(name: &str, location: &str, refusals: &mut Refusals)` decides
// whether a builtin function has a Kotlin form.
// Why: the supported and refused lists are in one place, so an allowed function cannot reach an unknown
// helper and a refused one says which feature is missing.
//
// In TS you'd write (pseudocode):
// ```ts
// function checkBuiltinFunctionName(name, location, refusals): void
// ```
fn check_builtin_function_name(
    name: &str,
    location: &str,
    refusals: &mut Refusals,
) {
    // What: `if let Some(feature)` looks for a named left-out feature behind the function.
    // Why: naming that feature reads better in a refusal than the function's own name.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const feature = featureBehind(name);
    // if (feature) refusals.push(`${location}: ${name} needs ${feature}, which can't be written yet`);
    // ```
    if let Some(feature) = feature_behind_function(name) {
        // Push the feature refusal naming the function at its call line.
        refusals.push(format!(
            "{location}: `{name}` needs {feature}, which can't be written as Compose yet"
        ));
        // The function's refusal is recorded, so the supported-list check is skipped.
        return;
    }
    // What: `else if !SUPPORTED_FUNCTIONS.contains(&name)` finds an unknown builtin function.
    // Why: an unlisted function must stop the run, and no named feature explains it.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // else if (!SUPPORTED_FUNCTIONS.includes(name)) refusals.push(`${location}: builtin function ${name} can't be written yet`);
    // ```
    if !SUPPORTED_FUNCTIONS.contains(&name) {
        // Push the refusal naming the unknown builtin function at its call line.
        refusals.push(format!(
            "{location}: builtin function `{name}` can't be written as Compose yet"
        ));
    }
}

// What: `fn supported_cast_target(to: &Type) -> bool` says whether the writer has Kotlin text for a cast to
// this type.
// Why: a cast to a model, a path or a callback has no Kotlin form in this piece.
//
// In TS you'd write (pseudocode):
// ```ts
// function supportedCastTarget(to: Type): boolean
// ```
fn supported_cast_target(to: &Type) -> bool {
    // Only these target types have a cast text in this piece.
    let plain = matches!(
        to,
        Type::Int32
            | Type::Float32
            | Type::String
            | Type::Bool
            | Type::Color
            | Type::Brush
            | Type::Void
            | Type::Percent
    );
    // Unit products (`length`, `angle`, `duration`) are numbers too, so a cast to them is written.
    plain || to.as_unit_product().is_some()
}

// What: `fn allowed_name(properties: Option<&'static [&'static str]>, name: &str) -> bool` says whether a
// written name is in a property list.
// Why: the same lookup is used for properties and keeps the allow rule in one place.
//
// In TS you'd write (pseudocode):
// ```ts
// function allowedName(properties, name) { return properties?.includes(name) ?? false; }
// ```
fn allowed_name(
    properties: Option<&'static [&'static str]>,
    name: &str,
) -> bool {
    // `Some(list)` borrows the list; `None` means there is no table for this element.
    match properties {
        // `contains` checks membership; `&name` borrows the name for comparison.
        Some(list) => list.contains(&name),
        // Without a table nothing is allowed by this route; the caller combines other routes.
        None => false,
    }
}

// What: `fn location_of_element(element: &Element) -> String` formats the first source location of an
// element as `file:line`.
// Why: every refusal names the file and line in the `.slint` source a person edits.
//
// In TS you'd write (pseudocode):
// ```ts
// function locationOfElement(element: Element): string
// ```
fn location_of_element(element: &i_slint_compiler::object_tree::Element) -> String {
    // What: `element.debug.first()` is the element's syntax node record, which carries its source span.
    // Why: `to_source_location` turns a syntax node into the `file:line` text a refusal shows.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const debug = element.debug[0];
    // ```
    match element.debug.first() {
        // `Some(debug)` borrows the first debug entry; `&debug.node` lends the syntax node to
        // `to_source_location`.
        Some(debug) => format_location(&debug.node.to_source_location()),
        // No syntax node means a compiler-made element; the refusal still names it plainly.
        None => "<compiler-made element>".to_string(),
    }
}

// What: `fn location_of_binding(...) -> String` formats the binding's own span, or the element's line when
// the binding has none.
// Why: a property refusal should point at the written property, not the whole element, when a span exists.
//
// In TS you'd write (pseudocode):
// ```ts
// function locationOfBinding(binding, element) {
//   return binding.span ? formatLocation(binding.span) : locationOfElement(element);
// }
// ```
fn location_of_binding(
    binding: &i_slint_compiler::expression_tree::BindingExpression,
    element: &i_slint_compiler::object_tree::Element,
) -> String {
    // `as_ref` views the optional span without taking ownership of it.
    match binding.span.as_ref() {
        // The binding's own span is present.
        Some(span) => format_location(span),
        // Without a binding span the element's line is the best location.
        None => location_of_element(element),
    }
}

// What: `fn format_location(span: &SourceLocation) -> String` renders a source location as `path:line`.
// Why: one function keeps every refusal's location text the same shape.
//
// In TS you'd write (pseudocode):
// ```ts
// function formatLocation(span: SourceLocation): string { return `${span.sourceFile}:${span.line}`; }
// ```
fn format_location(span: &i_slint_compiler::diagnostics::SourceLocation) -> String {
    // What: `span.span` is the byte range of the source text this location points at.
    // Why: the line and column are found from the file's text and that offset.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const offset = span.span.offset;
    // ```
    let offset = span.span.offset;
    // What: `(line, _column)` asks the source file for its one-based line and column at that offset.
    // Why: the refusal format the brief asks for is file and line.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const [line] = span.sourceFile.lineColumn(offset);
    // ```
    let (line, _column) = match &span.source_file {
        // `Some(file)` borrows the file record; `line_column` needs the column format, UTF-8 here.
        Some(file) => file.line_column(offset, i_slint_compiler::diagnostics::ByteFormat::Utf8),
        // Without a source file the span has no line.
        None => (0, 0),
    };
    // What: `span.source_file` yields the file's path or the empty text.
    // Why: an imported file is named as itself.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return `${span.sourceFile ?? ''}:${line}`;
    // ```
    let file = span
        .source_file
        .as_ref()
        // `map_or` picks a fallback when the span has no file; `path()` gives the file's own path.
        .map_or(String::new(), |source_file| {
            source_file
                .path()
                // `as_native_path` gives a real disk path, or `None` for a built-in or URL source.
                .as_native_path()
                // `map_or` falls back to the displayed source path when it is not a file on disk.
                .map_or_else(
                    || source_file.path().to_string(),
                    |path| path.display().to_string(),
                )
        });
    // What: `format!("{file}:{line}")` builds the location text.
    // Why: the refusal reads like every compiler diagnostic.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return `${file}:${line}`;
    // ```
    format!("{file}:{line}")
}

// What: `fn variant_name_of(expression: &TreeExpression) -> String` names a typed expression variant for
// a refusal message.
// Why: `Debug` formatting prints the whole inner data; only the variant's first word is useful.
//
// In TS you'd write (pseudocode):
// ```ts
// function variantNameOf(expression: TreeExpression): string { return String(expression.constructor.name); }
// ```
fn variant_name_of(expression: &TreeExpression) -> String {
    // What: `format!("{expression:?}")` formats the variant; the first word before punctuation is its name.
    // Why: the name is what a refusal message can show without dumping the whole expression.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return debugFormat(expression).split(/[^A-Za-z0-9]/)[0];
    // ```
    let text = format!("{expression:?}");
    // `split` with a predicate keeps the leading letters of the variant name.
    text.split(|character: char| !character.is_alphanumeric())
        // `next` takes that leading word as an owned string.
        .next()
        // `unwrap_or_default` falls back to empty text for an unnamed expression.
        .unwrap_or_default()
        .to_string()
}
