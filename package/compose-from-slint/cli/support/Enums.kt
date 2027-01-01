package screensonce.runtime

// What: `enum class AccessibleRole` names what a screen reader announces an element as.
// Why: Slint's `AccessibleRole` values map by name onto this enum; semantics reads it.
//
// In TS you'd write (pseudocode):
// ```ts
// enum AccessibleRole { None, Button, Checkbox, ... }
// ```
enum class AccessibleRole {
    // Not announced as a control.
    None,
    // A button that runs an action.
    Button,
    // A box that can be checked.
    Checkbox,
    // A field with a list of choices.
    Combobox,
    // A group of controls.
    Groupbox,
    // A picture.
    Image,
    // A list of items.
    List,
    // A slider.
    Slider,
    // A box holding a number.
    Spinbox,
    // A tab.
    Tab,
    // The strip of tabs.
    TabList,
    // The content of a tab.
    TabPanel,
    // Plain text.
    Text,
    // A table.
    Table,
    // A tree of items.
    Tree,
    // A progress indicator.
    ProgressIndicator,
    // A text input field.
    TextInput,
    // An on/off switch.
    Switch,
    // One item of a list.
    ListItem,
    // A radio button.
    RadioButton,
    // A group of radio buttons.
    RadioGroup,
    // The window's title bar.
    WindowTitleBar,
    // A banner.
    Banner,
    // Complementary content.
    Complementary,
    // Informational content.
    ContentInfo,
    // A form.
    Form,
    // The main content.
    Main,
    // Navigation content.
    Navigation,
    // A region.
    Region,
    // Search content.
    Search,
}

// What: `enum class HorizontalAlignment` is Slint's `TextHorizontalAlignment`.
// Why: a text's `horizontal-alignment` property holds it.
//
// In TS you'd write (pseudocode):
// ```ts
// enum HorizontalAlignment { Start, End, Left, Center, Right }
// ```
enum class HorizontalAlignment {
    // Aligned to the reading start edge.
    Start,
    // Aligned to the reading end edge.
    End,
    // Aligned to the left edge.
    Left,
    // Centered.
    Center,
    // Aligned to the right edge.
    Right,
}

// What: `enum class VerticalAlignment` is Slint's `TextVerticalAlignment`.
// Why: a text's `vertical-alignment` property holds it.
//
// In TS you'd write (pseudocode):
// ```ts
// enum VerticalAlignment { Top, Center, Bottom }
// ```
enum class VerticalAlignment {
    // Aligned to the top edge.
    Top,
    // Centered.
    Center,
    // Aligned to the bottom edge.
    Bottom,
}

// What: `enum class TextWrap` is Slint's `TextWrap`.
// Why: a text's `wrap` property holds it.
//
// In TS you'd write (pseudocode):
// ```ts
// enum TextWrap { NoWrap, WordWrap, CharWrap }
// ```
enum class TextWrap {
    // One line, never wrapping.
    NoWrap,
    // Wrapping at word boundaries.
    WordWrap,
    // Wrapping at any character boundary.
    CharWrap,
}

// What: `enum class TextOverflow` is Slint's `TextOverflow`.
// Why: a text's `overflow` property holds it.
//
// In TS you'd write (pseudocode):
// ```ts
// enum TextOverflow { Clip, Elide }
// ```
enum class TextOverflow {
    // Cut off at the edge.
    Clip,
    // Cut off with an ellipsis.
    Elide,
}

// What: `enum class ImageFit` is Slint's `ImageFit`.
// Why: a picture's `image-fit` property holds it.
//
// In TS you'd write (pseudocode):
// ```ts
// enum ImageFit { Fill, Contain, Cover, Preserve }
// ```
enum class ImageFit {
    // Stretched to fill.
    Fill,
    // Scaled to fit inside.
    Contain,
    // Scaled to cover.
    Cover,
    // Kept at its own size.
    Preserve,
}

// What: `enum class CrossAxisAlignment` is Slint's `CrossAxisAlignment`.
// Why: a box layout's `cross-axis-alignment` property holds it.
//
// In TS you'd write (pseudocode):
// ```ts
// enum CrossAxisAlignment { Auto, Stretch, Start, End, Center }
// ```
enum class CrossAxisAlignment {
    // Defer to the container or fall back to stretch.
    Auto,
    // Fill the inner cross axis.
    Stretch,
    // Place at the cross-axis start.
    Start,
    // Place at the cross-axis end.
    End,
    // Center on the cross axis.
    Center,
}

// What: `enum class SlintScrollBehavior` names instant or animated programmatic scrolling.
// Why: Slint's ScrollBehavior values map by name onto this enum for scroll calls.
//
// In TS you'd write (pseudocode):
// ```ts
// enum SlintScrollBehavior { Instant, Animated }
// ```
enum class SlintScrollBehavior {
    // Jump immediately to the target offset.
    Instant,
    // Animate to the target offset.
    Animated,
}

// What: `enum class MouseCursor` is Slint's built-in mouse cursor names.
// Why: a touch area's `mouse-cursor` property holds it.
//
// In TS you'd write (pseudocode):
// ```ts
// enum MouseCursor { Default, Pointer, Text, ... }
// ```
enum class MouseCursor {
    // The normal arrow.
    Default,
    // No cursor.
    None,
    // The context-help arrow.
    Help,
    // A hand pointer.
    Pointer,
    // A progress indicator with a pointer.
    Progress,
    // A wait indicator.
    Wait,
    // A crosshair.
    Crosshair,
    // An I-beam.
    Text,
    // An alias arrow.
    Alias,
    // A copy arrow.
    Copy,
    // A move cross.
    Move,
    // A forbidden drop cursor.
    NoDrop,
    // A forbidden action cursor.
    NotAllowed,
    // A grab hand.
    Grab,
    // A grabbing hand.
    Grabbing,
    // A left-right column resize cursor.
    ColResize,
    // An up-down row resize cursor.
    RowResize,
    // A corner resize cursor pointing north.
    NResize,
    // A corner resize cursor pointing east.
    EResize,
    // A corner resize cursor pointing south.
    SResize,
    // A corner resize cursor pointing west.
    WResize,
    // A north-east corner resize cursor.
    NeResize,
    // A north-west corner resize cursor.
    NwResize,
    // A south-east corner resize cursor.
    SeResize,
    // A south-west corner resize cursor.
    SwResize,
    // An east-west resize cursor.
    EwResize,
    // A north-south resize cursor.
    NsResize,
    // A north-east-south-west resize cursor.
    NeswResize,
    // A north-west-south-east resize cursor.
    NwseResize,
}
