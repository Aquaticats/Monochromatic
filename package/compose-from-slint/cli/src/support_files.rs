//! The Kotlin support files copied into every output,
//! embedded at build time.
//!
//! What:
//! the module lists the support files by name and returns their text with the caller's Kotlin
//! package substituted,
//! each carrying the generated-file licence notice.
//! Why:
//! the files live beside the generator (`support/`),
//! so the generator and its runtime always fit
//! together and an app has no second version to keep.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! export function supportFiles(kotlinPackage: string): [string, string][]
//! ```

/// What:
/// `use crate::GENERATED_FILE_LICENSE_TEXT` imports the licence notice every generated file carries.
/// Why:
/// a support file that travels into an app must name the licence and the output exception (D213).
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { GENERATED_FILE_LICENSE_TEXT } from './lib';
/// ```
use crate::GENERATED_FILE_LICENSE_TEXT;

/// What:
/// `pub const SUPPORT_FILES` lists each support file with its source text,
/// embedded at compile time.
/// Why:
/// `include_str!` puts the Kotlin source inside the binary,
/// so the installed generator carries its own
/// runtime with no data folder to find at run time.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const SUPPORT_FILES = [['Props.kt', readIncludedFile('../support/Props.kt')], ...];
/// ```
pub const SUPPORT_FILES: &[(&str, &str)] = &[
    // What: `("Props.kt", include_str!("../support/Props.kt"))` embeds one Kotlin file under its file name.
    // Why: `Props.kt` holds the property, callback and state-holder types every generated file uses.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // ['Props.kt', propsSource]
    // ```
    ("Props.kt", include_str!("../support/Props.kt")),
    // The value that is worked out again only when its inputs change, which properties and sizes keep.
    (
        "KeptDerivedState.kt",
        include_str!(
            "../../compose-support/support/src/main/kotlin/screensonce/runtime/KeptDerivedState.kt"
        ),
    ),
    // The Compose state bridge that carries the host's accent answer to generated bindings.
    (
        "SlintHostAnswers.kt",
        include_str!("../support/SlintHostAnswers.kt"),
    ),
    // What a text without a line limit remembers of its last measurements.
    (
        "PlainTextSizes.kt",
        include_str!("../support/PlainTextSizes.kt"),
    ),
    // The element item classes and their fields: Rectangle, Text, Image, TouchArea.
    ("Items.kt", include_str!("../support/Items.kt")),
    // What: the root wrappers around an app-drawn component's own composable.
    // Why: `SlintAppDrawn` and its focus and touch twins keep the written root around the app's drawing.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // ['AppDrawn.kt', appDrawnSource]
    // ```
    ("AppDrawn.kt", include_str!("../support/AppDrawn.kt")),
    // The Compose drawing of each item kind and the screen-reader mapping.
    ("Drawing.kt", include_str!("../support/Drawing.kt")),
    // The draw-phase opacity layer shared by every drawn element and container.
    ("Opacity.kt", include_str!("../support/Opacity.kt")),
    // The screen-reader semantics mapping of every Slint accessibility property and action.
    (
        "Accessibility.kt",
        include_str!("../support/Accessibility.kt"),
    ),
    // The helper functions Slint's builtin math, string and color functions become.
    ("Functions.kt", include_str!("../support/Functions.kt")),
    // The queue that runs changed callbacks later, with the value at the previous run.
    ("Changes.kt", include_str!("../support/Changes.kt")),
    // The enum classes the support item properties use.
    ("Enums.kt", include_str!("../support/Enums.kt")),
    // The Path state and view wrappers over the Compose path support.
    ("Paths.kt", include_str!("../support/Paths.kt")),
    // The RectangleState wrapper over the Compose drop-shadow modifier.
    (
        "DropShadowModifier.kt",
        include_str!("../support/DropShadowModifier.kt"),
    ),
    // The SVG path commands parser and child command geometry builder.
    (
        "SlintPathCommandsParser.kt",
        include_str!(
            "../../compose-support/support/src/main/kotlin/screensonce/runtime/SlintPathCommandsParser.kt"
        ),
    ),
    // The Compose Path view that fits the viewbox and draws fills and strokes like Slint.
    (
        "SlintPath.kt",
        include_str!(
            "../../compose-support/support/src/main/kotlin/screensonce/runtime/SlintPath.kt"
        ),
    ),
    // The Compose drop-shadow modifier behind a rounded rectangle.
    (
        "DropShadow.kt",
        include_str!(
            "../../compose-support/support/src/main/kotlin/screensonce/runtime/DropShadow.kt"
        ),
    ),
    // The ListView element state and its live list properties.
    (
        "ListViewElement.kt",
        include_str!("../support/ListViewElement.kt"),
    ),
    // The way a mouse wheel over a row reaches the list around it, by Slint's distance.
    (
        "SlintScrollContainer.kt",
        include_str!(
            "../../compose-support/support/src/main/kotlin/screensonce/runtime/SlintScrollContainer.kt"
        ),
    ),
    // The list runtime state, its scroll projections and its lazy list with Slint's row places.
    (
        "SlintListView.kt",
        include_str!(
            "../../compose-support/support/src/main/kotlin/screensonce/runtime/SlintListView.kt"
        ),
    ),
    // The list's drawn scroll bar, thumb drag and page clicks.
    (
        "SlintScrollbar.kt",
        include_str!(
            "../../compose-support/support/src/main/kotlin/screensonce/runtime/SlintScrollbar.kt"
        ),
    ),
    // The generated-state wrappers around the real box layout support.
    (
        "LayoutStates.kt",
        include_str!("../support/LayoutStates.kt"),
    ),
    // The row-state holder that keeps each `for` place while a layout size and the tree read it.
    (
        "RepeatedScopeRows.kt",
        include_str!("../support/RepeatedScopeRows.kt"),
    ),
    // What: the layout support package's own sources are copied into the output with the support files.
    // Why: generated screens call the real box layouts and their pure info functions instead of a stand-in.
    (
        "SlintMeasurement.kt",
        include_str!(
            "../../compose-support/support/src/main/kotlin/screensonce/runtime/SlintMeasurement.kt"
        ),
    ),
    (
        "LayoutInfo.kt",
        include_str!(
            "../../compose-support/support/src/main/kotlin/screensonce/runtime/LayoutInfo.kt"
        ),
    ),
    // The pure box solver used by the layout measure policy and the info functions.
    (
        "SlintBoxSolver.kt",
        include_str!(
            "../../compose-support/support/src/main/kotlin/screensonce/runtime/SlintBoxSolver.kt"
        ),
    ),
    // The guard that keeps a layout informed about sizes it read while its children wrote theirs.
    (
        "SlintSizesReadWhileMeasuring.kt",
        include_str!(
            "../../compose-support/support/src/main/kotlin/screensonce/runtime/SlintSizesReadWhileMeasuring.kt"
        ),
    ),
    // The sizes of an element, each remembered with the states it was worked out from.
    (
        "SizesKeptUntilWhatTheyReadChanges.kt",
        include_str!(
            "../../compose-support/support/src/main/kotlin/screensonce/runtime/SizesKeptUntilWhatTheyReadChanges.kt"
        ),
    ),
    // The SlintHorizontalLayout and SlintVerticalLayout composables and Cell scope.
    (
        "SlintBoxLayout.kt",
        include_str!(
            "../../compose-support/support/src/main/kotlin/screensonce/runtime/SlintBoxLayout.kt"
        ),
    ),
    // The pure rectangle layout-info functions.
    (
        "SlintRectangleInfo.kt",
        include_str!(
            "../../compose-support/support/src/main/kotlin/screensonce/runtime/SlintRectangleInfo.kt"
        ),
    ),
    // The Compose text measurement used by text layout info.
    (
        "SlintTextInfo.kt",
        include_str!(
            "../../compose-support/support/src/main/kotlin/screensonce/runtime/SlintTextInfo.kt"
        ),
    ),
    // The host's generated-text scale: the outer Sp table and the inner density without a second font scale.
    (
        "SlintTextScale.kt",
        include_str!(
            "../../compose-support/support/src/main/kotlin/screensonce/runtime/SlintTextScale.kt"
        ),
    ),
    // The flexbox enums and types its solver and layout use.
    (
        "SlintFlexboxTypes.kt",
        include_str!(
            "../../compose-support/support/src/main/kotlin/screensonce/runtime/SlintFlexboxTypes.kt"
        ),
    ),
    // The pure flexbox layout-info functions.
    (
        "SlintFlexboxInfo.kt",
        include_str!(
            "../../compose-support/support/src/main/kotlin/screensonce/runtime/SlintFlexboxInfo.kt"
        ),
    ),
    // The pure flexbox solver used by the layout measure policy.
    (
        "SlintFlexboxSolver.kt",
        include_str!(
            "../../compose-support/support/src/main/kotlin/screensonce/runtime/SlintFlexboxSolver.kt"
        ),
    ),
    // The SlintFlexboxLayout composable.
    (
        "SlintFlexboxLayout.kt",
        include_str!(
            "../../compose-support/support/src/main/kotlin/screensonce/runtime/SlintFlexboxLayout.kt"
        ),
    ),
    // The Flickable and ScrollView property types and bar geometry.
    (
        "FlickableProperties.kt",
        include_str!(
            "../../compose-support/support/src/main/kotlin/screensonce/runtime/FlickableProperties.kt"
        ),
    ),
    // The live scroll runtime and Flickable and ScrollView element states.
    (
        "FlickableState.kt",
        include_str!(
            "../../compose-support/support/src/main/kotlin/screensonce/runtime/FlickableState.kt"
        ),
    ),
    // The Flickable and ScrollView composables, bars and focus reveal.
    (
        "FlickableView.kt",
        include_str!(
            "../../compose-support/support/src/main/kotlin/screensonce/runtime/FlickableView.kt"
        ),
    ),
    // The color channel reads Slint's `.red`, `.green`, `.blue` and `.alpha` become.
    (
        "ColorChannels.kt",
        include_str!("../support/ColorChannels.kt"),
    ),
    // The StyledText element, its state and the markdown helper `@markdown` becomes.
    ("StyledText.kt", include_str!("../support/StyledText.kt")),
    // The host font request, axis parser and family cache.
    (
        "SlintFonts.kt",
        include_str!(
            "../../compose-support/support/src/main/kotlin/screensonce/runtime/SlintFonts.kt"
        ),
    ),
    // The host's platform answer that Platform.os reads.
    (
        "SlintPlatform.kt",
        include_str!(
            "../../compose-support/support/src/main/kotlin/screensonce/runtime/SlintPlatform.kt"
        ),
    ),
    // The wrap-then-elide drawing Slint's max-lines does.
    (
        "MaxLinesText.kt",
        include_str!("../support/MaxLinesText.kt"),
    ),
    // Slint's names for keys and the key event a text field and a focus scope hand on.
    (
        "SlintKeyEvents.kt",
        include_str!(
            "../../compose-support/support/src/main/kotlin/screensonce/runtime/SlintKeyEvents.kt"
        ),
    ),
    // What: the real Compose text field the generated TextInput elements draw through.
    // Why: generated screens call the text field support's byte-offset and input-method behaviour.
    (
        "SlintTextInput.kt",
        include_str!(
            "../../compose-support/support/src/main/kotlin/screensonce/runtime/SlintTextInput.kt"
        ),
    ),
    // What: the real Compose touch area the generated TouchArea elements draw through.
    // Why: generated screens call the touch support's pointer, press, click, hover, wheel and cursor behaviour.
    (
        "SlintTouchInput.kt",
        include_str!(
            "../../compose-support/support/src/main/kotlin/screensonce/runtime/SlintTouchInput.kt"
        ),
    ),
    // What: the real Compose focus scope the generated FocusScope elements draw through.
    // Why: generated screens call the focus support's focus requests, Tab order, key callbacks and click focus.
    (
        "SlintFocusScope.kt",
        include_str!(
            "../../compose-support/support/src/main/kotlin/screensonce/runtime/SlintFocusScope.kt"
        ),
    ),
    // What: the shared focus host that keeps focus scopes in declaration order.
    // Why: key capture, key bubbling and Tab walking need one host across sibling scopes and components.
    (
        "SlintFocusHost.kt",
        include_str!(
            "../../compose-support/support/src/main/kotlin/screensonce/runtime/SlintFocusHost.kt"
        ),
    ),
    // What: the declaration-order path a generated screen carries into child components.
    // Why: Tab order must keep its place in the file across component calls, if branches and repeated rows.
    (
        "SlintFocusOrder.kt",
        include_str!("../support/SlintFocusOrder.kt"),
    ),
    // What: the generated TouchArea and FocusScope state wrappers around the real support states.
    // Why: generated bindings use Prop and Cb fields while the support states keep Compose focus and pointer state.
    (
        "SlintTouchAndFocusElements.kt",
        include_str!("../support/SlintTouchAndFocusElements.kt"),
    ),
    // What: the double Shift detector for the app's key adapter.
    // Why: every keyboard way of one app works in the other (D217), and the generator ships the one detector.
    (
        "SlintDoubleShift.kt",
        include_str!(
            "../../compose-support/support/src/main/kotlin/screensonce/runtime/SlintDoubleShift.kt"
        ),
    ),
    // What: the generated element's state wrapper and view around that text field.
    // Why: written properties bind as `Prop`s while the text field keeps its Compose state object.
    (
        "TextInputItem.kt",
        include_str!("../support/TextInputItem.kt"),
    ),
    // What: `("AnimationSupport.kt", include_str!("../support/AnimationSupport.kt"))` embeds the dependency
    // tracker that starts animations when a read prop changes.
    // Why: generated `Prop` reads must notice writes at the write instant, so the adapter lives beside `Props.kt`.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // ['AnimationSupport.kt', animationSupportSource]
    // ```
    (
        "AnimationSupport.kt",
        include_str!("../support/AnimationSupport.kt"),
    ),
    // What: `("Timers.kt", include_str!("../support/Timers.kt"))` embeds the `Timer` element state and effect.
    // Why: generated trees call the effect for each written `Timer` element, and its state holds `interval` and
    // `running`.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // ['Timers.kt', timersSource]
    // ```
    ("Timers.kt", include_str!("../support/Timers.kt")),
    // What: `("SlintMotion.kt", include_str!("../../compose-support/support/src/main/kotlin/screensonce/runtime/SlintMotion.kt"))`
    // copies the shared animation engine into every output.
    // Why: generated screens and the support tests share one clock, easing, interpolation and state-machine runtime.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // ['SlintMotion.kt', readIncludedFile('../../compose-support/.../SlintMotion.kt')]
    // ```
    (
        "SlintMotion.kt",
        include_str!(
            "../../compose-support/support/src/main/kotlin/screensonce/runtime/SlintMotion.kt"
        ),
    ),
    // What: `("SlintTimerRuntime.kt", include_str!("../../compose-support/support/src/main/kotlin/screensonce/runtime/SlintTimerRuntime.kt"))`
    // copies the frame-clock timer loop into every output.
    // Why: `TimerEffect` in `Timers.kt` delegates to this loop, which cancels with composition and pauses off-screen.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // ['SlintTimerRuntime.kt', readIncludedFile('../../compose-support/.../SlintTimerRuntime.kt')]
    // ```
    (
        "SlintTimerRuntime.kt",
        include_str!(
            "../../compose-support/support/src/main/kotlin/screensonce/runtime/SlintTimerRuntime.kt"
        ),
    ),
    // What: `("PopupStates.kt", include_str!("../support/PopupStates.kt"))` embeds the generated popup state and content box.
    // Why: generated screens hold a PopupWindow's place, size, close policy and open state through these types.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // ['PopupStates.kt', popupStatesSource]
    // ```
    ("PopupStates.kt", include_str!("../support/PopupStates.kt")),
    // The Compose popup that holds a Slint PopupWindow.
    (
        "SlintPopupWindow.kt",
        include_str!(
            "../../compose-support/support/src/main/kotlin/screensonce/runtime/SlintPopupWindow.kt"
        ),
    ),
    // The Compose tooltip that stands in for Slint's Tooltip.
    (
        "SlintTooltip.kt",
        include_str!(
            "../../compose-support/support/src/main/kotlin/screensonce/runtime/SlintTooltip.kt"
        ),
    ),
];

/// What:
/// `pub fn files(kotlin_package: &str) -> Vec<(String, String)>` returns each support file as
/// `("support/<name>", text)` with its package line and licence notice set for this output.
/// Why:
/// the command line writes them beside the window file,
/// and every window of an app shares them.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export function files(kotlinPackage: string): [string, string][] {
///   return SUPPORT_FILES.map(([name, source]) => [`support/${name}`, render(name, source, kotlinPackage)]);
/// }
/// ```
pub fn files(kotlin_package: &str) -> Vec<(String, String)> {
    // What: `let mut out: Vec<(String, String)> = Vec::new()` collects one pair per support file.
    // Why: the result is returned in a fixed order the tests can compare.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const out: [string, string][] = [];
    // ```
    let mut out: Vec<(String, String)> = Vec::new();
    // `for (name, source) in SUPPORT_FILES` walks each embedded file.
    for (name, source) in SUPPORT_FILES {
        // What: `let text = render(source, kotlin_package)` fills the licence and package line in.
        // Why: one helper keeps every support file's header identical.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const text = render(source, kotlinPackage);
        // ```
        let text = render(source, kotlin_package);
        // What: `format!("support/{name}")` names the file's path inside the output folder.
        // Why: the plan copies support files into a `support` folder beside the window file.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // out.push([`support/${name}`, text]);
        // ```
        out.push((format!("support/{name}"), text));
    }
    // What: `out` is the function's tail expression, returned to the caller.
    // Why: the caller writes each pair to the output folder.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return out;
    // ```
    return out;
}

/// What:
/// `fn render(source: &str, kotlin_package: &str) -> String` puts the licence notice above one support file
/// and rewrites its placeholder package line to the caller's package.
/// Why:
/// a support file's package must match the generated window's package,
/// and its notice must travel
/// with it (D213).
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function render(source: string, kotlinPackage: string): string {
///   return GENERATED_FILE_LICENSE_TEXT + '\n' + source.replace('package screensonce.runtime', `package ${kotlinPackage}.support`);
/// }
/// ```
fn render(
    source: &str,
    kotlin_package: &str,
) -> String {
    // What: `let mut body = String::new()` collects the output text: licence, then source with its package rewritten.
    // Why: the support files carry a placeholder package line that is replaced here, whether it follows a file comment
    // or begins the file.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // let body = '';
    // ```
    let mut body = String::new();
    // The licence notice comes first, as a comment block.
    body.push_str(GENERATED_FILE_LICENSE_TEXT);
    // What: `body.push('\n')` separates the notice from the file text.
    // Why: Kotlin reads the notice as comments, and an empty line keeps the header readable.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // body += '\n';
    // ```
    body.push('\n');
    // What: `source.replacen("package screensonce.runtime", packageLine, 1)` replaces the placeholder once.
    // Why: the package line may follow a top-of-file comment in copied support files, so only the declaration text
    // itself is replaced.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const rewritten = source.replace('package screensonce.runtime', `package ${kotlinPackage}.support`);
    // ```
    let package_line = format!("package {kotlin_package}.support");
    let rewritten = source.replacen("package screensonce.runtime", &package_line, 1);
    // What: `body.push_str(&rewritten)` appends the file's Kotlin text after the notice.
    // Why: the output is the complete file the caller writes.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // body += rewritten;
    // ```
    body.push_str(&rewritten);
    // What: `body` is the function's tail expression, the rendered file text.
    // Why: the caller puts it into the output pair.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return body;
    // ```
    return body;
}
