//! Refuses every element kind,
//! property,
//! function or expression the writer cannot write.
//!
//! What:
//! the check walks the typed early document,
//! so every refusal carries the source location of the element or binding that caused it.
//! Why:
//! the plan says a gap stops the run with file and line,
//! with no mode that continues without it.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! export function checkDocument(document: Document): void
//! ```

/// What:
/// `use i_slint_compiler::diagnostics::Spanned` brings `to_source_location()` for syntax nodes.
/// Why:
/// a refusal must carry the line of the element a person edits.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// interface Spanned { toSourceLocation(): SourceLocation }
/// ```
use i_slint_compiler::diagnostics::Spanned;

/// What:
/// `Document` is one `.slint` file's early document.
/// Why:
/// the check visits every component and element before the writer runs.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { Document } from 'i-slint-compiler/object_tree';
/// ```
use i_slint_compiler::object_tree::Document;

/// What:
/// `use i_slint_compiler::object_tree::Component;` imports one component record.
/// Why:
/// check_components walks selected components and their base chains.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { Component } from 'i-slint-compiler/object_tree';
/// ```
use i_slint_compiler::object_tree::Component;

/// What:
/// `use std::rc::Rc;` imports the shared pointer of a compiler component.
/// Why:
/// selected components are handed around as `Rc<Component>`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Objects are garbage collected; no reference-count type is needed.
/// ```
use std::rc::Rc;

/// What:
/// `use std::cell::RefCell;` imports the interior-mutability cell compiler element records live in.
/// Why:
/// a list view's repeated child is another `Rc<RefCell<Element>>` in the same tree.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Objects are mutable references in JS; no RefCell wrapper is needed.
/// ```
use std::cell::RefCell;

// What: `ALLOWED_ELEMENTS` lists the builtin element kinds the writer has item classes for.
// Why: any other builtin, including GridLayout, is refused by its own name at its own line.
// is refused by its own name at its own line.
//
// In TS you'd write (pseudocode):
// ```ts
// const ALLOWED_ELEMENTS = new Set(['Window', 'Rectangle', 'Text', 'Image', 'TouchArea', 'Empty', 'HorizontalLayout', 'VerticalLayout', 'FlexboxLayout', 'PopupWindow', 'Tooltip']);
// ```
/// Builtin element names the writer knows,
/// separated by spaces.
pub const ALLOWED_ELEMENTS: &str = "Window WindowItem Rectangle BasicBorderRectangle BorderRectangle Text SimpleText ComplexText Image ImageItem TouchArea FocusScope Empty HorizontalLayout VerticalLayout FlexboxLayout Flickable StyledText Path MoveTo LineTo ArcTo CubicTo Close TextInput Timer PopupWindow Tooltip";

// What: `SUPPORTED_FUNCTIONS` names builtin functions the writer turns into Kotlin calls.
// Why: any other builtin function is refused at its call line instead of reaching the writer unknown.
//
// In TS you'd write (pseudocode):
// ```ts
// const SUPPORTED_FUNCTIONS = new Set(['ColorWithAlpha', 'ReducedMotion']);
// ```
/// Builtin function names the writer has Kotlin text for,
/// separated by spaces.
pub const SUPPORTED_FUNCTIONS: &str = "ColorWithAlpha ColorBrighter ColorDarker ColorTransparentize ReducedMotion AccentColor GetWindowScaleFactor GetWindowDefaultFontSize DefaultWindowTitle Abs Ceil Floor Round Mod Sqrt Sin Cos Pow ColorMix StringCharacterCount StringIsEmpty StringReplaceAll StringToFloat StringIsFloat StringToStyledText ArrayLength ColorRgbaStruct ParseMarkdown SetSelectionOffsets TextInputSelectAll TextInputClearSelection TextInputCopy TextInputCut TextInputPaste HasSelection AnimationTick StartTimer StopTimer RestartTimer SetFocusItem ClearFocusItem ShowPopupWindow ClosePopupWindow";

/// What:
/// `COMMON_PROPERTIES` lists the properties every element shares:
/// place,
/// size,
/// visibility,
/// opacity and
/// what a screen reader hears.
/// Why:
/// one list pasted into each class table would drift;
/// a string is compared with itself.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const COMMON_PROPERTIES = 'x y width height visible opacity accessible-role ...';
/// ```
const COMMON_PROPERTIES: &str = "x y width height visible opacity accessible-role accessible-label accessible-description accessible-action-default accessible-action-increment accessible-action-decrement accessible-action-set-value accessible-action-expand accessible-checkable accessible-checked accessible-enabled accessible-expanded accessible-expandable accessible-item-index accessible-item-count accessible-item-selected accessible-item-selectable accessible-delegate-focus accessible-live-region accessible-read-only accessible-placeholder-text accessible-value accessible-value-minimum accessible-value-maximum accessible-value-step layout-order";

/// What:
/// `RECTANGLE_PROPERTIES` adds fill,
/// border and corner properties to the common ones.
/// Why:
/// rectangles draw fills and outlines and clip their children.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const RECTANGLE_PROPERTIES = COMMON + ' background border-color border-width border-radius ...';
/// ```
const RECTANGLE_PROPERTIES: &str = "x y width height visible opacity accessible-role accessible-label accessible-description accessible-action-default accessible-action-increment accessible-action-decrement accessible-action-set-value accessible-action-expand accessible-checkable accessible-checked accessible-enabled accessible-expanded accessible-expandable accessible-item-index accessible-item-count accessible-item-selected accessible-item-selectable accessible-delegate-focus accessible-live-region accessible-read-only accessible-placeholder-text accessible-value accessible-value-minimum accessible-value-maximum accessible-value-step layout-order background border-color border-width border-radius border-top-left-radius border-top-right-radius border-bottom-left-radius border-bottom-right-radius clip drop-shadow-blur drop-shadow-offset-x drop-shadow-offset-y drop-shadow-color";

/// What:
/// `PATH_PROPERTIES` adds the path geometry,
/// paint and viewbox properties to the common ones.
/// Why:
/// Path draws commands,
/// fill rule,
/// stroke ends and joins and scales a viewbox into its box.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const PATH_PROPERTIES = COMMON + ' commands fill fill-rule stroke stroke-width stroke-line-cap stroke-line-join viewbox-x viewbox-y viewbox-width viewbox-height';
/// ```
const PATH_PROPERTIES: &str = "x y width height visible opacity accessible-role accessible-label accessible-description accessible-action-default accessible-action-increment accessible-action-decrement accessible-action-set-value accessible-action-expand accessible-checkable accessible-checked accessible-enabled accessible-expanded accessible-expandable accessible-item-index accessible-item-count accessible-item-selected accessible-item-selectable accessible-delegate-focus accessible-live-region accessible-read-only accessible-placeholder-text accessible-value accessible-value-minimum accessible-value-maximum accessible-value-step commands fill fill-rule stroke stroke-width stroke-line-cap stroke-line-join viewbox-x viewbox-y viewbox-width viewbox-height";

/// What:
/// `MOVE_TO_PROPERTIES` and `LINE_TO_PROPERTIES` list the target point of a path line command.
/// Why:
/// MoveTo and LineTo carry x and y in path coordinates.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const MOVE_TO_PROPERTIES = 'x y';
/// const LINE_TO_PROPERTIES = 'x y';
/// ```
const MOVE_TO_PROPERTIES: &str = "x y";
const LINE_TO_PROPERTIES: &str = "x y";

/// What:
/// `ARC_TO_PROPERTIES` lists the endpoint,
/// radii,
/// flags and rotation of an ArcTo command.
/// Why:
/// ArcTo follows SVG's arc arguments in Slint property names.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const ARC_TO_PROPERTIES = 'x y radius-x radius-y sweep large-arc x-rotation';
/// ```
const ARC_TO_PROPERTIES: &str = "x y radius-x radius-y sweep large-arc x-rotation";

/// What:
/// `CUBIC_TO_PROPERTIES` lists the endpoint and two control points of a CubicTo command.
/// Why:
/// CubicTo draws one cubic Bézier with its two authored control points.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const CUBIC_TO_PROPERTIES = 'x y control-1-x control-1-y control-2-x control-2-y';
/// ```
const CUBIC_TO_PROPERTIES: &str = "x y control-1-x control-1-y control-2-x control-2-y";

/// What:
/// `TEXT_PROPERTIES` adds the characters,
/// font,
/// colour,
/// alignment and wrap to the common ones.
/// Why:
/// those are what Compose's text draws and what a screen reader reads.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const TEXT_PROPERTIES = COMMON + ' text color font-size font-weight ...';
/// ```
const TEXT_PROPERTIES: &str = "x y width height visible opacity accessible-role accessible-label accessible-description accessible-action-default accessible-action-increment accessible-action-decrement accessible-action-set-value accessible-action-expand accessible-checkable accessible-checked accessible-enabled accessible-expanded accessible-expandable accessible-item-index accessible-item-count accessible-item-selected accessible-item-selectable accessible-delegate-focus accessible-live-region accessible-read-only accessible-placeholder-text accessible-value accessible-value-minimum accessible-value-maximum accessible-value-step layout-order text color font-family font-size font-weight font-italic font-variations letter-spacing horizontal-alignment vertical-alignment wrap overflow line-height-factor max-lines";

/// What:
/// `STYLED_TEXT_PROPERTIES` adds the styled characters,
/// default colour,
/// size and alignment to the common ones.
/// Why:
/// those are what Slint's StyledText draws and what a screen reader reads.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const STYLED_TEXT_PROPERTIES = COMMON + ' text default-color default-font-size horizontal-alignment vertical-alignment';
/// ```
const STYLED_TEXT_PROPERTIES: &str = "x y width height visible opacity accessible-role accessible-label accessible-description accessible-action-default accessible-action-increment accessible-action-decrement accessible-action-set-value accessible-action-expand accessible-checkable accessible-checked accessible-enabled accessible-expanded accessible-expandable accessible-item-index accessible-item-count accessible-item-selected accessible-item-selectable accessible-delegate-focus accessible-live-region accessible-read-only accessible-placeholder-text accessible-value accessible-value-minimum accessible-value-maximum accessible-value-step text default-color default-font-family default-font-size default-font-variations horizontal-alignment vertical-alignment";

/// What:
/// `IMAGE_PROPERTIES` adds picture source and fit to the common ones.
/// Why:
/// those decide which picture is drawn and how it fills its cell.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const IMAGE_PROPERTIES = COMMON + ' source image-fit';
/// ```
const IMAGE_PROPERTIES: &str = "x y width height visible opacity accessible-role accessible-label accessible-description accessible-action-default accessible-action-increment accessible-action-decrement accessible-action-set-value accessible-action-expand accessible-checkable accessible-checked accessible-enabled accessible-expanded accessible-expandable accessible-item-index accessible-item-count accessible-item-selected accessible-item-selectable accessible-delegate-focus accessible-live-region accessible-read-only accessible-placeholder-text accessible-value accessible-value-minimum accessible-value-maximum accessible-value-step layout-order source image-fit";

/// What:
/// `TOUCH_PROPERTIES` adds pointer state to the common ones.
/// Why:
/// a touch area reports clicks,
/// presses and hover.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const TOUCH_PROPERTIES = COMMON + ' enabled pressed mouse-cursor has-hover';
/// ```
const TOUCH_PROPERTIES: &str = "x y width height visible opacity accessible-role accessible-label accessible-description accessible-action-default accessible-action-increment accessible-action-decrement accessible-action-set-value accessible-action-expand accessible-checkable accessible-checked accessible-enabled accessible-expanded accessible-expandable accessible-item-index accessible-item-count accessible-item-selected accessible-item-selectable accessible-delegate-focus accessible-live-region accessible-read-only accessible-placeholder-text accessible-value accessible-value-minimum accessible-value-maximum accessible-value-step layout-order enabled pressed mouse-cursor has-hover mouse-x mouse-y pressed-x pressed-y";

/// What:
/// `FOCUS_SCOPE_PROPERTIES` lists the properties of Slint's FocusScope the generator writes.
/// Why:
/// the player's focus scopes set enabled,
/// click and tab focus,
/// read has-focus and bind forward-focus.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const FOCUS_SCOPE_PROPERTIES = COMMON + ' enabled focus-on-click focus-on-tab-navigation has-focus';
/// ```
const FOCUS_SCOPE_PROPERTIES: &str = "x y width height visible opacity accessible-role accessible-label accessible-description accessible-action-default accessible-action-increment accessible-action-decrement accessible-action-set-value accessible-action-expand accessible-checkable accessible-checked accessible-enabled accessible-expanded accessible-expandable accessible-item-index accessible-item-count accessible-item-selected accessible-item-selectable accessible-delegate-focus accessible-live-region accessible-read-only accessible-placeholder-text accessible-value accessible-value-minimum accessible-value-maximum accessible-value-step layout-order enabled focus-on-click focus-on-tab-navigation has-focus";

/// What:
/// `LAYOUT_PROPERTIES` lists what a box layout may set.
/// Why:
/// layout children and their alignment and padding are written by SlintHorizontalLayout and SlintVerticalLayout.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const LAYOUT_PROPERTIES = COMMON + ' padding padding-left padding-right padding-top padding-bottom spacing alignment cross-axis-alignment';
/// ```
const LAYOUT_PROPERTIES: &str = "x y width height visible opacity accessible-role accessible-label accessible-description accessible-action-default accessible-action-increment accessible-action-decrement accessible-action-set-value accessible-action-expand accessible-checkable accessible-checked accessible-enabled accessible-expanded accessible-expandable accessible-item-index accessible-item-count accessible-item-selected accessible-item-selectable accessible-delegate-focus accessible-live-region accessible-read-only accessible-placeholder-text accessible-value accessible-value-minimum accessible-value-maximum accessible-value-step layout-order padding padding-left padding-right padding-top padding-bottom spacing alignment cross-axis-alignment";

/// What:
/// `FLEXBOX_PROPERTIES` lists what a flexbox layout may set.
/// Why:
/// direction,
/// wrap,
/// gaps,
/// padding and line alignment are written by SlintFlexboxLayout.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const FLEXBOX_PROPERTIES = COMMON + ' padding ... spacing alignment cross-axis-alignment cross-axis-line-alignment flex-direction flex-wrap';
/// ```
const FLEXBOX_PROPERTIES: &str = "x y width height visible opacity accessible-role accessible-label accessible-description accessible-action-default accessible-action-increment accessible-action-decrement accessible-action-set-value accessible-action-expand accessible-checkable accessible-checked accessible-enabled accessible-expanded accessible-expandable accessible-item-index accessible-item-count accessible-item-selected accessible-item-selectable accessible-delegate-focus accessible-live-region accessible-read-only accessible-placeholder-text accessible-value accessible-value-minimum accessible-value-maximum accessible-value-step layout-order padding padding-left padding-right padding-top padding-bottom spacing spacing-horizontal spacing-vertical alignment cross-axis-alignment cross-axis-line-alignment flex-direction flex-wrap";

/// What:
/// `FLICKABLE_PROPERTIES` lists the Flickable properties the generator writes.
/// Why:
/// the player's scrolling panes and the compile-test example use content offsets,
/// content size,
/// the interaction flags and the viewport aliases.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const FLICKABLE_PROPERTIES = COMMON + ' content-x content-y content-width content-height viewport-x viewport-y viewport-width viewport-height interactive mouse-drag-pan-enabled';
/// ```
const FLICKABLE_PROPERTIES: &str = "x y width height visible opacity accessible-role accessible-label accessible-description accessible-action-default accessible-action-increment accessible-action-decrement accessible-action-set-value accessible-checkable accessible-checked accessible-value accessible-value-minimum accessible-value-maximum accessible-value-step content-x content-y content-width content-height viewport-x viewport-y viewport-width viewport-height interactive mouse-drag-pan-enabled";

/// What:
/// `SCROLLVIEW_PROPERTIES` lists the std-widget ScrollView properties the generator writes.
/// Why:
/// ScrollView adds its visible size,
/// enabled flag,
/// bar policies and scrolled callback over content offsets and size.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const SCROLLVIEW_PROPERTIES = COMMON + ' enabled content-x content-y content-width content-height viewport-x viewport-y viewport-width viewport-height visible-width visible-height vertical-scrollbar-policy horizontal-scrollbar-policy mouse-drag-pan-enabled';
/// ```
const SCROLLVIEW_PROPERTIES: &str = "x y width height visible opacity accessible-role accessible-label accessible-description accessible-action-default accessible-action-increment accessible-action-decrement accessible-action-set-value accessible-checkable accessible-checked accessible-value accessible-value-minimum accessible-value-maximum accessible-value-step enabled content-x content-y content-width content-height viewport-x viewport-y viewport-width viewport-height visible-width visible-height vertical-scrollbar-policy horizontal-scrollbar-policy mouse-drag-pan-enabled";

/// What:
/// `LISTVIEW_PROPERTIES` lists the properties of Slint's ListView the generator writes.
/// Why:
/// the player's lists use content-y,
/// content-height,
/// visible-height,
/// viewport-y,
/// viewport-width,
/// viewport-height,
/// visible-width and the two scroll bar policies.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const LISTVIEW_PROPERTIES = COMMON + ' content-y content-height content-width viewport-y viewport-width viewport-height visible-height visible-width vertical-scrollbar-policy horizontal-scrollbar-policy';
/// ```
const LISTVIEW_PROPERTIES: &str = "x y width height visible opacity accessible-role accessible-label accessible-description accessible-action-default accessible-action-increment accessible-action-decrement accessible-action-set-value accessible-checkable accessible-checked accessible-value accessible-value-minimum accessible-value-maximum accessible-value-step content-y content-height content-width viewport-y viewport-width viewport-height visible-height visible-width vertical-scrollbar-policy horizontal-scrollbar-policy";

/// What:
/// `WINDOW_PROPERTIES` adds window settings to the common ones.
/// Why:
/// a window's size,
/// title and background are Compose window settings and root fills.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const WINDOW_PROPERTIES = COMMON + ' background clip title preferred-width preferred-height default-font-size';
/// ```
const WINDOW_PROPERTIES: &str = "x y width height visible opacity accessible-role accessible-label accessible-description accessible-action-default accessible-action-increment accessible-action-decrement accessible-action-set-value accessible-action-expand accessible-checkable accessible-checked accessible-enabled accessible-expanded accessible-expandable accessible-item-index accessible-item-count accessible-item-selected accessible-item-selectable accessible-delegate-focus accessible-live-region accessible-read-only accessible-placeholder-text accessible-value accessible-value-minimum accessible-value-maximum accessible-value-step layout-order background clip title icon preferred-width preferred-height default-font-family default-font-size default-font-variations";

/// What:
/// `POPUP_PROPERTIES` lists what a PopupWindow may set:
/// its place,
/// size and close policy.
/// Why:
/// a bound is-open and the deprecated close-on-click are refused by name instead of skipped.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const POPUP_PROPERTIES = 'x y width height close-policy';
/// ```
const POPUP_PROPERTIES: &str = "x y width height close-policy";

/// What:
/// `TOOLTIP_PROPERTIES` is empty because this subset writes Tooltip only with its Tip child.
/// Why:
/// Slint's simple-text Tooltip property is refused by its name instead of being dropped.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const TOOLTIP_PROPERTIES = '';
/// ```
const TOOLTIP_PROPERTIES: &str = "";

/// What:
/// `LAYOUT_CONSTRAINT_PROPERTIES` lists the sizes and stretch every drawn element may set.
/// Why:
/// Slint puts these reserved properties on every element,
/// and the generator passes them to the layout cells.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const LAYOUT_CONSTRAINT_PROPERTIES = 'min-width max-width min-height max-height preferred-width preferred-height horizontal-stretch vertical-stretch cross-axis-self-alignment';
/// ```
const LAYOUT_CONSTRAINT_PROPERTIES: &str = "min-width max-width min-height max-height preferred-width preferred-height horizontal-stretch vertical-stretch cross-axis-self-alignment";

/// What:
/// `TEXT_INPUT_PROPERTIES` adds the editable text,
/// font,
/// alignment,
/// selection and focus properties
/// of Slint's `TextInput` to the common item properties.
/// Why:
/// the player's three fields use these,
/// while `page-height`,
/// `input-method-hints` and the other left-out
/// properties stay outside the list and are refused by name and line.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const TEXT_INPUT_PROPERTIES = COMMON + ' text font-size font-weight ... input-type ... preedit-text';
/// ```
const TEXT_INPUT_PROPERTIES: &str = "x y width height visible opacity layout-order accessible-role accessible-label accessible-description accessible-value text font-family font-size font-weight font-italic font-variations letter-spacing color horizontal-alignment vertical-alignment wrap single-line read-only input-type enabled selection-background-color selection-foreground-color has-focus has-selection cursor-position-byte-offset anchor-position-byte-offset preedit-text";

/// What:
/// `UNSUPPORTED_TEXT_INPUT_PROPERTIES` lists the builtin `TextInput` properties the Compose support leaves out.
/// Why:
/// a binding may read one of them from another property,
/// and that read must stop with its file and line too.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const UNSUPPORTED_TEXT_INPUT_PROPERTIES = 'page-height text-cursor-width input-method-hints font-metrics line-height-factor';
/// ```
pub(crate) const UNSUPPORTED_TEXT_INPUT_PROPERTIES: &str =
    "page-height text-cursor-width input-method-hints font-metrics line-height-factor";

/// What:
/// `use crate::checking_expressions::check_expression;` imports the expression check.
/// Why:
/// check_element sends each binding expression to the sibling module that knows expression shapes.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { checkExpression } from './checking_expressions';
/// ```
use crate::checking_expressions::check_expression;

/// What:
/// `Refusals` is the list of refusal lines collected for one document.
/// Why:
/// one run reports every gap,
/// not only the first.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Refusals = string[];
/// ```
pub(crate) type Refusals = Vec<String>;

/// What:
/// `has_name(list, name)` says whether a whitespace-separated list contains a name.
/// Why:
/// compact string lists replace long arrays of property names.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function hasName(list: string, name: string): boolean { return list.split(' ').includes(name); }
/// ```
pub(crate) fn has_name(
    list: &str,
    name: &str,
) -> bool {
    // Walk the words of the list until one equals the name.
    for word in list.split_whitespace() {
        // A matching word means the name is allowed.
        if word == name {
            return true;
        }
    }
    // No word matched.
    return false;
}

/// What:
/// `pub fn check_document(document: &Document)` is kept for callers that hold only one document.
/// Why:
/// a caller walking a document directly still gets the same refusals.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export function checkDocument(document: Document): void { ... }
/// ```
pub fn check_document(document: &Document) -> Result<(), String> {
    // Check every component the document declares, including globals and private helpers.
    return check_components(document.inner_components.as_slice());
}

/// What:
/// `pub fn collect_refusals(components)` walks each selected component,
/// its element tree and its
/// base components,
/// returning one refusal line for every unsupported shape it finds.
/// Why:
/// both the normal run and the listing mode need the same complete set of checker refusals.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export function collectRefusals(components: Component[]): string[] { ... }
/// ```
pub fn collect_refusals(
    components: &[Rc<Component>],
    app_drawn_ids: &std::collections::BTreeSet<String>,
) -> Refusals {
    // One collected refusal line per gap.
    let mut refusals: Refusals = Vec::new();
    // Walk each selected component and its inherited base components.
    for component in components {
        // Start with the component and follow its base component chain.
        let mut current: Option<Rc<Component>> = Some(component.clone());
        // Track visited roots so cyclic inheritance cannot repeat forever.
        let mut visited: Vec<usize> = Vec::new();
        while let Some(current_component) = current {
            // An app-drawn component's body is not written, so its elements are not checked.
            if app_drawn_ids.contains(current_component.id.as_str()) {
                break;
            }
            // Identify this root by address to avoid repeating it.
            let address = Rc::as_ptr(&current_component.root_element) as usize;
            if visited.contains(&address) {
                break;
            }
            visited.push(address);
            // Refuse named slots and forwarding that the writer does not place.
            crate::children_slots::collect_slot_refusals(&current_component, &mut refusals);
            // Visit the root element and every element beneath it.
            i_slint_compiler::object_tree::recurse_elem(
                &current_component.root_element,
                &(),
                &mut |element_cell, _parent| {
                    // Borrow the shared element cell for this visit.
                    let element = element_cell.borrow();
                    // Check this element's kind, written properties and expressions.
                    check_element(&element, element_cell, &mut refusals);
                },
            );
            // Follow a component base to check inherited bindings too.
            let base = current_component.root_element.borrow().base_type.clone();
            current = match base {
                i_slint_compiler::element_type::ElementType::Component(parent) => Some(parent),
                _ => None,
            };
        }
    }
    // Hand back every collected refusal line.
    return refusals;
}

/// What:
/// `pub fn check_components(components: &[Rc<Component>]) -> Result<(), String>` walks each selected
/// component,
/// its element tree and its base components,
/// collecting a refusal for every unsupported shape.
/// Why:
/// calling this once before writing makes every gap stop the run with the file and line where it is.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export function checkComponents(components: Component[]): void { ... }
/// ```
pub fn check_components(components: &[Rc<Component>]) -> Result<(), String> {
    // No component is app-drawn in the plain document entry point.
    return check_components_with_app_drawn(components, &std::collections::BTreeSet::new());
}

/// What:
/// `check_components_with_app_drawn(components, app_drawn_ids)` checks selected components leaving drawn bodies alone.
/// Why:
/// an app-drawn component's body is never written,
/// so its elements must not refuse the run.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export function checkComponentsWithAppDrawn(components: Component[], appDrawnIds: Set<string>): void { ... }
/// ```
pub fn check_components_with_app_drawn(
    components: &[Rc<Component>],
    app_drawn_ids: &std::collections::BTreeSet<String>,
) -> Result<(), String> {
    // Collect every refusal the checker finds.
    let refusals = collect_refusals(components, app_drawn_ids);
    // Any gap returns the whole block of refusal lines.
    if !refusals.is_empty() {
        return Err(refusals.join("\n"));
    }
    // A clean document lets the writer run.
    return Ok(());
}

/// What:
/// `builtin_properties(class_name)` returns the property list of one builtin class,
/// or `None` for a user component.
/// Why:
/// a user component declares its own properties,
/// so only builtins use the tables.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function builtinProperties(className: string): string | undefined
/// ```
fn builtin_properties(class_name: &str) -> Option<&'static str> {
    // The std-widgets ListView is a component, but its properties have a checked list of their own.
    if class_name == "ListView" {
        return Some(LISTVIEW_PROPERTIES);
    }
    // A Flickable and the std-widget ScrollView have checked property lists of their own.
    if class_name == "Flickable" {
        return Some(FLICKABLE_PROPERTIES);
    }
    if class_name == "ScrollView" {
        return Some(SCROLLVIEW_PROPERTIES);
    }
    // Match each builtin family to its property list.
    match class_name {
        // Windows carry the common properties plus background, clip and title settings.
        "Window" | "WindowItem" => return Some(WINDOW_PROPERTIES),
        // Rectangles carry fill, border and corner properties.
        "Rectangle" | "BasicBorderRectangle" | "BorderRectangle" => {
            return Some(RECTANGLE_PROPERTIES);
        }
        // Texts carry the characters, font, colour, alignment and wrap.
        "Text" | "SimpleText" | "ComplexText" => return Some(TEXT_PROPERTIES),
        // Styled texts carry styled characters, a default colour, size and alignment.
        "StyledText" => return Some(STYLED_TEXT_PROPERTIES),
        // Pictures carry source and fit.
        "Image" | "ImageItem" => return Some(IMAGE_PROPERTIES),
        // Touch areas carry enabled, pressed, cursor, hover, pointer coordinates and window place.
        "TouchArea" => return Some(TOUCH_PROPERTIES),
        // Focus scopes carry enabled, click and tab focus, has-focus and forward-focus.
        "FocusScope" => return Some(FOCUS_SCOPE_PROPERTIES),
        // Box layouts carry padding, spacing and alignment.
        "HorizontalLayout" | "VerticalLayout" => return Some(LAYOUT_PROPERTIES),
        // Flexbox layouts carry direction, wrap, gaps, padding and alignments.
        "FlexboxLayout" => return Some(FLEXBOX_PROPERTIES),
        // Popups carry their place, size and close policy.
        "PopupWindow" => return Some(POPUP_PROPERTIES),
        // Tooltips carry no writable property in this subset; their Tip child is their content.
        "Tooltip" => return Some(TOOLTIP_PROPERTIES),
        // A Path carries commands, paint, line ends and viewbox settings.
        "Path" => return Some(PATH_PROPERTIES),
        // Path line commands carry their target point.
        "MoveTo" => return Some(MOVE_TO_PROPERTIES),
        "LineTo" => return Some(LINE_TO_PROPERTIES),
        // A Path arc carries its endpoint, radii, flags and rotation.
        "ArcTo" => return Some(ARC_TO_PROPERTIES),
        // A Path cubic carries its endpoint and two control points.
        "CubicTo" => return Some(CUBIC_TO_PROPERTIES),
        // Close carries no properties.
        "Close" => return Some(""),
        // Text inputs carry the editable text, font, alignment, selection and focus properties.
        "TextInput" => return Some(TEXT_INPUT_PROPERTIES),
        // Empty placeholders carry only the common item properties.
        "Empty" => return Some(COMMON_PROPERTIES),
        // Anything else has no table.
        _ => return None,
    }
}

/// What:
/// `fn check_element(element, refusals)` checks one element's kind,
/// each written binding and each expression.
/// Why:
/// an element is refused as a whole first;
/// only a known element has its properties compared.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function checkElement(element: Element, refusals: string[]): void
/// ```
fn check_element(
    element: &i_slint_compiler::object_tree::Element,
    element_cell: &Rc<std::cell::RefCell<i_slint_compiler::object_tree::Element>>,
    refusals: &mut Refusals,
) {
    // Determine the builtin class name, or the user component's name.
    let class_name: String = match &element.base_type {
        // A builtin element has the compiler's class name.
        i_slint_compiler::element_type::ElementType::Builtin(builtin) => builtin.name.to_string(),
        // A user component is named by its written id.
        i_slint_compiler::element_type::ElementType::Component(component) => {
            component.id.to_string()
        }
        // Globals and interfaces are not drawn elements.
        i_slint_compiler::element_type::ElementType::Global
        | i_slint_compiler::element_type::ElementType::Interface(_) => return,
        // An unresolved base type cannot be written.
        _ => {
            refusals.push(format!(
                "{}: an element of this kind can't be written as Compose yet",
                location_of_element(element)
            ));
            return;
        }
    };
    // A list view is written when it owns one `for` row model.
    if class_name == "ListView" && list_view_delegate(element).is_none() {
        refusals.push(format!(
            "{}: `ListView` can't be written as Compose yet without one `for` row model",
            location_of_element(element)
        ));
        return;
    }
    // Features left out for now are refused by their own written name and line.
    if matches!(class_name.as_str(), "GridLayout") {
        refusals.push(format!(
            "{}: `{class_name}` can't be written as Compose yet",
            location_of_element(element)
        ));
        return;
    }
    // A component inheriting PopupWindow would need its own window composable, which is not written yet.
    if class_name == "PopupWindow" {
        let is_component_root = element
            .enclosing_component
            .upgrade()
            .is_some_and(|component| return Rc::ptr_eq(&component.root_element, element_cell));
        if is_component_root {
            refusals.push(format!(
                "{}: a component inheriting `PopupWindow` can't be written as Compose yet",
                location_of_element(element)
            ));
            return;
        }
    }
    // A timer must name its interval; without one it could never fire.
    if class_name == "Timer" {
        let has_interval = element.real_bindings().any(|(name, cell)| {
            return name.as_str() == "interval" && cell.borrow().from_source;
        });
        if !has_interval {
            refusals.push(format!(
                "{}: a `Timer` needs an `interval`",
                location_of_element(element)
            ));
            return;
        }
    }
    // A Tooltip writes one child as its tip content; a repeated one or one with another child count is refused.
    if class_name == "Tooltip" {
        let is_conditional = element
            .repeated
            .as_ref()
            .is_some_and(|repeated| return repeated.is_conditional_element);
        let is_repeated = element.repeated.is_some() && !is_conditional;
        if is_repeated {
            refusals.push(format!(
                "{}: a repeated `Tooltip` can't be written as Compose yet",
                location_of_element(element)
            ));
            return;
        }
        if element.children.len() != 1 {
            refusals.push(format!(
                "{}: `Tooltip` without one child can't be written as Compose yet",
                location_of_element(element)
            ));
        }
    }
    // A builtin outside the supported list is refused by its own name and line.
    let builtin = matches!(
        element.base_type,
        i_slint_compiler::element_type::ElementType::Builtin(_)
    );
    if builtin && !has_name(ALLOWED_ELEMENTS, &class_name) {
        refusals.push(format!(
            "{}: `{class_name}` can't be written as Compose yet",
            location_of_element(element)
        ));
        return;
    }
    // The property table of a builtin; user components have none.
    let properties = builtin_properties(&class_name);
    // The list view's delegate child gives the one allowed model row shape.
    let list_view = list_view_delegate(element).is_some();
    // Check every source-written binding on this element.
    for (name, cell) in element.real_bindings() {
        // Borrow the binding record; the borrow ends with this loop iteration.
        let binding = cell.borrow();
        // Compiler-made default bindings are not written.
        if !binding.from_source {
            continue;
        }
        // The property or callback name as written.
        let name_text = name.as_str();
        // A list view computes its content extent, so an explicit content size is refused by its line.
        if list_view
            && matches!(
                name_text,
                "content-height" | "content-width" | "viewport-height" | "viewport-width"
            )
        {
            refusals.push(format!(
                "{}: `ListView` property `{name_text}` can't be written as Compose yet because the list measures its own content",
                location_of_binding(&binding, element)
            ));
            continue;
        }
        // A library style component's inherited bindings are not the screen's source.
        if class_name == "ScrollView"
            && location_of_binding(&binding, element).starts_with("builtin:")
        {
            continue;
        }
        // Determine whether the written name is allowed on this element.
        let allowed = match properties {
            // User components declare their own members.
            None => true,
            // Builtins compare against their list, their callbacks and their own declarations.
            Some(list) => {
                has_name(list, name_text)
                    || has_name(LAYOUT_CONSTRAINT_PROPERTIES, name_text)
                    || is_callback_name(&class_name, name_text)
                    || name_text == "init"
                    || name_text == "forward-focus"
                    || element.property_declarations.contains_key(name_text)
            }
        };
        if !allowed {
            refusals.push(format!(
                "{}: property `{name_text}` of `{class_name}` can't be written as Compose yet",
                location_of_binding(&binding, element)
            ));
            continue;
        }
        // Refuse two-way targets outside a plain property link, naming the feature at its line.
        if !binding.two_way_bindings.is_empty() {
            crate::checking_two_way_bindings::check_two_way_bindings(
                &binding,
                &location_of_binding(&binding, element),
                refusals,
            );
        }
        // A two-way binding or an animation block without a written expression leaves an Invalid placeholder,
        // which the writer links or animates over the property's default instead.
        let invalid_placeholder = (binding.animation.is_some()
            || !binding.two_way_bindings.is_empty())
            && matches!(
                binding.value_expression(),
                i_slint_compiler::expression_tree::Expression::Invalid
            );
        // A window icon is accepted and left undrawn on Android, so its picture expression needs no check.
        let is_window_icon =
            name_text == "icon" && matches!(class_name.as_str(), "Window" | "WindowItem");
        if !invalid_placeholder && !is_window_icon {
            // Walk the binding's expression tree.
            check_expression(&binding.expression, &binding, element, refusals);
        }
    }
    // Children supplied to a component that has no default slot would be silently dropped.
    if let i_slint_compiler::element_type::ElementType::Component(component) = &element.base_type
        && !element.children.is_empty()
        && crate::children_slots::accepted_default_slot(component).is_none()
    {
        refusals.push(format!(
            "{}: children of `{}` can't be written as Compose yet",
            location_of_element(element),
            component.id
        ));
    }
    // Transitions and states are written by the animation module; their expressions are checked by the writer.
    // A layout's size functions cannot know a repeated or conditional row whose content needs drawing to measure.
    if matches!(
        class_name.as_str(),
        "HorizontalLayout" | "VerticalLayout" | "FlexboxLayout"
    ) {
        refuse_unmeasurable_dynamic_rows(element, refusals);
    }
}

/// What:
/// `refuse_unmeasurable_dynamic_rows(layout, refusals)` refuses images and lists inside a layout's `for` or `if` child.
/// Why:
/// their size is only known after drawing,
/// and a size function that guesses smaller breaks every parent layout.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function refuseUnmeasurableDynamicRows(layout: Element, refusals: string[]): void { ... }
/// ```
fn refuse_unmeasurable_dynamic_rows(
    layout: &i_slint_compiler::object_tree::Element,
    refusals: &mut Refusals,
) {
    // One walk per layout, with visited component roots so a cycle cannot repeat forever.
    let mut visited: Vec<usize> = Vec::new();
    for child in layout.children.iter() {
        if child.borrow().repeated.is_none() {
            continue;
        }
        walk_unmeasurable_row(child, refusals, &mut visited);
    }
}

/// What:
/// `walk_unmeasurable_row(element, refusals, visited)` walks one repeated or conditional row's subtree.
/// Why:
/// an unmeasurable element can sit at the row root or inside a nested layout or component.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function walkUnmeasurableRow(element: ElementRc, refusals: string[], visited: number[]): void { ... }
/// ```
fn walk_unmeasurable_row(
    element: &Rc<RefCell<i_slint_compiler::object_tree::Element>>,
    refusals: &mut Refusals,
    visited: &mut Vec<usize>,
) {
    // Skip an element already visited through a component reference.
    let ptr = Rc::as_ptr(element) as usize;
    if visited.contains(&ptr) {
        return;
    }
    visited.push(ptr);
    // Read the base type, children and source location before releasing the borrow.
    let (base_type, children, location) = {
        let borrowed = element.borrow();
        (
            borrowed.base_type.clone(),
            borrowed.children.clone(),
            location_of_element(&borrowed),
        )
    };
    match base_type {
        // An image or list with no fixed width and height is only measured while drawing.
        i_slint_compiler::element_type::ElementType::Builtin(builtin)
            if matches!(builtin.name.as_str(), "Image" | "ImageItem" | "ListView")
                && !has_fixed_width_and_height(element) =>
        {
            refusals.push(format!(
                "{location}: `{}` inside a layout's repeated or conditional child can't be written as Compose yet because its size is only known by drawing it",
                builtin.name
            ));
        }
        // A component's definition may hold the unmeasurable element.
        i_slint_compiler::element_type::ElementType::Component(component) => {
            walk_unmeasurable_row(&component.root_element, refusals, visited);
        }
        _ => {}
    }
    // Walk nested elements of this row in declaration order.
    for child in children {
        walk_unmeasurable_row(&child, refusals, visited);
    }
}

/// What:
/// `has_fixed_width_and_height(element)` says whether both axes have an explicit non-percent length binding.
/// Why:
/// such an element's cell size is known from its constraints without drawing it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function hasFixedWidthAndHeight(element: ElementRc): boolean { ... }
/// ```
fn has_fixed_width_and_height(
    element: &Rc<RefCell<i_slint_compiler::object_tree::Element>>
) -> bool {
    // Check both axes for a source-bound fixed length.
    let borrowed = element.borrow();
    let mut fixed_width = false;
    let mut fixed_height = false;
    for (name, cell) in borrowed.real_bindings() {
        let binding = cell.borrow();
        if !binding.from_source
            || binding.expression.ty() == i_slint_compiler::langtype::Type::Percent
        {
            continue;
        }
        if name.as_str() == "width" {
            fixed_width = true;
        }
        if name.as_str() == "height" {
            fixed_height = true;
        }
    }
    return fixed_width && fixed_height;
}

/// What:
/// `list_view_delegate(element)` returns the repeated child whose `repeated.is_listview` marks a ListView delegate.
/// Why:
/// the early document marks a ListView's `for` child with ListViewInfo,
/// which identifies the list container.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function listViewDelegate(element: Element): ElementRc | undefined {
///   return element.children.find(child => child.repeated?.is_listview !== undefined);
/// }
/// ```
pub(crate) fn list_view_delegate(
    element: &i_slint_compiler::object_tree::Element
) -> Option<Rc<RefCell<i_slint_compiler::object_tree::Element>>> {
    // Clone the children list so the caller's element borrow can end before the loop.
    let children = element.children.clone();
    // Return the first child the compiler marked as a ListView delegate.
    for child in children {
        let is_list_view = match &child.borrow().repeated {
            // A repeated child is a list view delegate when its ListViewInfo is present.
            Some(repeated) => repeated.is_listview.is_some(),
            // Any other child is not a delegate.
            None => false,
        };
        if is_list_view {
            return Some(child);
        }
    }
    // No ListView delegate child exists.
    return None;
}

/// What:
/// `is_callback_name(class_name, name)` says whether a name is a builtin callback of that element class.
/// Why:
/// callbacks are stored in the same binding map as properties and must be allowed like properties.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function isCallbackName(className: string, name: string): boolean
/// ```
fn is_callback_name(
    class_name: &str,
    name: &str,
) -> bool {
    // A touch area has click, move, pointer and wheel callbacks.
    if class_name == "TouchArea" {
        // The double-clicked callback stays left out and is refused by its own name.
        return matches!(name, "clicked" | "moved" | "pointer-event" | "scroll-event");
    }
    // A focus scope has capture and normal key callbacks and the three focus callbacks.
    if class_name == "FocusScope" {
        // Check every callback the focus support delivers.
        return matches!(
            name,
            "capture-key-pressed"
                | "capture-key-released"
                | "key-pressed"
                | "key-released"
                | "focus-changed-event"
                | "focus-gained"
                | "focus-lost"
        );
    }
    // A Flickable fires flicked when a user action moves its content.
    if class_name == "Flickable" {
        return name == "flicked";
    }
    // A ScrollView forwards the inner Flickable's flicked callback as scrolled.
    if class_name == "ScrollView" {
        return name == "scrolled";
    }
    // A text input has the edit, accept and key callbacks the Compose field writes.
    if class_name == "TextInput" {
        // The cursor-position-changed callback stays refused with the other left-out parts.
        return matches!(name, "edited" | "accepted" | "key-pressed" | "key-released");
    }
    // Other supported builtins have no builtin callbacks.
    return false;
}

/// What:
/// `location_of_element(element)` formats the first source location of an element as `file:line`.
/// Why:
/// every refusal names the file and line in the `.slint` source a person edits.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function locationOfElement(element: Element): string
/// ```
pub fn location_of_element(element: &i_slint_compiler::object_tree::Element) -> String {
    // Read the first debug entry, which carries the written syntax node.
    match element.debug.first() {
        // Format the syntax node's source location.
        Some(debug) => return format_location(&debug.node.to_source_location()),
        // A compiler-made element has no written line.
        None => return "<compiler-made element>".to_string(),
    }
}

/// What:
/// `location_of_property_declaration(declaration, element)` formats the declaration's own span,
/// or the element's line when absent.
/// Why:
/// a refused function or property declaration must name the line where it is written,
/// not the component's first line.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function locationOfPropertyDeclaration(declaration: PropertyDeclaration, element: Element): string {
///   return declaration.node ? formatLocation(declaration.node.toSourceLocation()) : locationOfElement(element);
/// }
/// ```
pub fn location_of_property_declaration(
    declaration: &i_slint_compiler::object_tree::PropertyDeclaration,
    element: &i_slint_compiler::object_tree::Element,
) -> String {
    // Use the declaration's own syntax node when the compiler recorded one.
    match declaration.node.as_ref() {
        // This node carries the written declaration line.
        Some(node) => return format_location(&node.to_source_location()),
        // Without a node the element's line stands in.
        None => return location_of_element(element),
    }
}

/// What:
/// `location_of_binding(binding, element)` formats the binding's own span,
/// or the element's line when absent.
/// Why:
/// a property refusal should point at the written property,
/// not the whole element.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function locationOfBinding(binding, element): string
/// ```
pub fn location_of_binding(
    binding: &i_slint_compiler::expression_tree::BindingExpression,
    element: &i_slint_compiler::object_tree::Element,
) -> String {
    // Use the binding's own span when the compiler recorded one.
    match binding.span.as_ref() {
        // The binding wrote this span.
        Some(span) => return format_location(span),
        // Without one the element's line stands in.
        None => return location_of_element(element),
    }
}

/// What:
/// `format_location(span)` renders a source location as `path:line`.
/// Why:
/// one function keeps every refusal's location text the same shape.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function formatLocation(span: SourceLocation): string { return `${span.file}:${span.line}`; }
/// ```
pub fn format_location(span: &i_slint_compiler::diagnostics::SourceLocation) -> String {
    // The byte offset of the span in its source file.
    let offset = span.span.offset;
    // Ask the source file for the one-based line at that offset.
    let (line, _column) = match &span.source_file {
        // A file record knows its line and column at the offset.
        Some(file) => file.line_column(offset, i_slint_compiler::diagnostics::ByteFormat::Utf8),
        // Without a file record the line is unknown.
        None => (0, 0),
    };
    // The file path, or empty when the span has none.
    let file = span
        .source_file
        .as_ref()
        .map_or(String::new(), |source_file| {
            return source_file.path().as_native_path().map_or_else(
                || return source_file.path().to_string(),
                |path| return path.display().to_string(),
            );
        });
    // Build `file:line`.
    return format!("{file}:{line}");
}
