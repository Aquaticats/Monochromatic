package screensonce.runtime

// What: `enum class AccessibleRole` names what a screen reader announces an element as.
// Why: Slint's `AccessibleRole` values map by name onto this enum; the support views pass it to Compose
// semantics.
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
// enum HorizontalAlignment { Left, Center, Right }
// ```
enum class HorizontalAlignment {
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
// enum TextWrap { NoWrap, WordWrap }
// ```
enum class TextWrap {
    // One line, never wrapping.
    NoWrap,
    // Wrapping at word boundaries.
    WordWrap,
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
