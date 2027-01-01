//! What:
//! the generator's tests:
//! each example `.slint` file and the shortened OpenPill produce Kotlin under their written names,
//! and each unsupported element,
//! property or expression stops the run naming its file and line.
//! Why:
//! the output is only trusted when it keeps the written component,
//! property and element names,
//! binds properties with `bind` instead of rewriting them during composition,
//! and a gap never passes silently.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! describe('compose-from-slint', () => { ... });
//! ```

use compose_from_slint::{
    GeneratorOptions,
    window_to_kotlin,
};
use monochromatic_empty_home as _;
use std::path::PathBuf;

// What: `fixture_folder()` creates a disposable folder under cargo's build test directory.
// Why: Rule ATH and the repository's clippy policy keep test scratch out of the system temporary folder.
//
// In TS you'd write (pseudocode):
// ```ts
// function fixtureFolder(): TempDir { return mkdtempSync(join(targetTmpDir, 'fixture-')); }
// ```
fn fixture_folder() -> tempfile::TempDir {
    // Create the folder under cargo's own target tmp directory.
    return tempfile::tempdir_in(env!("CARGO_TARGET_TMPDIR")).expect("a disposable folder");
}

// What: `example_folder() -> PathBuf` is the folder holding one `.slint` file per element and property.
// Why: the tests and the checker read these examples.
//
// In TS you'd write (pseudocode):
// ```ts
// function exampleFolder(): string { return path.join(__dirname, '..', 'example'); }
// ```
fn example_folder() -> PathBuf {
    // The crate's own folder plus its `example` subfolder.
    return PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("example");
}

// What: `options_for(file) -> GeneratorOptions` builds the options for one example file.
// Why: every test runs the same generator entry point the command line runs.
//
// In TS you'd write (pseudocode):
// ```ts
// function optionsFor(file: string): GeneratorOptions { return { slintFile: file, component: '*', ... }; }
// ```
fn options_for(file: PathBuf) -> GeneratorOptions {
    // One window per example file; `*` selects the exported component.
    return GeneratorOptions {
        slint_file: file,
        component: "*".to_string(),
        kotlin_package: "test.screens".to_string(),
        output_folder: PathBuf::from("unused"),
        style_folder: None,
        app_drawn_components: Vec::new(),
    };
}

// What: `generate_with(name, component)` runs the generator on one example and returns its window text,
// support files and file name.
// Why: tests check the generated text directly, as the plan asks.
//
// In TS you'd write (pseudocode):
// ```ts
// function generateWith(name: string, component: string): [string, [string, string][], string]
// ```
fn generate_with(
    name: &str,
    component: &str,
) -> (String, Vec<(String, String)>, String) {
    // Options for this example file and requested component.
    let mut options = options_for(example_folder().join(name));
    options.component = component.to_string();
    // Run the generator; a refusal panics the test with its text.
    let files = match window_to_kotlin(&options) {
        // Success: the produced files.
        Ok(files) => files,
        // Failure: the refusal text names the file and line.
        Err(refusal) => panic!("example {name} was refused:\n{refusal}"),
    };
    // First file name and text; the rest are support files.
    let (first_name, first_text) = files[0].clone();
    // Remaining support file pairs.
    let rest = files[1..].to_vec();
    // Return window text, support files and the window file's name.
    return (first_text, rest, first_name);
}

// What: `generate(name)` generates every exported component of one example.
// Why: most examples export one window and are invoked with `*`.
//
// In TS you'd write (pseudocode):
// ```ts
// function generate(name: string) { return generateWith(name, '*'); }
// ```
fn generate(name: &str) -> (String, Vec<(String, String)>, String) {
    // Select every exported component of the example.
    return generate_with(name, "*");
}

// What: a temporary fixture with one element at line 3 is refused naming that element and line.
// Why: FlexboxLayout, ListView, Timer, TextInput and PopupWindow must stop by name and line.
fn refused_fixture(
    element: &str,
    expected_name: &str,
) {
    // A disposable folder for one fixture.
    let folder = fixture_folder();
    // Path of the fixture inside it.
    let fixture = folder.path().join("fixture.slint");
    // The refused element stands on line 3.
    let source = format!(
        "export component Refused inherits Window {{\n    width: 100px;\n    {element}\n}}\n"
    );
    // Write the fixture.
    std::fs::write(&fixture, source).expect("writing the fixture");
    // Ask the generator for it.
    let result = window_to_kotlin(&options_for(fixture));
    // It must be refused.
    let refusal = result.expect_err("the fixture must be refused");
    // The refusal names the feature and its line.
    assert!(refusal.contains(expected_name), "refusal: {refusal}");
    assert!(refusal.contains("fixture.slint:3"), "refusal: {refusal}");
}

// What: a red rectangle example keeps its written component, element field and bindings.
// Why: the smallest screen shows written names, the fill casting and the written place.
#[test]
fn one_rectangle_is_written_with_written_names() {
    // Generated window text, support files and file name.
    let (text, support, name) = generate("one_rectangle.slint");
    // The window file is named after the exported component.
    assert_eq!(name, "OneRectangle.kt");
    // The composable and state class keep the `.slint` component name.
    assert!(text.contains("open class OneRectangleState : SlintRootState()"));
    assert!(
        text.contains("fun OneRectangle(state: OneRectangleState, modifier: Modifier = Modifier)")
    );
    // One state field per written element, under a name from its id or type.
    assert!(text.contains("val rectangle = RectangleState()"));
    // The red fill binds through a solid brush cast.
    assert!(text.contains("rectangle.background.bind { SolidColor(Color(0xFFFF0000)) }"));
    // The place and size bind from the written numbers.
    assert!(text.contains("rectangle.x.bind { 10f }"));
    assert!(text.contains("rectangle.width.bind { 40f }"));
    // The tree places the rectangle at its written bounds.
    assert!(text.contains("SlintPlace(state.rectangle.x.value"));
    // The generated file carries the GPL notice and the output exception of D213.
    assert!(text.contains("GNU General Public License"));
    assert!(text.contains("As an additional permission under section 7"));
    // The support files are produced under `support/` with the same notice and package.
    assert!(
        support
            .iter()
            .any(|(path, _)| return path == "support/Props.kt")
    );
    for (_path, support_text) in &support {
        assert!(support_text.contains("package test.screens.support"));
        assert!(support_text.contains("As an additional permission under section 7"));
    }
}

// What: a text example binds its characters, font, alignment and wrap under written names.
// Why: text is the element most screens read aloud; its font properties reach Compose text.
#[test]
fn one_text_binds_its_font_and_alignment() {
    // Generated window text.
    let (text, _support, _name) = generate("one_text.slint");
    // Field named after its element type.
    assert!(text.contains("val text = TextState()"));
    // Characters.
    assert!(text.contains("text.text.bind { \"Hello\" }"));
    // Font size and weight.
    assert!(text.contains("text.fontSize.bind { 16f }"));
    assert!(text.contains("text.fontWeight.bind { (700f).toInt() }"));
    // Alignment and wrap use the support enum names.
    assert!(text.contains("text.horizontalAlignment.bind { HorizontalAlignment.Center }"));
    assert!(text.contains("text.wrap.bind { TextWrap.WordWrap }"));
}

// What: a touch area example binds its click callback, the property it changes and its screen-reader data.
// Why: what a screen reader hears comes out of the same `.slint` file.
#[test]
fn touch_area_binds_clicks_and_accessibility() {
    // Generated window text.
    let (text, _support, _name) = generate("touch_and_callback.slint");
    // The click handler is a lambda assigned to the callback's handler field.
    assert!(text.contains("ta.clicked.f = {"));
    // The handler increments the property and calls the declared callback.
    assert!(text.contains("clicks.set("));
    assert!(text.contains("chosen.f?.invoke(clicks.value)"));
    // The text reads the property, so a click changes what it draws.
    assert!(text.contains("text.text.bind { (\"clicks: \" + textOf(clicks.value)) }"));
    // The public callback and property are exposed on the state class under their written names.
    assert!(text.contains("val chosen = Cb<(Int) -> Unit>()"));
    assert!(text.contains("val clicks = Prop<Int>(0)"));
    // What a screen reader hears: the touch area is a button named "Count me".
    assert!(text.contains("ta.accessibleRole.bind { AccessibleRole.Button }"));
    assert!(text.contains("ta.accessibleLabel.bind { \"Count me\" }"));
}

// What: an example with a child component writes one state class and composable per written component.
// Why: one composable per component under its `.slint` name is the plan's rule.
#[test]
fn child_component_keeps_its_written_name() {
    // Generated window text.
    let (text, _support, _name) = generate("child_component.slint");
    // The child component keeps its written name instead of a compiler-generated one.
    assert!(text.contains("open class PillState : SlintRootState()"));
    assert!(text.contains("fun Pill(state: PillState, modifier: Modifier = Modifier)"));
    assert!(!text.contains("C_Pill"));
    assert!(!text.contains("Pill_root"));
    // The parent holds one state per written child instance and places each under its own SlintPlace.
    assert!(text.contains("val pill = PillState()"));
    assert!(text.contains("val pill1 = PillState()"));
    assert!(text.contains("Pill(state.pill)"));
    assert!(text.contains("Pill(state.pill1)"));
    assert!(text.contains("pill.x.bind { 4f }"));
    assert!(text.contains("pill1.x.bind { 50f }"));
    // The child's written fill and radius bind on its own state.
    assert!(text.contains("background.bind { SolidColor(Color(0xFF3355AA)) }"));
    assert!(text.contains("borderRadius.bind { 4f }"));
}

// What: the shortened OpenPill writes written names, one Prop type, bindings installed in the state
// init, and FocusStop's role, name and action on the component that writes them.
#[test]
fn open_pill_keeps_written_names_and_component_accessibility() {
    // Generate only the OpenPill component.
    let (text, _support, name) = generate_with("open_pill.slint", "OpenPill");
    // The file is named after the written component.
    assert_eq!(name, "OpenPill.kt");
    // State class and composable keep the written component name.
    assert!(text.contains("open class OpenPillState : SlintRootState()"));
    assert!(text.contains("fun OpenPill(state: OpenPillState, modifier: Modifier = Modifier)"));
    // One field per written element id.
    assert!(text.contains("val mLabel = TextState()"));
    assert!(text.contains("val pill = RectangleState()"));
    assert!(text.contains("val pillRow = HorizontalLayoutState()"));
    assert!(text.contains("val openGlyph = FolderOpenGlyphState()"));
    assert!(text.contains("val openLabel = TextState()"));
    assert!(text.contains("val openTouch = TouchAreaState()"));
    assert!(text.contains("val openStop = PlayerStopState()"));
    // Properties are one `Prop` type, read as `.value` and bound with `bind`.
    assert!(text.contains("mLabel.opacity.bind { 0f }"));
    assert!(text.contains("mLabel.fontSize.bind { labelSize.value }"));
    assert!(text.contains("pill.height.bind {"));
    assert!(text.contains("pill.borderRadius.bind { (pill.height.value / 2f) }"));
    assert!(text.contains("pill.y.bind { ((assignedHeight - pill.height.value) / 2f) }"));
    assert!(!text.contains("pill.height = {"));
    // Written layout and visibility become the support calls.
    assert!(text.contains("SlintHorizontalLayout(state.pillRow)"));
    assert!(
        text.contains("Cell(source = state.openLabel, visible = state.openLabel.visible.value")
    );
    // Role, name and action come from FocusStop, which PlayerStop inherits, not from the use site.
    assert!(text.contains("accessibleRole.bind { AccessibleRole.Button }"));
    assert!(text.contains("accessibleLabel.bind { spokenName.value }"));
    assert!(text.contains("actionDefault.f = { activated.f?.invoke(); Unit }"));
    assert!(text.contains("openStop.spokenName.bind { \"Open folder\" }"));
    assert!(text.contains("openStop.activated.f = { clicked.f?.invoke(); Unit }"));
    assert!(text.contains("FocusStop(state, modifier)"));
}

// What: a parent binds its child input in the state's init, never by writing state while Compose composes.
// Why: the review of 2026-12-31 found state written during composition; one binding in the state fixes it.
#[test]
fn parent_writes_child_bindings_in_the_state_init() {
    // A disposable folder for the parent/child fixture.
    let folder = fixture_folder();
    // Path of the fixture.
    let fixture = folder.path().join("parent.slint");
    // A small child with one input property and a parent binding it from its own property.
    let source = "component Child inherits Rectangle {\n    in property <string> badge;\n}\nexport component Parent inherits Window {\n    width: 100px;\n    height: 40px;\n    in property <string> heading: \"t\";\n    child := Child { badge: root.heading; }\n}\n";
    // Write the fixture.
    std::fs::write(&fixture, source).expect("writing the fixture");
    // Generate the Parent component.
    let result = window_to_kotlin(&options_for(fixture));
    // Generation succeeds.
    let files = result.expect("the parent fixture is written");
    // Window text of the produced file.
    let text = &files[0].1;
    // Find the Parent state class and the Parent composable.
    let state_start = text
        .find("open class ParentState")
        .expect("parent state class");
    let composable = text
        .find("fun Parent(state: ParentState")
        .expect("parent composable");
    // The state class holds the binding once in its init block, before Compose composes.
    let state_text = &text[state_start..composable];
    assert!(state_text.contains("init {"), "state: {state_text}");
    assert!(
        state_text.contains("child.badge.bind { heading.value }"),
        "state: {state_text}"
    );
    // The composable body calls the child composable without assigning its properties.
    let body = &text[composable..];
    assert!(body.contains("Child(state.child)"));
    assert!(!body.contains("child.badge"));
}

// What: the generated OpenPill calls the real layout support and gives each cell its layout info.
// Why: a layout cannot place a cell correctly when the cell reports zero size and the support is only a stand-in.
#[test]
fn open_pill_calls_the_real_layout_support_with_cell_info() {
    // Generated window text and support files.
    let (text, support, _name) = generate_with("open_pill.slint", "OpenPill");
    // The layout solver and box layout composables are copied into the output.
    for file in ["SlintBoxLayout.kt", "SlintBoxSolver.kt", "LayoutInfo.kt"] {
        assert!(
            support
                .iter()
                .any(|(path, _)| return path == &format!("support/{file}")),
            "missing support/{file}"
        );
    }
    // Each layout child passes its own state as the cell's layout-info source.
    assert!(
        text.contains("Cell(source = state.openGlyph"),
        "text: {text}"
    );
    assert!(
        text.contains("Cell(source = state.openLabel"),
        "text: {text}"
    );
}

// What: FlexboxLayout, ListView, Timer, TextInput and GridLayout are refused by name and line.
// Why: those features stay out of this piece and must never be skipped silently.
#[test]
fn unsupported_elements_are_refused_by_name_and_line() {
    // Each left-out element names itself at line 3.
    refused_fixture("FlexboxLayout { Rectangle { } }", "FlexboxLayout");
    refused_fixture("ListView { }", "ListView");
    refused_fixture("Timer { interval: 100ms; }", "Timer");
    refused_fixture("TextInput { }", "TextInput");
    refused_fixture("PopupWindow { }", "PopupWindow");
    refused_fixture("GridLayout { Rectangle { } }", "GridLayout");
}

// What: a `for` repeater stops the run naming the file and line.
// Why: repeaters are left out of this piece.
#[test]
fn a_repeater_is_refused_with_file_and_line() {
    // A temporary `.slint` file with a repeater on line 3.
    let folder = fixture_folder();
    // Path of the fixture inside it.
    let fixture = folder.path().join("repeat.slint");
    // Write the fixture with the repeater on a known line.
    std::fs::write(
        &fixture,
        "export component RepeatWindow inherits Window {\n    width: 100px;\n    for x in 3 : Rectangle { }\n}\n",
    )
    .expect("writing the fixture");
    // Ask the generator for it.
    let result = window_to_kotlin(&options_for(fixture));
    // It must be refused.
    let refusal = result.expect_err("a repeater must be refused");
    // The refusal names the repeater and its line.
    assert!(refusal.contains("repeater"), "refusal: {refusal}");
    assert!(refusal.contains("repeat.slint:3"), "refusal: {refusal}");
}

// What: asking for a component the file does not declare stops the run naming the component and file.
// Why: a mistyped window name must not produce an empty output in silence.
#[test]
fn a_missing_component_name_is_refused() {
    // Options naming a component the example does not have.
    let mut options = options_for(example_folder().join("one_rectangle.slint"));
    // A name no example declares.
    options.component = "NoSuchWindow".to_string();
    // Ask the generator for it.
    let result = window_to_kotlin(&options);
    // It must be refused.
    let refusal = result.expect_err("a missing component must be refused");
    // The refusal names the component and the file.
    assert!(refusal.contains("NoSuchWindow"), "refusal: {refusal}");
    assert!(
        refusal.contains("one_rectangle.slint"),
        "refusal: {refusal}"
    );
}
