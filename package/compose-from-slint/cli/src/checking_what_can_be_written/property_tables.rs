//! The builtin element,
//! function and property name lists the checker compares against.
//!
//! What:
//! compact whitespace-separated strings name every builtin element kind,
//! builtin function and property each supported element accepts,
//! and `builtin_properties` maps one class name to its list.
//! Why:
//! one table per builtin family keeps the checker and writer's accepted set in one place.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // property name lists and builtinProperties(className)
//! ```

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

/// What:
/// `LINE_TO_PROPERTIES` lists the target point of a straight path line segment.
/// Why:
/// LineTo carries its endpoint as `x` and `y` in path coordinates.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const LINE_TO_PROPERTIES = 'x y';
/// ```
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
pub(super) const LAYOUT_CONSTRAINT_PROPERTIES: &str = "min-width max-width min-height max-height preferred-width preferred-height horizontal-stretch vertical-stretch cross-axis-self-alignment";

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
/// const TEXT_INPUT_PROPERTIES = COMMON + ' text font-size font-weight ... input-type ... preedit-text line-height-factor';
/// ```
const TEXT_INPUT_PROPERTIES: &str = "x y width height visible opacity layout-order accessible-role accessible-label accessible-description accessible-value text font-family font-size font-weight font-italic font-variations letter-spacing line-height-factor color horizontal-alignment vertical-alignment wrap single-line read-only input-type enabled selection-background-color selection-foreground-color has-focus has-selection cursor-position-byte-offset anchor-position-byte-offset preedit-text";

/// What:
/// `UNSUPPORTED_TEXT_INPUT_PROPERTIES` lists the builtin `TextInput` properties the Compose support leaves out.
/// Why:
/// a binding may read one of them from another property,
/// and that read must stop with its file and line too.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const UNSUPPORTED_TEXT_INPUT_PROPERTIES = 'page-height text-cursor-width input-method-hints font-metrics';
/// ```
pub(crate) const UNSUPPORTED_TEXT_INPUT_PROPERTIES: &str =
    "page-height text-cursor-width input-method-hints font-metrics";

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
pub(super) fn builtin_properties(class_name: &str) -> Option<&'static str> {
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
