package screensonce.runtime

// What: this file holds the support enums for text overflow, picture fit and mouse cursors.
// Why: `AccessibleRole`, `HorizontalAlignment`, `VerticalAlignment` and `TextWrap` are declared beside the
// text field in `SlintTextInput.kt`, which every output copies, so a generated screen keeps one declaration
// of each.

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
