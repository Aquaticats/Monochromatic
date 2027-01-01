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
// Why: a ListView without a row model and GridLayout must stop by name and line.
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

// What: an array's length becomes the Kotlin list size, so the count text follows its model.
// Why: Slint's `ArrayLength` counts the rows a model holds; a List's `size` is the same number.
#[test]
fn array_length_is_written_as_the_list_size() {
    // Generated window text, support files and file name.
    let (text, _support, name) = generate("array_length.slint");
    // The window file is named after the exported component.
    assert_eq!(name, "CountedNames.kt");
    // The count text binds the list size through the string cast.
    assert!(text.contains("countText.text.bind"), "text: {text}");
    assert!(text.contains("names.value).size"), "text: {text}");
}

// What: a color's channel reads become byte helpers on the color, so the text follows a tint.
// Why: Slint's `.red`, `.green`, `.blue` and `.alpha` are bytes from 0 to 255.
#[test]
fn color_channels_are_written_as_bytes() {
    // Generated window text, support files and file name.
    let (text, _support, name) = generate("color_channels.slint");
    // The window file is named after the exported component.
    assert_eq!(name, "ColorChannels.kt");
    // Every channel read goes through the support helper.
    assert!(text.contains("colorChannels("), "text: {text}");
    assert!(text.contains(".red"), "text: {text}");
    assert!(text.contains(".alpha"), "text: {text}");
}

// What: a text's line limit becomes Compose's max-lines, keeping the written number.
// Why: Slint's `max-lines` stops wrapped text at that many lines and elides the rest.
#[test]
fn max_lines_is_written_as_compose_max_lines() {
    // Generated window text, support files and file name.
    let (text, _support, name) = generate("max_lines.slint");
    // The window file is named after the exported component.
    assert_eq!(name, "MaxLines.kt");
    // Every limited text binds the written limit into Compose's max-lines.
    assert!(text.contains("maxLines.bind {"), "text: {text}");
    assert!(text.contains("2f"), "text: {text}");
}

// What: a styled label becomes a StyledText call drawing a Compose AnnotatedString from @markdown.
// Why: Slint's StyledText and ParseMarkdown keep the written item's words and its underlined access letter.
#[test]
fn styled_text_is_written_as_annotated_string() {
    // Generated window text, support files and file name.
    let (text, _support, name) = generate("styled_text.slint");
    // The window file is named after the exported component.
    assert_eq!(name, "StyledLabel.kt");
    // The element draws through the StyledText support view.
    assert!(text.contains("StyledText(state.rowLabel)"), "text: {text}");
    // The markdown call and its plain arguments become support helpers.
    assert!(text.contains("parseMarkdown("), "text: {text}");
    assert!(text.contains("stringToStyledText("), "text: {text}");
}

// What: Slint's styled-text features this generator does not write are refused by name and line.
// Why: bold markdown and selection are left out on purpose, never dropped silently.
#[test]
fn unsupported_markdown_and_styled_text_properties_are_refused_by_name() {
    // A disposable folder for the two fixtures.
    let folder = fixture_folder();
    // Path of the bold markdown fixture.
    let markdown_fixture = folder.path().join("markdown.slint");
    // Bold markdown is allowed by Slint and not written yet.
    let markdown_source = "export component Marked inherits Window {\n    width: 100px;\n    StyledText {\n        text: @markdown(\"**bold**\");\n    }\n}\n";
    // Write the fixture.
    std::fs::write(&markdown_fixture, markdown_source).expect("writing the fixture");
    // Ask the generator for it.
    let markdown_refusal = window_to_kotlin(&options_for(markdown_fixture))
        .expect_err("bold markdown must be refused");
    // The refusal names bold markdown and its line.
    assert!(
        markdown_refusal.contains("markdown.slint:4"),
        "refusal: {markdown_refusal}"
    );
    assert!(
        markdown_refusal.contains("bold"),
        "refusal: {markdown_refusal}"
    );
    // Path of the selection fixture.
    let selection_fixture = folder.path().join("selection.slint");
    // Selection is allowed by Slint's StyledText and not written yet.
    let selection_source = "export component Selectable inherits Window {\n    width: 100px;\n    StyledText {\n        selectable: true;\n        text: @markdown(\"plain\");\n    }\n}\n";
    // Write the fixture.
    std::fs::write(&selection_fixture, selection_source).expect("writing the fixture");
    // Ask the generator for it.
    let selection_refusal = window_to_kotlin(&options_for(selection_fixture))
        .expect_err("selectable StyledText must be refused");
    // The refusal names the property and its element at its own line.
    assert!(
        selection_refusal.contains("selection.slint:4"),
        "refusal: {selection_refusal}"
    );
    assert!(
        selection_refusal.contains("property `selectable` of `StyledText`"),
        "refusal: {selection_refusal}"
    );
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
    assert!(text.contains("val openTouch = SlintTouchAreaElementState()"));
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

// What: a FlexboxLayout emits the real flexbox layout call with its written properties and cells.
// Why: its direction, wrap, gaps and alignments must reach the support flexbox and its `for` rows are its cells.
#[test]
fn flex_rows_call_the_real_flexbox_support_with_its_cells() {
    // Generated window text and support files.
    let (text, support, _name) = generate("flex_rows.slint");
    // The real flexbox solver and layout sources travel with the output.
    for file in [
        "SlintFlexboxLayout.kt",
        "SlintFlexboxSolver.kt",
        "SlintFlexboxInfo.kt",
        "SlintFlexboxTypes.kt",
    ] {
        assert!(
            support
                .iter()
                .any(|(path, _)| return path == &format!("support/{file}")),
            "missing support/{file}"
        );
    }
    // The written layout state and its properties feed the support call.
    assert!(
        text.contains("val flex = FlexboxLayoutState()"),
        "text: {text}"
    );
    assert!(
        text.contains("SlintFlexboxLayout(state.flex)"),
        "text: {text}"
    );
    assert!(
        text.contains("flex.flexDirection.bind { FlexDirection.Row }"),
        "text: {text}"
    );
    assert!(
        text.contains("flex.flexWrap.bind { FlexWrap.Wrap }"),
        "text: {text}"
    );
    assert!(
        text.contains("flex.crossAxisAlignment.bind { CrossAxisAlignment.Start }"),
        "text: {text}"
    );
    assert!(
        text.contains("flex.crossAxisLineAlignment.bind { BoxAlignment.Start }"),
        "text: {text}"
    );
    assert!(
        text.contains("flex.spacingHorizontal.bind { 10f }"),
        "text: {text}"
    );
    assert!(
        text.contains("flex.spacingVertical.bind { 6f }"),
        "text: {text}"
    );
    // A direct child, the conditional cell and the repeated rows are cells of the real flexbox.
    assert!(text.contains("Cell(source = state.first"), "text: {text}");
    assert!(text.contains("Cell(source = "), "text: {text}");
}

// What: an empty ListView and a GridLayout are refused by name and line.
// Why: those features stay out of this piece and must never be skipped silently.
#[test]
fn unsupported_elements_are_refused_by_name_and_line() {
    // Each left-out element names itself at line 3.
    refused_fixture("ListView { }", "ListView");
    refused_fixture("GridLayout { Rectangle { } }", "GridLayout");
}

// What: a ListView becomes a SlintListViewElement list with live content-y, visible-height, viewport and policy bindings.
// Why: a listener scrolls the song list and TalkBack hears its rows in model order without a model-sized object list.
#[test]
fn a_list_view_is_written_as_a_list_of_its_model() {
    // Generated window text.
    let (text, _support, _name) = generate("list_view.slint");
    // The list field is a ListViewElementState with the runtime state attached before its bindings read it.
    assert!(
        text.contains("val results = ListViewElementState()"),
        "text: {text}"
    );
    assert!(
        text.contains("val listStateResults = rememberSlintListViewState()"),
        "text: {text}"
    );
    assert!(
        text.contains("state.results.attach(listStateResults)"),
        "text: {text}"
    );
    // One list snapshot serves the count and the rows, so a shrinking model stays in bounds.
    assert!(text.contains("element = state.results"), "text: {text}");
    assert!(text.contains("val rowList"), "text: {text}");
    assert!(text.contains("count = rowList"), "text: {text}");
    // Slint rows carry no keys, so no key or value hash is written for equal or colliding rows.
    assert!(!text.contains("key = "), "text: {text}");
    assert!(!text.contains("hashCode()"), "text: {text}");
    // The row updates its item and index at its place when the model changes.
    assert!(text.contains(".song.set(rowItem"), "text: {text}");
    assert!(text.contains(".place.set(rowIndex"), "text: {text}");
    // Each row is its own remembered scope with the model item and its index.
    assert!(text.contains("val rowItem"), "text: {text}");
    assert!(
        text.contains("remember { Scope_ListViewExample_"),
        "text: {text}"
    );
    // The list's two scroll bar policies and its live projections are written.
    assert!(
        text.contains("results.verticalScrollbarPolicy.bind { ScrollBarPolicy.AlwaysOff }"),
        "text: {text}"
    );
    assert!(
        text.contains("results.horizontalScrollbarPolicy.bind { ScrollBarPolicy.AlwaysOff }"),
        "text: {text}"
    );
    assert!(
        text.contains("verticalScrollbarPolicy = state.results.verticalScrollbarPolicy.value"),
        "text: {text}"
    );
    assert!(
        text.contains("topOffset.bind { (- results.contentY.value) }"),
        "text: {text}"
    );
    assert!(
        text.contains("totalHeight.bind { results.contentHeight.value }"),
        "text: {text}"
    );
    assert!(
        text.contains("listWidth.bind { results.viewportWidth.value }"),
        "text: {text}"
    );
    assert!(
        text.contains("shownHeight.bind { results.visibleHeight.value }"),
        "text: {text}"
    );
    // Writing viewport-y moves the list, and ensure-row-visible reveals the row it names.
    assert!(
        text.contains("results.viewportY.set((- 24f))"),
        "text: {text}"
    );
    assert!(
        text.contains("results.ensureRowVisible(revealRow.value, SlintScrollBehavior.Instant)"),
        "text: {text}"
    );
}

// What: a count model of a million rows stays one count with no list built.
// Why: a million-row list must never allocate a million row objects.
#[test]
fn a_million_row_list_stays_a_count_model() {
    // Generated window text.
    let (text, _support, _name) = generate("million_rows.slint");
    // The count is the written count expression clamped to a non-negative integer.
    assert!(
        text.contains("count = maxOf(0f, (state.rowCount.value).toFloat()).toInt()"),
        "text: {text}"
    );
    assert!(text.contains("SlintListViewElement("), "text: {text}");
    // No list of rows is constructed from the count.
    assert!(!text.contains("List(maxOf"), "text: {text}");
    assert!(!text.contains("forEachIndexed"), "text: {text}");
}

// What: an explicit content-height or content-width on a ListView is refused by its line.
// Why: a lazy list measures its own content extent, and a fixed extent would silently differ from Slint.
#[test]
fn an_explicit_list_content_size_is_refused_by_line() {
    // A disposable folder for one fixture.
    let folder = fixture_folder();
    // Path of the fixture.
    let fixture = folder.path().join("explicit.slint");
    // The ListView writes content-height on line 6.
    let source = "import { ListView } from \"std-widgets.slint\";\n\nexport component ExplicitList inherits Window {\n    width: 100px;\n    height: 100px;\n    ListView {\n        content-height: 200px;\n        for item in 2 : Rectangle { height: 20px; }\n    }\n}\n";
    // Write the fixture.
    std::fs::write(&fixture, source).expect("writing the fixture");
    // Ask the generator for it.
    let result = window_to_kotlin(&options_for(fixture));
    // It must be refused at the content-height line.
    let refusal = result.expect_err("an explicit content-height must be refused");
    assert!(refusal.contains("content-height"), "refusal: {refusal}");
    assert!(refusal.contains("explicit.slint:7"), "refusal: {refusal}");
}

// What: an `if` row writes a scope state created near its condition, and its absence leaves no cell.
// Why: the element and its state exist only while the condition is true, and a layout around it loses its place.
#[test]
fn a_conditional_row_is_written_under_its_condition() {
    // Generated window text.
    let (text, _support, _name) = generate("conditional_row.slint");
    // The conditional element's holder state is made only while its condition is true.
    assert!(text.contains("if (show.value)"), "text: {text}");
    // The drawn branch uses the held conditional state when it is present.
    assert!(
        text.contains("= state.scope_ConditionalRow_"),
        "text: {text}"
    );
    assert!(text.contains("if (scope_ConditionalRow_"), "text: {text}");
    // The conditional element keeps its Text state class under the scope class.
    assert!(text.contains(": TextState()"), "text: {text}");
    // The generated view of the conditional scope is its own composable.
    assert!(
        text.contains("private fun Scope_ConditionalRow_"),
        "text: {text}"
    );
}

// What: a `for` loop writes a row state at each place with the model item and index as ordinary state.
// Why: a row keeps its state at its place in the model and a changed row updates that place, with no stale index.
#[test]
fn repeated_rows_are_written_with_row_state_at_their_place() {
    // Generated window text.
    let (text, _support, _name) = generate("repeated_rows.slint");
    // The array property is a Kotlin List the holder syncs before the tree walks its row instances.
    assert!(text.contains("= rows.value"), "text: {text}");
    assert!(text.contains("syncList(slintModel"), "text: {text}");
    assert!(text.contains(".instances().forEachIndexed"), "text: {text}");
    // Slint rows carry no keys, so the generated loop writes none.
    assert!(!text.contains("key("), "text: {text}");
    // A row has its own generated state class held at its place.
    assert!(
        text.contains("SlintRepeatedRows<Scope_RepeatedRows_"),
        "text: {text}"
    );
    // The written item and index names become ordinary Prop fields of the row state.
    assert!(
        text.contains("val row = Prop<S_RowItem>(initialRow)"),
        "text: {text}"
    );
    assert!(
        text.contains("val index = Prop<Int>(initialIndex)"),
        "text: {text}"
    );
    // Use-site bindings in the row read those row state fields, never a binding installed by compose.
    assert!(text.contains("item.bind { row.value }"), "text: {text}");
    assert!(
        text.contains("rowIndex.bind { index.value }"),
        "text: {text}"
    );
    // A row view is its own composable so unchanged rows are skipped by Compose.
    assert!(
        text.contains("private fun Scope_RepeatedRows_"),
        "text: {text}"
    );
    // The row's item and index update at their place when the model changes.
    assert!(text.contains(".row.set(slintItem)"), "text: {text}");
    assert!(text.contains(".index.set(slintIndex)"), "text: {text}");
}

// What: an `animate` block writes a `bindAnimated` with its evaluated duration, delay, easing, iteration count and
// direction, and `animation-tick()` reads the shared frame clock.
// Why: an animation only runs the same as Slint when the generator copies every written setting.
#[test]
fn animations_and_animation_tick_are_written() {
    // Generated window text.
    let (text, _support, _name) = generate("motion.slint");
    // The animated property uses the runtime track rather than a plain binding.
    assert!(
        text.contains("r.x.bindAnimated({ SlintAnimationSpec("),
        "text: {text}"
    );
    // Every written setting reaches the spec expression.
    assert!(text.contains("duration = 250f"), "text: {text}");
    assert!(text.contains("delay = 50f"), "text: {text}");
    assert!(
        text.contains("easing = SlintEasing.cubicBezier(0.4f, 0f, 0.2f, 1f)"),
        "text: {text}"
    );
    assert!(text.contains("iterationCount = 2f"), "text: {text}");
    assert!(
        text.contains("direction = AnimationDirection.Alternate"),
        "text: {text}"
    );
    // Slint stops every animation when the system asks for less motion.
    assert!(
        text.contains("&& !SlintMotionRuntime.reducedMotion"),
        "text: {text}"
    );
    // The frame clock builtin becomes its runtime read.
    assert!(
        text.contains("tick.bind { SlintMotionRuntime.animationTickMs() }"),
        "text: {text}"
    );
}

// What: states write a selection binding and their in/out transitions choose a spec by current and previous state.
// Why: a state override without the transition settings would snap instead of animating as Slint does.
#[test]
fn states_and_transitions_are_written() {
    // Generated window text.
    let (text, _support, _name) = generate("states_and_timer.slint");
    // The state machine is created from the `when` conditions.
    assert!(
        text.contains("r.stateInfo = SlintStateSelection { (if (on.value) 1 else 0) }"),
        "text: {text}"
    );
    // The overridden property still binds the state-dependent expression.
    assert!(text.contains("r.x.bindAnimated({"), "text: {text}");
    assert!(
        text.contains("(if (on.value) 100f else 0f)"),
        "text: {text}"
    );
    // The in transition selects by the current state and the out transition by the previous one.
    assert!(
        text.contains("SlintStateMachineOf(r.stateInfo).currentState == 1"),
        "text: {text}"
    );
    assert!(
        text.contains("SlintStateMachineOf(r.stateInfo).previousState == 1"),
        "text: {text}"
    );
    assert!(text.contains("duration = 400f"), "text: {text}");
    assert!(text.contains("duration = 200f"), "text: {text}");
}

// What: a Timer writes its effect, its triggered callback and the written start, stop and restart calls.
// Why: a player timer starts, stops and restarts from pointer callbacks and must keep its interval and running state.
#[test]
fn timers_and_their_controls_are_written() {
    // Generated window text.
    let (text, _support, _name) = generate("states_and_timer.slint");
    // The timer state holds interval, running and triggered and the tree runs its effect.
    assert!(text.contains("val t = TimerState()"), "text: {text}");
    assert!(text.contains("t.interval.bind { 20f }"), "text: {text}");
    assert!(text.contains("t.running.bind { true }"), "text: {text}");
    assert!(text.contains("t.triggered.f = {"), "text: {text}");
    assert!(text.contains("TimerEffect(state.t)"), "text: {text}");
    // The three written timer methods reach the timer state.
    assert!(text.contains("t.restart()"), "text: {text}");
    assert!(text.contains("t.stop()"), "text: {text}");
    assert!(text.contains("t.start()"), "text: {text}");
}

// What: a Timer without an interval stops the run naming its line.
// Why: Slint requires every timer to say how often it fires, and a silent default would never fire or spin.
#[test]
fn a_timer_without_an_interval_is_refused() {
    // A disposable folder for one fixture.
    let folder = fixture_folder();
    // The fixture writes a Timer without an interval on line 3.
    let fixture = folder.path().join("timer.slint");
    std::fs::write(
        &fixture,
        "export component RefusedTimer inherits Window {\n    width: 100px;\n    Timer { running: true; }\n}\n",
    )
    .expect("writing the fixture");
    // Ask the generator for it.
    let refusal = window_to_kotlin(&options_for(fixture)).expect_err("the timer must be refused");
    // The refusal names the missing interval and the line.
    assert!(refusal.contains("interval"), "refusal: {refusal}");
    assert!(refusal.contains("timer.slint:3"), "refusal: {refusal}");
}

// What: an `if` inside a `for` and a `for` inside an `if` are both written.
// Why: nesting must resolve the row item from the enclosing repeated scope and the condition from the right scope.
#[test]
fn nested_conditionals_and_repeaters_are_written() {
    // The `if` inside the repeated row draws each row's note conditionally.
    let (if_in_for, _support_if, _name_if) = generate("if_in_for.slint");
    assert!(if_in_for.contains("= lines.value"), "text: {if_in_for}");
    assert!(
        if_in_for.contains("syncList(slintModel"),
        "text: {if_in_for}"
    );
    assert!(
        if_in_for.contains(".instances().forEachIndexed"),
        "text: {if_in_for}"
    );
    assert!(if_in_for.contains("if ("), "text: {if_in_for}");
    assert!(
        if_in_for.contains("line.value).note != \"\""),
        "text: {if_in_for}"
    );
    assert!(!if_in_for.contains("key("), "text: {if_in_for}");
    // The `for` inside the conditional lives in the conditional scope's composable.
    let (for_in_if, _support_for, _name_for) = generate("for_in_if.slint");
    assert!(for_in_if.contains("if ("), "text: {for_in_if}");
    assert!(
        for_in_if.contains("= outer.names.value"),
        "text: {for_in_if}"
    );
    assert!(
        for_in_if.contains("syncList(slintModel"),
        "text: {for_in_if}"
    );
    assert!(
        for_in_if.contains(".instances().forEachIndexed"),
        "text: {for_in_if}"
    );
    assert!(!for_in_if.contains("key("), "text: {for_in_if}");
}

// What: loops over a number, an array literal and an array model property all write rows.
// Why: Slint's `for` takes each of those sources and the generator must map each to a Kotlin loop.
#[test]
fn repeated_sources_are_written() {
    // Generated window text.
    let (text, _support, _name) = generate("repeated_sources.slint");
    // The number source becomes a counted holder sync.
    assert!(text.contains("syncCount("), "text: {text}");
    // The array literal and array property become lists the holder syncs before walking their row instances.
    assert!(text.contains("listOf("), "text: {text}");
    assert!(text.contains("= words.value"), "text: {text}");
    assert!(text.contains("syncList(slintModel"), "text: {text}");
    assert!(text.contains(".instances().forEachIndexed"), "text: {text}");
}

// What: `--list-what-is-missing` writes no output folder and lists every refusal once, including one the writer finds.
// Why: the count of what each screen still needs comes from one run over a shared component that is reachable several ways.
#[test]
fn list_what_is_missing_names_every_refusal_once_without_writing() {
    // A disposable folder for the fixture and the output folder that must stay absent.
    let folder = fixture_folder();
    // Path of the fixture `.slint` file.
    let fixture = folder.path().join("missing.slint");
    // Path of the output folder the listing mode must not create.
    let output = folder.path().join("out");
    // Shared is inherited by both exported screens, so the GridLayout refusal is reached more than once.
    // Second also carries an accessible-id and a function on a child element that the writer alone refuses.
    let source = "component Shared inherits Rectangle {\n    GridLayout { Rectangle { } }\n}\nexport component First inherits Shared {\n    width: 100px;\n}\nexport component Second inherits Shared {\n    width: 100px;\n    Rectangle { accessible-id: \"node\"; accessible-role: button; }\n    TouchArea {\n        function helper() { }\n        clicked => { self.helper(); }\n    }\n}\n";
    // Write the fixture.
    std::fs::write(&fixture, source).expect("writing the fixture");
    // Run the real command a person runs, with the listing flag.
    let result = std::process::Command::new(env!("CARGO_BIN_EXE_compose-from-slint"))
        .args([
            "--slint-file",
            fixture.to_str().expect("a UTF-8 fixture path"),
            "--component",
            "*",
            "--kotlin-package",
            "test.screens",
            "--output-folder",
            output.to_str().expect("a UTF-8 output path"),
            "--list-what-is-missing",
        ])
        .output()
        .expect("running the generator");
    // A listing that ran to its end is a successful command.
    assert!(
        result.status.success(),
        "stderr: {}",
        String::from_utf8_lossy(&result.stderr)
    );
    // Writing nothing means the output folder is not created.
    assert!(!output.exists(), "the listing mode wrote an output folder");
    // The list is on standard output so a script reads it without errors mixed in.
    let listed = String::from_utf8(result.stdout).expect("UTF-8 listing");
    // The GridLayout refusal appears once even though First, Second and Shared all reach the same place.
    let grid_lines: Vec<&str> = listed
        .lines()
        .filter(|line| return line.contains("`GridLayout`"))
        .collect();
    assert_eq!(grid_lines.len(), 1, "listing: {listed}");
    assert!(
        grid_lines[0].contains("missing.slint:2"),
        "listing: {listed}"
    );
    // The accessible-id is refused by the checker at its own line.
    assert!(
        listed
            .lines()
            .any(|line| return line.contains("missing.slint:9") && line.contains("accessible-id")),
        "listing: {listed}"
    );
    // The writer's own gaps appear even though the checker already refused the file.
    assert!(
        listed.lines().any(|line| {
            return line.contains("missing.slint:11") && line.contains("function `helper`");
        }),
        "listing: {listed}"
    );
}

// What: `accessibility_properties_and_actions_are_written` generates the accessibility example.
// Why: every accessibility property and action the player uses must reach the generated Kotlin
// under the written names, never refused and never dropped.
#[test]
fn accessibility_properties_and_actions_are_written() {
    // Generated window text, support files and file name.
    let (text, support, name) = generate("accessibility.slint");
    // The window file keeps the written component name.
    assert_eq!(name, "AccessibilitySample.kt");
    // The state class and composable keep the written names.
    assert!(text.contains("open class AccessibilitySampleState : SlintRootState()"));
    assert!(text.contains(
        "fun AccessibilitySample(state: AccessibilitySampleState, modifier: Modifier = Modifier)"
    ));
    // Roles and names.
    assert!(text.contains("openButton.accessibleRole.bind { AccessibleRole.Button }"));
    assert!(text.contains("openButton.accessibleLabel.bind { \"Open folder\" }"));
    assert!(text.contains("openButton.accessibleDescription.bind { \"Shows the chosen folder\" }"));
    // Checkable, checked, item place and enabled state.
    assert!(text.contains("playSwitch.accessibleCheckable.bind { true }"));
    assert!(text.contains("playSwitch.accessibleChecked.bind { playOnSelect.value }"));
    assert!(text.contains("folderA.accessibleItemIndex.bind {"));
    assert!(text.contains("folderA.accessibleItemCount.bind {"));
    assert!(text.contains("folderA.accessibleItemSelectable.bind { true }"));
    assert!(text.contains("folderA.accessibleItemSelected.bind { false }"));
    assert!(text.contains("triggerButton.accessibleEnabled.bind { enabled.value }"));
    // Expandable and expanded state with its action.
    assert!(text.contains("triggerButton.accessibleExpandable.bind { true }"));
    assert!(text.contains("triggerButton.accessibleExpanded.bind { folderOpen.value }"));
    assert!(text.contains("triggerButton.actionExpand.f = {"));
    // List and radio-group delegated focus and item count.
    assert!(text.contains("folderList.accessibleDelegateFocus.bind {"));
    assert!(text.contains("modeGroup.accessibleItemCount.bind {"));
    assert!(text.contains("modeGroup.accessibleDelegateFocus.bind { modeIndex.value }"));
    // Slider and spinbox values, limits, step and actions.
    assert!(text.contains("volumeSlider.accessibleValue.bind { \"25\" }"));
    assert!(text.contains("volumeSlider.accessibleValueMinimum.bind {"));
    assert!(text.contains("volumeSlider.accessibleValueMaximum.bind {"));
    assert!(text.contains("volumeSlider.accessibleValueStep.bind {"));
    assert!(
        text.contains("volumeSlider.actionSetValue.f = { a0 -> valueSet.f?.invoke(a0); Unit }")
    );
    assert!(text.contains("volumeSlider.actionIncrement.f = {"));
    assert!(text.contains("volumeSlider.actionDecrement.f = {"));
    assert!(text.contains("sizeSpinbox.accessibleReadOnly.bind { false }"));
    // Text input wrapper properties and live regions.
    assert!(text.contains("templateField.accessiblePlaceholderText.bind { \"Type a template\" }"));
    assert!(text.contains("templateField.accessibleReadOnly.bind { true }"));
    assert!(text.contains("politeNote.accessibleLiveRegion.bind { AccessibleLiveness.Polite }"));
    assert!(text.contains("alertNote.accessibleLiveRegion.bind { AccessibleLiveness.Assertive }"));
    assert!(text.contains("quietNote.accessibleLiveRegion.bind { AccessibleLiveness.Off }"));
    // The support file for the new state names is emitted with the same package and licence.
    assert!(
        support
            .iter()
            .any(|(path, _)| return path == "support/Accessibility.kt")
    );
}

// What: `all_accessible_role_values_are_written` generates one rectangle per Slint accessible role.
// Why: the role property accepts every value Slint's AccessibleRole enum names, not only the roles the player uses today.
#[test]
fn all_accessible_role_values_are_written() {
    // The roles in the compiler's order, each written as a source value and its Kotlin constant.
    let roles: [(&str, &str); 30] = [
        ("none", "None"),
        ("button", "Button"),
        ("checkbox", "Checkbox"),
        ("combobox", "Combobox"),
        ("groupbox", "Groupbox"),
        ("image", "Image"),
        ("list", "List"),
        ("slider", "Slider"),
        ("spinbox", "Spinbox"),
        ("tab", "Tab"),
        ("tab-list", "TabList"),
        ("tab-panel", "TabPanel"),
        ("text", "Text"),
        ("table", "Table"),
        ("tree", "Tree"),
        ("progress-indicator", "ProgressIndicator"),
        ("text-input", "TextInput"),
        ("switch", "Switch"),
        ("list-item", "ListItem"),
        ("radio-button", "RadioButton"),
        ("radio-group", "RadioGroup"),
        ("window-title-bar", "WindowTitleBar"),
        ("banner", "Banner"),
        ("complementary", "Complementary"),
        ("content-info", "ContentInfo"),
        ("form", "Form"),
        ("main", "Main"),
        ("navigation", "Navigation"),
        ("region", "Region"),
        ("search", "Search"),
    ];
    // A disposable folder for the fixture.
    let folder = fixture_folder();
    // Path of the fixture file.
    let fixture = folder.path().join("roles.slint");
    // Build one rectangle per role.
    let mut source = String::from("export component Roles inherits Window {\n    width: 100px;\n");
    for (written, _constant) in roles {
        source.push_str(&format!(
            "    Rectangle {{ accessible-role: {written}; }}\n"
        ));
    }
    source.push_str("}\n");
    // Write the fixture.
    std::fs::write(&fixture, source).expect("writing the fixture");
    // Generate every exported component.
    let files = window_to_kotlin(&options_for(fixture)).expect("every role is written");
    // The window text.
    let text = &files[0].1;
    // Each written role becomes its Kotlin constant.
    for (_written, constant) in roles {
        assert!(
            text.contains(&format!(
                "accessibleRole.bind {{ AccessibleRole.{constant} }}"
            )),
            "missing role {constant}: {text}"
        );
    }
}

// What: `refused_property_fixture(property, expected_name)` checks one property at line 4 is refused by name and line.
// Why: Slint's accessibility surface has parts the player does not use, and they stay refused rather than skipped.
fn refused_property_fixture(
    property: &str,
    expected_name: &str,
) {
    // A disposable folder for the fixture.
    let folder = fixture_folder();
    // Path of the fixture file.
    let fixture = folder.path().join("fixture.slint");
    // The property stands on line 4 of the fixture.
    let source = format!(
        "export component Refused inherits Window {{\n    width: 100px;\n    Rectangle {{\n        {property}\n    }}\n}}\n"
    );
    // Write the fixture.
    std::fs::write(&fixture, source).expect("writing the fixture");
    // Ask the generator for it.
    let refusal =
        window_to_kotlin(&options_for(fixture)).expect_err("the property must be refused");
    // The refusal names the property and its line.
    assert!(refusal.contains(expected_name), "refusal: {refusal}");
    assert!(refusal.contains("fixture.slint:4"), "refusal: {refusal}");
}

// What: `unused_accessibility_properties_stay_refused_by_name_and_line` checks three Slint accessibility parts left out.
// Why: the player never sets orientation, id or selection offsets, so they stay refused instead of written unreliably.
#[test]
fn unused_accessibility_properties_stay_refused_by_name_and_line() {
    // A text-orientation property the player never writes.
    refused_property_fixture(
        "accessible-orientation: Orientation.horizontal;",
        "accessible-orientation",
    );
    // An element id the player never writes.
    refused_property_fixture("accessible-id: \"node\";", "accessible-id");
    // A selection-offsets action the player never writes.
    refused_property_fixture(
        "accessible-action-set-selection-offsets(a, b) => { }",
        "accessible-action-set-selection-offsets",
    );
}

// What: the path example writes both a commands string and child command elements with their fills and strokes.
// Why: a Path drawn from SVG commands and a Path drawn from MoveTo, LineTo, ArcTo, CubicTo and Close children
// must keep their written names, viewbox, fill rule and stroke settings in the generated state.
#[test]
fn path_example_writes_commands_children_and_stroke() {
    // Generated window text for both Path elements.
    let (text, _support, _name) = generate("path.slint");
    // A component inheriting Path extends the Path state and draws through the support Path view.
    assert!(
        text.contains("open class ChipGlyphState : PathState()"),
        "text: {text}"
    );
    assert!(
        text.contains("fun ChipGlyph(state: ChipGlyphState"),
        "text: {text}"
    );
    assert!(text.contains("Path(state, modifier)"), "text: {text}");
    // Each Path keeps its written element id and draws through its component or the support Path view.
    assert!(text.contains("val mark = ChipGlyphState()"), "text: {text}");
    assert!(text.contains("val outline = PathState()"), "text: {text}");
    assert!(text.contains("ChipGlyph(state.mark)"), "text: {text}");
    assert!(text.contains("Path(state.outline)"), "text: {text}");
    // The commands string, fill, fill rule and viewbox bind on the state class.
    assert!(
        text.contains("commands.bind { \"M4 4 L20 4 L20 20 L4 20 Z M8 8 L16 8 L16 16 L8 16 Z\" }"),
        "text: {text}"
    );
    assert!(
        text.contains("fillRule.bind { FillRule.Evenodd }"),
        "text: {text}"
    );
    assert!(text.contains("viewboxWidth.bind { 24f }"), "text: {text}");
    assert!(text.contains("viewboxHeight.bind { 24f }"), "text: {text}");
    // The child command grammar becomes one list of path commands with its bound coordinates.
    assert!(
        text.contains("outline.elements.bind { listOf("),
        "text: {text}"
    );
    assert!(
        text.contains("PathMoveTo(x = 0.5f, y = 0.5f)"),
        "text: {text}"
    );
    assert!(
        text.contains("PathLineTo(x = 71.5f, y = 0.5f)"),
        "text: {text}"
    );
    assert!(text.contains("PathArcTo("), "text: {text}");
    assert!(text.contains("radiusX = 8f"), "text: {text}");
    assert!(text.contains("radiusY = 8f"), "text: {text}");
    assert!(text.contains("sweep = true"), "text: {text}");
    assert!(text.contains("PathCubicTo("), "text: {text}");
    assert!(text.contains("control1X = 0.5f"), "text: {text}");
    assert!(text.contains("control2Y = 0.5f"), "text: {text}");
    assert!(text.contains("PathClose()"), "text: {text}");
    // Fill, stroke, width, caps and joins bind under their written property names.
    assert!(
        text.contains("outline.fill.bind { SolidColor(Color(0xFFDDE2F9)) }"),
        "text: {text}"
    );
    assert!(
        text.contains("outline.stroke.bind { SolidColor(Color(0xFF353B4D)) }"),
        "text: {text}"
    );
    assert!(
        text.contains("outline.strokeWidth.bind { 1f }"),
        "text: {text}"
    );
    assert!(
        text.contains("outline.strokeLineCap.bind { LineCap.Butt }"),
        "text: {text}"
    );
    assert!(
        text.contains("outline.strokeLineJoin.bind { LineJoin.Round }"),
        "text: {text}"
    );
}

// What: the drop shadow example binds its blur, offsets, colour and rounded corner radius.
// Why: a raised Rectangle must keep all four drop-shadow properties in its generated state.
#[test]
fn drop_shadow_example_binds_all_four_properties() {
    // Generated window text for the raised card.
    let (text, _support, _name) = generate("drop_shadow.slint");
    // The rectangle keeps its written field and draws through the support Rectangle view.
    assert!(text.contains("val card = RectangleState()"), "text: {text}");
    assert!(text.contains("Rectangle(state.card)"), "text: {text}");
    // Blur, offsets and colour bind under their written property names.
    assert!(
        text.contains("card.dropShadowBlur.bind { 8f }"),
        "text: {text}"
    );
    assert!(
        text.contains("card.dropShadowOffsetX.bind { 2f }"),
        "text: {text}"
    );
    assert!(
        text.contains("card.dropShadowOffsetY.bind { 3f }"),
        "text: {text}"
    );
    assert!(
        text.contains("card.dropShadowColor.bind { Color(0x66000000) }"),
        "text: {text}"
    );
    assert!(
        text.contains("card.borderRadius.bind { 12f }"),
        "text: {text}"
    );
}

// What: Slint parts of Path and drop-shadow that this piece does not write are refused by name and line.
// Why: QuadraticTo, a Path property outside the written list and drop-shadow-spread must never be skipped silently.
#[test]
fn path_and_shadow_refuse_their_unwritten_parts_by_name() {
    // QuadraticTo is a Path command element Slint allows and this piece leaves out.
    refused_fixture("Path { QuadraticTo { } }", "`QuadraticTo`");
    // A Path property outside viewbox, fill, stroke and line ends/joins.
    refused_fixture("Path { fit: contain; }", "property `fit` of `Path`");
    // A stroke detail outside width, line cap and line join.
    refused_fixture(
        "Path { stroke-miter-limit: 4; }",
        "property `stroke-miter-limit` of `Path`",
    );
    // Drop-shadow spread is outside the four written drop-shadow properties.
    refused_fixture(
        "Rectangle { drop-shadow-spread: 2px; }",
        "property `drop-shadow-spread` of `Rectangle`",
    );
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

// What: a Flickable example writes its content bounds, read and written offsets, interaction flags and callback.
// Why: the player's screens live in Flickables, so the generator maps Slint Flickable to its scroll element.
#[test]
fn flickable_writes_content_bounds_offsets_and_callback() {
    // Generated window text from the example cut from the player's Settings page.
    let (text, _support, name) = generate("flickable.slint");
    // The window file keeps the written component name.
    assert_eq!(name, "FlickablePane.kt");
    // One Flickable state field under the written id.
    assert!(
        text.contains("val flick = FlickableElementState()"),
        "text: {text}"
    );
    // The content size and offsets are bound under their written names.
    assert!(
        text.contains("flick.contentWidth.bind { 260f }"),
        "text: {text}"
    );
    assert!(
        text.contains("flick.contentHeight.bind { 240f }"),
        "text: {text}"
    );
    assert!(
        text.contains("flick.contentX.bind { scrollX.value }"),
        "text: {text}"
    );
    assert!(
        text.contains("flick.contentY.bind { scrollY.value }"),
        "text: {text}"
    );
    // The interaction flags and the flicked callback travel with the element.
    assert!(
        text.contains("flick.interactive.bind { true }"),
        "text: {text}"
    );
    assert!(
        text.contains("flick.mouseDragPanEnabled.bind { false }"),
        "text: {text}"
    );
    assert!(text.contains("flick.flicked.f = {"), "text: {text}");
    // The composable calls the scroll support and attaches the remembered runtime state.
    assert!(
        text.contains("SlintFlickableElement(state.flick)"),
        "text: {text}"
    );
    assert!(
        text.contains("rememberSlintFlickableState()"),
        "text: {text}"
    );
    // Writing content-y in a callback reaches the live scroll property.
    assert!(text.contains("flick.contentY.set("), "text: {text}");
    // A changed content-y handler registers on the live scroll property and observes it in composition.
    assert!(text.contains("flick.contentY.onChanged {"), "text: {text}");
    assert!(
        text.contains("state.flick.contentY.observe()"),
        "text: {text}"
    );
}

// What: a ScrollView example writes the scroll view element with its policies and bars over the content.
// Why: Slint std-widgets ScrollView is a scroll container with its own bars, which the support draws.
#[test]
fn scroll_view_writes_policies_and_content() {
    // Generated window text from the ScrollView example.
    let (text, _support, name) = generate("scroll_view.slint");
    // The window file keeps the written component name.
    assert_eq!(name, "ScrollViewPane.kt");
    // The ScrollView is one state field with its scroll view support class.
    assert!(
        text.contains("val view = ScrollViewElementState()"),
        "text: {text}"
    );
    // Policies, content size and offset and the mouse drag flag bind under their written names.
    assert!(
        text.contains("view.verticalScrollbarPolicy.bind { ScrollBarPolicy.AlwaysOn }"),
        "text: {text}"
    );
    assert!(
        text.contains("view.horizontalScrollbarPolicy.bind { ScrollBarPolicy.AsNeeded }"),
        "text: {text}"
    );
    assert!(
        text.contains("view.contentWidth.bind { 300f }"),
        "text: {text}"
    );
    assert!(
        text.contains("view.contentHeight.bind { 300f }"),
        "text: {text}"
    );
    assert!(
        text.contains("view.contentY.bind { scrollY.value }"),
        "text: {text}"
    );
    assert!(
        text.contains("view.mouseDragPanEnabled.bind { false }"),
        "text: {text}"
    );
    // The composable calls the ScrollView support with its bars.
    assert!(
        text.contains("SlintScrollViewElement(state.view)"),
        "text: {text}"
    );
}

// What: a Flickable function Slint allows but this piece does not write is refused by name and line.
// Why: scroll-to takes a point and a scroll behavior; neither has a Compose mapping in this piece.
#[test]
fn flickable_scroll_to_is_refused_by_name() {
    // A disposable folder for the fixture.
    let folder = fixture_folder();
    // Path of the fixture inside it.
    let fixture = folder.path().join("flickable_scroll_to.slint");
    // The unsupported call stands on line 7.
    let source = "export component ScrollToFixture inherits Window {\n    width: 100px;\n    height: 100px;\n    flick := Flickable {\n        content-height: 200px;\n        init => {\n            flick.scroll-to({ x: 0px, y: 50px }, ScrollBehavior.instant);\n        }\n    }\n}\n";
    // Write the fixture.
    std::fs::write(&fixture, source).expect("writing the fixture");
    // Ask the generator for it.
    let result = window_to_kotlin(&options_for(fixture));
    // It must be refused.
    let refusal = result.expect_err("the fixture must be refused");
    // The refusal names the scroll-to function and its init binding line.
    assert!(refusal.contains("scroll-to"), "refusal: {refusal}");
    assert!(
        refusal.contains("flickable_scroll_to.slint:6"),
        "refusal: {refusal}"
    );
}

// What: a row of focusable stops writes the real focus support calls, key event types and every focus callback.
// Why: a listener tabs, activates and clears focus through the generated calls, never through a stand-in.
#[test]
fn focus_row_is_written_as_the_focus_support() {
    // Generated window text and support files of the focus row example.
    let (text, support, name) = generate("focus_row.slint");
    // The window file keeps the written component name.
    assert_eq!(name, "FocusRow.kt");
    // The focus scope state class uses the real support state.
    assert!(text.contains("SlintFocusScopeElementState"), "text: {text}");
    // The component root creates a focus host and each scope draws through the support wrapper.
    assert!(text.contains("SlintFocusHost"), "text: {text}");
    assert!(
        text.contains("SlintFocusScopeElement(state = state"),
        "text: {text}"
    );
    // Focus calls from init, a handler and a function are written as calls on the state object.
    assert!(text.contains("alpha.focus()"), "text: {text}");
    assert!(text.contains("gamma.focus()"), "text: {text}");
    assert!(text.contains("alpha.clearFocus()"), "text: {text}");
    // Forward focus becomes a generated focus method on the component that carries it.
    assert!(text.contains("override fun focus()"), "text: {text}");
    assert!(text.contains("override fun clearFocus()"), "text: {text}");
    // Focus callbacks take Slint's reason and key event types.
    assert!(text.contains("SlintFocusReason"), "text: {text}");
    assert!(text.contains("focusGained.f = {"), "text: {text}");
    assert!(text.contains("focusChanged.f = {"), "text: {text}");
    assert!(text.contains("keyPressed.f ="), "text: {text}");
    // The support files carry the real focus and key support.
    for file in [
        "support/SlintFocusScope.kt",
        "support/SlintFocusHost.kt",
        "support/SlintKeyEvents.kt",
    ] {
        assert!(
            support.iter().any(|(path, _)| return path == file),
            "missing support file {file}"
        );
    }
}

// What: a root focus scope hears Ctrl+F through its capture handler and keeps the key event fields.
// Why: Slint's root key scope sees every key before the focused field and reads text, modifiers and repeat.
#[test]
fn root_key_scope_writes_capture_and_normal_key_callbacks() {
    // Generated window text of the root key scope example.
    let (text, _support, name) = generate("root_key_scope.slint");
    // The window file keeps the written component name.
    assert_eq!(name, "RootKeyScope.kt");
    // Capture and normal key callbacks are both written.
    assert!(text.contains("captureKeyPressed.f ="), "text: {text}");
    assert!(text.contains("captureKeyReleased.f ="), "text: {text}");
    assert!(text.contains("keyPressed.f ="), "text: {text}");
    assert!(text.contains("keyReleased.f ="), "text: {text}");
    // Key constants arrive as their Slint text and modifiers and repeat are read from the event.
    assert!(text.contains("\"f\""), "text: {text}");
    assert!(text.contains("modifiers).control"), "text: {text}");
    assert!(text.contains("repeat"), "text: {text}");
    // Accept and reject map to the support EventResult enum.
    assert!(text.contains("EventResult.Accept"), "text: {text}");
    assert!(text.contains("EventResult.Reject"), "text: {text}");
}

// What: a focus scope inside an if and inside a list row keeps its state at its place in the model.
// Why: the ringed row moves with the arrow keys and opens with Enter, and a conditional scope exists only while true.
#[test]
fn focus_list_writes_scopes_inside_if_and_for_rows() {
    // Generated window text of the focus list example.
    let (text, _support, name) = generate("focus_list.slint");
    // The window file keeps the written component name.
    assert_eq!(name, "FocusList.kt");
    // The list scope and the row scope draw through the focus support wrapper.
    assert!(
        text.contains("SlintFocusScopeElement(state = state"),
        "text: {text}"
    );
    // The conditional scope state is held and drawn only while its condition is true.
    assert!(text.contains("var scope_FocusList_"), "text: {text}");
    assert!(text.contains("if (scope_FocusList_"), "text: {text}");
    assert!(
        text.contains(": SlintFocusScopeElementState()"),
        "text: {text}"
    );
    // Arrow keys and Return are handled in the list scope's key handler.
    assert!(text.contains("keyPressed.f ="), "text: {text}");
    // The condition and the model stay one expression, not copied rows.
    assert!(text.contains("forEachIndexed"), "text: {text}");
}

// What: a touch area writes pointer events, movement, wheel events, hover, pressed and mouse coordinates.
// Why: a listener's press, move, wheel, hover and press coordinates reach the generated callbacks and state.
#[test]
fn touch_area_is_written_as_the_touch_support() {
    // Generated window text and support files of the touch events example.
    let (text, support, name) = generate("touch_events.slint");
    // The window file keeps the written component name.
    assert_eq!(name, "TouchEvents.kt");
    // The touch area state class uses the real support state and wrapper.
    assert!(text.contains("SlintTouchAreaElementState"), "text: {text}");
    assert!(
        text.contains("SlintTouchAreaElement(state."),
        "text: {text}"
    );
    // All callbacks and properties are written under the support field names.
    assert!(text.contains("pointerEvent.f = {"), "text: {text}");
    assert!(text.contains("moved.f = {"), "text: {text}");
    assert!(text.contains("scrollEvent.f ="), "text: {text}");
    assert!(text.contains("clicked.f = {"), "text: {text}");
    assert!(text.contains("mouseX.value"), "text: {text}");
    assert!(text.contains("pressedY.value"), "text: {text}");
    assert!(text.contains("absoluteY.value"), "text: {text}");
    assert!(text.contains("hasHover.onChanged {"), "text: {text}");
    assert!(text.contains("pressed.onChanged {"), "text: {text}");
    // The support files carry the real touch, key and scroll-container support.
    for file in [
        "support/SlintTouchInput.kt",
        "support/SlintScrollContainer.kt",
        "support/SlintListView.kt",
    ] {
        assert!(
            support.iter().any(|(path, _)| return path == file),
            "missing support file {file}"
        );
    }
    // The generator's old touch stand-in is gone from the copied support.
    let items = support
        .iter()
        .find(|(path, _)| return path == "support/Items.kt")
        .map(|(_path, file_text)| return file_text);
    let items_text = items.expect("Items.kt support file");
    assert!(
        !items_text.contains("class TouchAreaState"),
        "Items.kt: {items_text}"
    );
}

// What: the long press example writes pointer events and changed pressed through the real touch support.
// Why: a hold opens the menu and a release after opening plays no row.
#[test]
fn touch_long_press_is_written_as_the_touch_support() {
    // Generated window text of the long press example.
    let (text, _support, name) = generate("touch_long_press.slint");
    // The window file keeps the written component name.
    assert_eq!(name, "TouchLongPress.kt");
    // The row touch area uses the real touch support.
    assert!(text.contains("SlintTouchAreaElementState"), "text: {text}");
    assert!(text.contains("pointerEvent.f = {"), "text: {text}");
    // The row's clicked handler reads the suppress property.
    assert!(text.contains("clicked.f = {"), "text: {text}");
}

// What: Slint's double-clicked callback on TouchArea is refused by its name and line.
// Why: this piece writes click, movement, pointer and wheel events; double click stays left out and refused.
#[test]
fn touch_double_clicked_is_refused_by_name_and_line() {
    // A disposable folder for the fixture.
    let folder = fixture_folder();
    // Path of the fixture inside it.
    let fixture = folder.path().join("double_click.slint");
    // The unsupported callback stands on line 4.
    let source = "export component DoubleClick inherits Window {\n    width: 100px;\n    TouchArea {\n        double-clicked => { }\n    }\n}\n";
    // Write the fixture.
    std::fs::write(&fixture, source).expect("writing the fixture");
    // Ask the generator for it.
    let result = window_to_kotlin(&options_for(fixture));
    // It must be refused.
    let refusal = result.expect_err("double-clicked must be refused");
    // The refusal names the callback and its line.
    assert!(refusal.contains("double-clicked"), "refusal: {refusal}");
    assert!(
        refusal.contains("double_click.slint:4"),
        "refusal: {refusal}"
    );
}

// What: Slint's KeyBinding element is refused by its name and line.
// Why: the player does not use KeyBinding; its shortcuts travel through focus scope key handlers and shared Rust.
#[test]
fn key_binding_is_refused_by_name_and_line() {
    // A disposable folder for the fixture.
    let folder = fixture_folder();
    // Path of the fixture inside it.
    let fixture = folder.path().join("key_binding.slint");
    // The unsupported element stands on line 4.
    let source = "export component Shortcut inherits Window {\n    width: 100px;\n    FocusScope {\n        KeyBinding { keys: @keys(Control + F); }\n    }\n}\n";
    // Write the fixture.
    std::fs::write(&fixture, source).expect("writing the fixture");
    // Ask the generator for it.
    let result = window_to_kotlin(&options_for(fixture));
    // It must be refused.
    let refusal = result.expect_err("KeyBinding must be refused");
    // The refusal names KeyBinding and its line.
    assert!(refusal.contains("KeyBinding"), "refusal: {refusal}");
    assert!(
        refusal.contains("key_binding.slint:4"),
        "refusal: {refusal}"
    );
}

// What: Slint's PointerEvent modifiers field is refused by name and line.
// Why: the touch support event carries the local place and finger id but no modifier flags.
#[test]
fn pointer_event_modifiers_is_refused_by_name_and_line() {
    // A disposable folder for the fixture.
    let folder = fixture_folder();
    // Path of the fixture inside it.
    let fixture = folder.path().join("pointer_modifiers.slint");
    // The unsupported field read stands in the pointer-event handler on line 4.
    let source = "export component PointerModifiers inherits Window {\n    width: 100px;\n    TouchArea {\n        pointer-event(event) => { if (event.modifiers.control) { } }\n    }\n}\n";
    // Write the fixture.
    std::fs::write(&fixture, source).expect("writing the fixture");
    // Ask the generator for it.
    let result = window_to_kotlin(&options_for(fixture));
    // It must be refused.
    let refusal = result.expect_err("PointerEvent.modifiers must be refused");
    // The refusal names the field, its event and its line.
    assert!(refusal.contains("modifiers"), "refusal: {refusal}");
    assert!(refusal.contains("PointerEvent"), "refusal: {refusal}");
    assert!(
        refusal.contains("pointer_modifiers.slint:4"),
        "refusal: {refusal}"
    );
}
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
// Why: a ListView without a row model and GridLayout must stop by name and line.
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

// What: an array's length becomes the Kotlin list size, so the count text follows its model.
// Why: Slint's `ArrayLength` counts the rows a model holds; a List's `size` is the same number.
#[test]
fn array_length_is_written_as_the_list_size() {
    // Generated window text, support files and file name.
    let (text, _support, name) = generate("array_length.slint");
    // The window file is named after the exported component.
    assert_eq!(name, "CountedNames.kt");
    // The count text binds the list size through the string cast.
    assert!(text.contains("countText.text.bind"), "text: {text}");
    assert!(text.contains("names.value).size"), "text: {text}");
}

// What: a color's channel reads become byte helpers on the color, so the text follows a tint.
// Why: Slint's `.red`, `.green`, `.blue` and `.alpha` are bytes from 0 to 255.
#[test]
fn color_channels_are_written_as_bytes() {
    // Generated window text, support files and file name.
    let (text, _support, name) = generate("color_channels.slint");
    // The window file is named after the exported component.
    assert_eq!(name, "ColorChannels.kt");
    // Every channel read goes through the support helper.
    assert!(text.contains("colorChannels("), "text: {text}");
    assert!(text.contains(".red"), "text: {text}");
    assert!(text.contains(".alpha"), "text: {text}");
}

// What: a text's line limit becomes Compose's max-lines, keeping the written number.
// Why: Slint's `max-lines` stops wrapped text at that many lines and elides the rest.
#[test]
fn max_lines_is_written_as_compose_max_lines() {
    // Generated window text, support files and file name.
    let (text, _support, name) = generate("max_lines.slint");
    // The window file is named after the exported component.
    assert_eq!(name, "MaxLines.kt");
    // Every limited text binds the written limit into Compose's max-lines.
    assert!(text.contains("maxLines.bind {"), "text: {text}");
    assert!(text.contains("2f"), "text: {text}");
}

// What: a styled label becomes a StyledText call drawing a Compose AnnotatedString from @markdown.
// Why: Slint's StyledText and ParseMarkdown keep the written item's words and its underlined access letter.
#[test]
fn styled_text_is_written_as_annotated_string() {
    // Generated window text, support files and file name.
    let (text, _support, name) = generate("styled_text.slint");
    // The window file is named after the exported component.
    assert_eq!(name, "StyledLabel.kt");
    // The element draws through the StyledText support view.
    assert!(text.contains("StyledText(state.rowLabel)"), "text: {text}");
    // The markdown call and its plain arguments become support helpers.
    assert!(text.contains("parseMarkdown("), "text: {text}");
    assert!(text.contains("stringToStyledText("), "text: {text}");
}

// What: Slint's styled-text features this generator does not write are refused by name and line.
// Why: bold markdown and selection are left out on purpose, never dropped silently.
#[test]
fn unsupported_markdown_and_styled_text_properties_are_refused_by_name() {
    // A disposable folder for the two fixtures.
    let folder = fixture_folder();
    // Path of the bold markdown fixture.
    let markdown_fixture = folder.path().join("markdown.slint");
    // Bold markdown is allowed by Slint and not written yet.
    let markdown_source = "export component Marked inherits Window {\n    width: 100px;\n    StyledText {\n        text: @markdown(\"**bold**\");\n    }\n}\n";
    // Write the fixture.
    std::fs::write(&markdown_fixture, markdown_source).expect("writing the fixture");
    // Ask the generator for it.
    let markdown_refusal = window_to_kotlin(&options_for(markdown_fixture))
        .expect_err("bold markdown must be refused");
    // The refusal names bold markdown and its line.
    assert!(
        markdown_refusal.contains("markdown.slint:4"),
        "refusal: {markdown_refusal}"
    );
    assert!(
        markdown_refusal.contains("bold"),
        "refusal: {markdown_refusal}"
    );
    // Path of the selection fixture.
    let selection_fixture = folder.path().join("selection.slint");
    // Selection is allowed by Slint's StyledText and not written yet.
    let selection_source = "export component Selectable inherits Window {\n    width: 100px;\n    StyledText {\n        selectable: true;\n        text: @markdown(\"plain\");\n    }\n}\n";
    // Write the fixture.
    std::fs::write(&selection_fixture, selection_source).expect("writing the fixture");
    // Ask the generator for it.
    let selection_refusal = window_to_kotlin(&options_for(selection_fixture))
        .expect_err("selectable StyledText must be refused");
    // The refusal names the property and its element at its own line.
    assert!(
        selection_refusal.contains("selection.slint:4"),
        "refusal: {selection_refusal}"
    );
    assert!(
        selection_refusal.contains("property `selectable` of `StyledText`"),
        "refusal: {selection_refusal}"
    );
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
    assert!(text.contains("val openTouch = SlintTouchAreaElementState()"));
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

// What: a FlexboxLayout emits the real flexbox layout call with its written properties and cells.
// Why: its direction, wrap, gaps and alignments must reach the support flexbox and its `for` rows are its cells.
#[test]
fn flex_rows_call_the_real_flexbox_support_with_its_cells() {
    // Generated window text and support files.
    let (text, support, _name) = generate("flex_rows.slint");
    // The real flexbox solver and layout sources travel with the output.
    for file in [
        "SlintFlexboxLayout.kt",
        "SlintFlexboxSolver.kt",
        "SlintFlexboxInfo.kt",
        "SlintFlexboxTypes.kt",
    ] {
        assert!(
            support
                .iter()
                .any(|(path, _)| return path == &format!("support/{file}")),
            "missing support/{file}"
        );
    }
    // The written layout state and its properties feed the support call.
    assert!(
        text.contains("val flex = FlexboxLayoutState()"),
        "text: {text}"
    );
    assert!(
        text.contains("SlintFlexboxLayout(state.flex)"),
        "text: {text}"
    );
    assert!(
        text.contains("flex.flexDirection.bind { FlexDirection.Row }"),
        "text: {text}"
    );
    assert!(
        text.contains("flex.flexWrap.bind { FlexWrap.Wrap }"),
        "text: {text}"
    );
    assert!(
        text.contains("flex.crossAxisAlignment.bind { CrossAxisAlignment.Start }"),
        "text: {text}"
    );
    assert!(
        text.contains("flex.crossAxisLineAlignment.bind { BoxAlignment.Start }"),
        "text: {text}"
    );
    assert!(
        text.contains("flex.spacingHorizontal.bind { 10f }"),
        "text: {text}"
    );
    assert!(
        text.contains("flex.spacingVertical.bind { 6f }"),
        "text: {text}"
    );
    // A direct child, the conditional cell and the repeated rows are cells of the real flexbox.
    assert!(text.contains("Cell(source = state.first"), "text: {text}");
    assert!(text.contains("Cell(source = "), "text: {text}");
}

// What: an empty ListView and a GridLayout are refused by name and line.
// Why: those features stay out of this piece and must never be skipped silently.
#[test]
fn unsupported_elements_are_refused_by_name_and_line() {
    // Each left-out element names itself at line 3.
    refused_fixture("ListView { }", "ListView");
    refused_fixture("GridLayout { Rectangle { } }", "GridLayout");
}

// What: a ListView becomes a SlintListViewElement list with live content-y, visible-height, viewport and policy bindings.
// Why: a listener scrolls the song list and TalkBack hears its rows in model order without a model-sized object list.
#[test]
fn a_list_view_is_written_as_a_list_of_its_model() {
    // Generated window text.
    let (text, _support, _name) = generate("list_view.slint");
    // The list field is a ListViewElementState with the runtime state attached before its bindings read it.
    assert!(
        text.contains("val results = ListViewElementState()"),
        "text: {text}"
    );
    assert!(
        text.contains("val listStateResults = rememberSlintListViewState()"),
        "text: {text}"
    );
    assert!(
        text.contains("state.results.attach(listStateResults)"),
        "text: {text}"
    );
    // One list snapshot serves the count and the rows, so a shrinking model stays in bounds.
    assert!(text.contains("element = state.results"), "text: {text}");
    assert!(text.contains("val rowList"), "text: {text}");
    assert!(text.contains("count = rowList"), "text: {text}");
    // Slint rows carry no keys, so no key or value hash is written for equal or colliding rows.
    assert!(!text.contains("key = "), "text: {text}");
    assert!(!text.contains("hashCode()"), "text: {text}");
    // The row updates its item and index at its place when the model changes.
    assert!(text.contains(".song.set(rowItem"), "text: {text}");
    assert!(text.contains(".place.set(rowIndex"), "text: {text}");
    // Each row is its own remembered scope with the model item and its index.
    assert!(text.contains("val rowItem"), "text: {text}");
    assert!(
        text.contains("remember { Scope_ListViewExample_"),
        "text: {text}"
    );
    // The list's two scroll bar policies and its live projections are written.
    assert!(
        text.contains("results.verticalScrollbarPolicy.bind { ScrollBarPolicy.AlwaysOff }"),
        "text: {text}"
    );
    assert!(
        text.contains("results.horizontalScrollbarPolicy.bind { ScrollBarPolicy.AlwaysOff }"),
        "text: {text}"
    );
    assert!(
        text.contains("verticalScrollbarPolicy = state.results.verticalScrollbarPolicy.value"),
        "text: {text}"
    );
    assert!(
        text.contains("topOffset.bind { (- results.contentY.value) }"),
        "text: {text}"
    );
    assert!(
        text.contains("totalHeight.bind { results.contentHeight.value }"),
        "text: {text}"
    );
    assert!(
        text.contains("listWidth.bind { results.viewportWidth.value }"),
        "text: {text}"
    );
    assert!(
        text.contains("shownHeight.bind { results.visibleHeight.value }"),
        "text: {text}"
    );
    // Writing viewport-y moves the list, and ensure-row-visible reveals the row it names.
    assert!(
        text.contains("results.viewportY.set((- 24f))"),
        "text: {text}"
    );
    assert!(
        text.contains("results.ensureRowVisible(revealRow.value, SlintScrollBehavior.Instant)"),
        "text: {text}"
    );
}

// What: a count model of a million rows stays one count with no list built.
// Why: a million-row list must never allocate a million row objects.
#[test]
fn a_million_row_list_stays_a_count_model() {
    // Generated window text.
    let (text, _support, _name) = generate("million_rows.slint");
    // The count is the written count expression clamped to a non-negative integer.
    assert!(
        text.contains("count = maxOf(0f, (state.rowCount.value).toFloat()).toInt()"),
        "text: {text}"
    );
    assert!(text.contains("SlintListViewElement("), "text: {text}");
    // No list of rows is constructed from the count.
    assert!(!text.contains("List(maxOf"), "text: {text}");
    assert!(!text.contains("forEachIndexed"), "text: {text}");
}

// What: an explicit content-height or content-width on a ListView is refused by its line.
// Why: a lazy list measures its own content extent, and a fixed extent would silently differ from Slint.
#[test]
fn an_explicit_list_content_size_is_refused_by_line() {
    // A disposable folder for one fixture.
    let folder = fixture_folder();
    // Path of the fixture.
    let fixture = folder.path().join("explicit.slint");
    // The ListView writes content-height on line 6.
    let source = "import { ListView } from \"std-widgets.slint\";\n\nexport component ExplicitList inherits Window {\n    width: 100px;\n    height: 100px;\n    ListView {\n        content-height: 200px;\n        for item in 2 : Rectangle { height: 20px; }\n    }\n}\n";
    // Write the fixture.
    std::fs::write(&fixture, source).expect("writing the fixture");
    // Ask the generator for it.
    let result = window_to_kotlin(&options_for(fixture));
    // It must be refused at the content-height line.
    let refusal = result.expect_err("an explicit content-height must be refused");
    assert!(refusal.contains("content-height"), "refusal: {refusal}");
    assert!(refusal.contains("explicit.slint:7"), "refusal: {refusal}");
}

// What: an `if` row writes a scope state created near its condition, and its absence leaves no cell.
// Why: the element and its state exist only while the condition is true, and a layout around it loses its place.
#[test]
fn a_conditional_row_is_written_under_its_condition() {
    // Generated window text.
    let (text, _support, _name) = generate("conditional_row.slint");
    // The conditional element's holder state is made only while its condition is true.
    assert!(text.contains("if (show.value)"), "text: {text}");
    // The drawn branch uses the held conditional state when it is present.
    assert!(
        text.contains("= state.scope_ConditionalRow_"),
        "text: {text}"
    );
    assert!(text.contains("if (scope_ConditionalRow_"), "text: {text}");
    // The conditional element keeps its Text state class under the scope class.
    assert!(text.contains(": TextState()"), "text: {text}");
    // The generated view of the conditional scope is its own composable.
    assert!(
        text.contains("private fun Scope_ConditionalRow_"),
        "text: {text}"
    );
}

// What: a `for` loop writes a row state at each place with the model item and index as ordinary state.
// Why: a row keeps its state at its place in the model and a changed row updates that place, with no stale index.
#[test]
fn repeated_rows_are_written_with_row_state_at_their_place() {
    // Generated window text.
    let (text, _support, _name) = generate("repeated_rows.slint");
    // The array property is a Kotlin List the holder syncs before the tree walks its row instances.
    assert!(text.contains("= rows.value"), "text: {text}");
    assert!(text.contains("syncList(slintModel"), "text: {text}");
    assert!(text.contains(".instances().forEachIndexed"), "text: {text}");
    // Slint rows carry no keys, so the generated loop writes none.
    assert!(!text.contains("key("), "text: {text}");
    // A row has its own generated state class held at its place.
    assert!(
        text.contains("SlintRepeatedRows<Scope_RepeatedRows_"),
        "text: {text}"
    );
    // The written item and index names become ordinary Prop fields of the row state.
    assert!(
        text.contains("val row = Prop<S_RowItem>(initialRow)"),
        "text: {text}"
    );
    assert!(
        text.contains("val index = Prop<Int>(initialIndex)"),
        "text: {text}"
    );
    // Use-site bindings in the row read those row state fields, never a binding installed by compose.
    assert!(text.contains("item.bind { row.value }"), "text: {text}");
    assert!(
        text.contains("rowIndex.bind { index.value }"),
        "text: {text}"
    );
    // A row view is its own composable so unchanged rows are skipped by Compose.
    assert!(
        text.contains("private fun Scope_RepeatedRows_"),
        "text: {text}"
    );
    // The row's item and index update at their place when the model changes.
    assert!(text.contains(".row.set(slintItem)"), "text: {text}");
    assert!(text.contains(".index.set(slintIndex)"), "text: {text}");
}

// What: an `animate` block writes a `bindAnimated` with its evaluated duration, delay, easing, iteration count and
// direction, and `animation-tick()` reads the shared frame clock.
// Why: an animation only runs the same as Slint when the generator copies every written setting.
#[test]
fn animations_and_animation_tick_are_written() {
    // Generated window text.
    let (text, _support, _name) = generate("motion.slint");
    // The animated property uses the runtime track rather than a plain binding.
    assert!(
        text.contains("r.x.bindAnimated({ SlintAnimationSpec("),
        "text: {text}"
    );
    // Every written setting reaches the spec expression.
    assert!(text.contains("duration = 250f"), "text: {text}");
    assert!(text.contains("delay = 50f"), "text: {text}");
    assert!(
        text.contains("easing = SlintEasing.cubicBezier(0.4f, 0f, 0.2f, 1f)"),
        "text: {text}"
    );
    assert!(text.contains("iterationCount = 2f"), "text: {text}");
    assert!(
        text.contains("direction = AnimationDirection.Alternate"),
        "text: {text}"
    );
    // Slint stops every animation when the system asks for less motion.
    assert!(
        text.contains("&& !SlintMotionRuntime.reducedMotion"),
        "text: {text}"
    );
    // The frame clock builtin becomes its runtime read.
    assert!(
        text.contains("tick.bind { SlintMotionRuntime.animationTickMs() }"),
        "text: {text}"
    );
}

// What: states write a selection binding and their in/out transitions choose a spec by current and previous state.
// Why: a state override without the transition settings would snap instead of animating as Slint does.
#[test]
fn states_and_transitions_are_written() {
    // Generated window text.
    let (text, _support, _name) = generate("states_and_timer.slint");
    // The state machine is created from the `when` conditions.
    assert!(
        text.contains("r.stateInfo = SlintStateSelection { (if (on.value) 1 else 0) }"),
        "text: {text}"
    );
    // The overridden property still binds the state-dependent expression.
    assert!(text.contains("r.x.bindAnimated({"), "text: {text}");
    assert!(
        text.contains("(if (on.value) 100f else 0f)"),
        "text: {text}"
    );
    // The in transition selects by the current state and the out transition by the previous one.
    assert!(
        text.contains("SlintStateMachineOf(r.stateInfo).currentState == 1"),
        "text: {text}"
    );
    assert!(
        text.contains("SlintStateMachineOf(r.stateInfo).previousState == 1"),
        "text: {text}"
    );
    assert!(text.contains("duration = 400f"), "text: {text}");
    assert!(text.contains("duration = 200f"), "text: {text}");
}

// What: a Timer writes its effect, its triggered callback and the written start, stop and restart calls.
// Why: a player timer starts, stops and restarts from pointer callbacks and must keep its interval and running state.
#[test]
fn timers_and_their_controls_are_written() {
    // Generated window text.
    let (text, _support, _name) = generate("states_and_timer.slint");
    // The timer state holds interval, running and triggered and the tree runs its effect.
    assert!(text.contains("val t = TimerState()"), "text: {text}");
    assert!(text.contains("t.interval.bind { 20f }"), "text: {text}");
    assert!(text.contains("t.running.bind { true }"), "text: {text}");
    assert!(text.contains("t.triggered.f = {"), "text: {text}");
    assert!(text.contains("TimerEffect(state.t)"), "text: {text}");
    // The three written timer methods reach the timer state.
    assert!(text.contains("t.restart()"), "text: {text}");
    assert!(text.contains("t.stop()"), "text: {text}");
    assert!(text.contains("t.start()"), "text: {text}");
}

// What: a Timer without an interval stops the run naming its line.
// Why: Slint requires every timer to say how often it fires, and a silent default would never fire or spin.
#[test]
fn a_timer_without_an_interval_is_refused() {
    // A disposable folder for one fixture.
    let folder = fixture_folder();
    // The fixture writes a Timer without an interval on line 3.
    let fixture = folder.path().join("timer.slint");
    std::fs::write(
        &fixture,
        "export component RefusedTimer inherits Window {\n    width: 100px;\n    Timer { running: true; }\n}\n",
    )
    .expect("writing the fixture");
    // Ask the generator for it.
    let refusal = window_to_kotlin(&options_for(fixture)).expect_err("the timer must be refused");
    // The refusal names the missing interval and the line.
    assert!(refusal.contains("interval"), "refusal: {refusal}");
    assert!(refusal.contains("timer.slint:3"), "refusal: {refusal}");
}

// What: an `if` inside a `for` and a `for` inside an `if` are both written.
// Why: nesting must resolve the row item from the enclosing repeated scope and the condition from the right scope.
#[test]
fn nested_conditionals_and_repeaters_are_written() {
    // The `if` inside the repeated row draws each row's note conditionally.
    let (if_in_for, _support_if, _name_if) = generate("if_in_for.slint");
    assert!(if_in_for.contains("= lines.value"), "text: {if_in_for}");
    assert!(
        if_in_for.contains("syncList(slintModel"),
        "text: {if_in_for}"
    );
    assert!(
        if_in_for.contains(".instances().forEachIndexed"),
        "text: {if_in_for}"
    );
    assert!(if_in_for.contains("if ("), "text: {if_in_for}");
    assert!(
        if_in_for.contains("line.value).note != \"\""),
        "text: {if_in_for}"
    );
    assert!(!if_in_for.contains("key("), "text: {if_in_for}");
    // The `for` inside the conditional lives in the conditional scope's composable.
    let (for_in_if, _support_for, _name_for) = generate("for_in_if.slint");
    assert!(for_in_if.contains("if ("), "text: {for_in_if}");
    assert!(
        for_in_if.contains("= outer.names.value"),
        "text: {for_in_if}"
    );
    assert!(
        for_in_if.contains("syncList(slintModel"),
        "text: {for_in_if}"
    );
    assert!(
        for_in_if.contains(".instances().forEachIndexed"),
        "text: {for_in_if}"
    );
    assert!(!for_in_if.contains("key("), "text: {for_in_if}");
}

// What: loops over a number, an array literal and an array model property all write rows.
// Why: Slint's `for` takes each of those sources and the generator must map each to a Kotlin loop.
#[test]
fn repeated_sources_are_written() {
    // Generated window text.
    let (text, _support, _name) = generate("repeated_sources.slint");
    // The number source becomes a counted holder sync.
    assert!(text.contains("syncCount("), "text: {text}");
    // The array literal and array property become lists the holder syncs before walking their row instances.
    assert!(text.contains("listOf("), "text: {text}");
    assert!(text.contains("= words.value"), "text: {text}");
    assert!(text.contains("syncList(slintModel"), "text: {text}");
    assert!(text.contains(".instances().forEachIndexed"), "text: {text}");
}

// What: `--list-what-is-missing` writes no output folder and lists every refusal once, including one the writer finds.
// Why: the count of what each screen still needs comes from one run over a shared component that is reachable several ways.
#[test]
fn list_what_is_missing_names_every_refusal_once_without_writing() {
    // A disposable folder for the fixture and the output folder that must stay absent.
    let folder = fixture_folder();
    // Path of the fixture `.slint` file.
    let fixture = folder.path().join("missing.slint");
    // Path of the output folder the listing mode must not create.
    let output = folder.path().join("out");
    // Shared is inherited by both exported screens, so the GridLayout refusal is reached more than once.
    // Second also carries an accessible-id and a function on a child element that the writer alone refuses.
    let source = "component Shared inherits Rectangle {\n    GridLayout { Rectangle { } }\n}\nexport component First inherits Shared {\n    width: 100px;\n}\nexport component Second inherits Shared {\n    width: 100px;\n    Rectangle { accessible-id: \"node\"; accessible-role: button; }\n    TouchArea {\n        function helper() { }\n        clicked => { self.helper(); }\n    }\n}\n";
    // Write the fixture.
    std::fs::write(&fixture, source).expect("writing the fixture");
    // Run the real command a person runs, with the listing flag.
    let result = std::process::Command::new(env!("CARGO_BIN_EXE_compose-from-slint"))
        .args([
            "--slint-file",
            fixture.to_str().expect("a UTF-8 fixture path"),
            "--component",
            "*",
            "--kotlin-package",
            "test.screens",
            "--output-folder",
            output.to_str().expect("a UTF-8 output path"),
            "--list-what-is-missing",
        ])
        .output()
        .expect("running the generator");
    // A listing that ran to its end is a successful command.
    assert!(
        result.status.success(),
        "stderr: {}",
        String::from_utf8_lossy(&result.stderr)
    );
    // Writing nothing means the output folder is not created.
    assert!(!output.exists(), "the listing mode wrote an output folder");
    // The list is on standard output so a script reads it without errors mixed in.
    let listed = String::from_utf8(result.stdout).expect("UTF-8 listing");
    // The GridLayout refusal appears once even though First, Second and Shared all reach the same place.
    let grid_lines: Vec<&str> = listed
        .lines()
        .filter(|line| return line.contains("`GridLayout`"))
        .collect();
    assert_eq!(grid_lines.len(), 1, "listing: {listed}");
    assert!(
        grid_lines[0].contains("missing.slint:2"),
        "listing: {listed}"
    );
    // The accessible-id is refused by the checker at its own line.
    assert!(
        listed
            .lines()
            .any(|line| return line.contains("missing.slint:9") && line.contains("accessible-id")),
        "listing: {listed}"
    );
    // The writer's own gaps appear even though the checker already refused the file.
    assert!(
        listed.lines().any(|line| {
            return line.contains("missing.slint:11") && line.contains("function `helper`");
        }),
        "listing: {listed}"
    );
}

// What: `accessibility_properties_and_actions_are_written` generates the accessibility example.
// Why: every accessibility property and action the player uses must reach the generated Kotlin
// under the written names, never refused and never dropped.
#[test]
fn accessibility_properties_and_actions_are_written() {
    // Generated window text, support files and file name.
    let (text, support, name) = generate("accessibility.slint");
    // The window file keeps the written component name.
    assert_eq!(name, "AccessibilitySample.kt");
    // The state class and composable keep the written names.
    assert!(text.contains("open class AccessibilitySampleState : SlintRootState()"));
    assert!(text.contains(
        "fun AccessibilitySample(state: AccessibilitySampleState, modifier: Modifier = Modifier)"
    ));
    // Roles and names.
    assert!(text.contains("openButton.accessibleRole.bind { AccessibleRole.Button }"));
    assert!(text.contains("openButton.accessibleLabel.bind { \"Open folder\" }"));
    assert!(text.contains("openButton.accessibleDescription.bind { \"Shows the chosen folder\" }"));
    // Checkable, checked, item place and enabled state.
    assert!(text.contains("playSwitch.accessibleCheckable.bind { true }"));
    assert!(text.contains("playSwitch.accessibleChecked.bind { playOnSelect.value }"));
    assert!(text.contains("folderA.accessibleItemIndex.bind {"));
    assert!(text.contains("folderA.accessibleItemCount.bind {"));
    assert!(text.contains("folderA.accessibleItemSelectable.bind { true }"));
    assert!(text.contains("folderA.accessibleItemSelected.bind { false }"));
    assert!(text.contains("triggerButton.accessibleEnabled.bind { enabled.value }"));
    // Expandable and expanded state with its action.
    assert!(text.contains("triggerButton.accessibleExpandable.bind { true }"));
    assert!(text.contains("triggerButton.accessibleExpanded.bind { folderOpen.value }"));
    assert!(text.contains("triggerButton.actionExpand.f = {"));
    // List and radio-group delegated focus and item count.
    assert!(text.contains("folderList.accessibleDelegateFocus.bind {"));
    assert!(text.contains("modeGroup.accessibleItemCount.bind {"));
    assert!(text.contains("modeGroup.accessibleDelegateFocus.bind { modeIndex.value }"));
    // Slider and spinbox values, limits, step and actions.
    assert!(text.contains("volumeSlider.accessibleValue.bind { \"25\" }"));
    assert!(text.contains("volumeSlider.accessibleValueMinimum.bind {"));
    assert!(text.contains("volumeSlider.accessibleValueMaximum.bind {"));
    assert!(text.contains("volumeSlider.accessibleValueStep.bind {"));
    assert!(
        text.contains("volumeSlider.actionSetValue.f = { a0 -> valueSet.f?.invoke(a0); Unit }")
    );
    assert!(text.contains("volumeSlider.actionIncrement.f = {"));
    assert!(text.contains("volumeSlider.actionDecrement.f = {"));
    assert!(text.contains("sizeSpinbox.accessibleReadOnly.bind { false }"));
    // Text input wrapper properties and live regions.
    assert!(text.contains("templateField.accessiblePlaceholderText.bind { \"Type a template\" }"));
    assert!(text.contains("templateField.accessibleReadOnly.bind { true }"));
    assert!(text.contains("politeNote.accessibleLiveRegion.bind { AccessibleLiveness.Polite }"));
    assert!(text.contains("alertNote.accessibleLiveRegion.bind { AccessibleLiveness.Assertive }"));
    assert!(text.contains("quietNote.accessibleLiveRegion.bind { AccessibleLiveness.Off }"));
    // The support file for the new state names is emitted with the same package and licence.
    assert!(
        support
            .iter()
            .any(|(path, _)| return path == "support/Accessibility.kt")
    );
}

// What: `all_accessible_role_values_are_written` generates one rectangle per Slint accessible role.
// Why: the role property accepts every value Slint's AccessibleRole enum names, not only the roles the player uses today.
#[test]
fn all_accessible_role_values_are_written() {
    // The roles in the compiler's order, each written as a source value and its Kotlin constant.
    let roles: [(&str, &str); 30] = [
        ("none", "None"),
        ("button", "Button"),
        ("checkbox", "Checkbox"),
        ("combobox", "Combobox"),
        ("groupbox", "Groupbox"),
        ("image", "Image"),
        ("list", "List"),
        ("slider", "Slider"),
        ("spinbox", "Spinbox"),
        ("tab", "Tab"),
        ("tab-list", "TabList"),
        ("tab-panel", "TabPanel"),
        ("text", "Text"),
        ("table", "Table"),
        ("tree", "Tree"),
        ("progress-indicator", "ProgressIndicator"),
        ("text-input", "TextInput"),
        ("switch", "Switch"),
        ("list-item", "ListItem"),
        ("radio-button", "RadioButton"),
        ("radio-group", "RadioGroup"),
        ("window-title-bar", "WindowTitleBar"),
        ("banner", "Banner"),
        ("complementary", "Complementary"),
        ("content-info", "ContentInfo"),
        ("form", "Form"),
        ("main", "Main"),
        ("navigation", "Navigation"),
        ("region", "Region"),
        ("search", "Search"),
    ];
    // A disposable folder for the fixture.
    let folder = fixture_folder();
    // Path of the fixture file.
    let fixture = folder.path().join("roles.slint");
    // Build one rectangle per role.
    let mut source = String::from("export component Roles inherits Window {\n    width: 100px;\n");
    for (written, _constant) in roles {
        source.push_str(&format!(
            "    Rectangle {{ accessible-role: {written}; }}\n"
        ));
    }
    source.push_str("}\n");
    // Write the fixture.
    std::fs::write(&fixture, source).expect("writing the fixture");
    // Generate every exported component.
    let files = window_to_kotlin(&options_for(fixture)).expect("every role is written");
    // The window text.
    let text = &files[0].1;
    // Each written role becomes its Kotlin constant.
    for (_written, constant) in roles {
        assert!(
            text.contains(&format!(
                "accessibleRole.bind {{ AccessibleRole.{constant} }}"
            )),
            "missing role {constant}: {text}"
        );
    }
}

// What: `refused_property_fixture(property, expected_name)` checks one property at line 4 is refused by name and line.
// Why: Slint's accessibility surface has parts the player does not use, and they stay refused rather than skipped.
fn refused_property_fixture(
    property: &str,
    expected_name: &str,
) {
    // A disposable folder for the fixture.
    let folder = fixture_folder();
    // Path of the fixture file.
    let fixture = folder.path().join("fixture.slint");
    // The property stands on line 4 of the fixture.
    let source = format!(
        "export component Refused inherits Window {{\n    width: 100px;\n    Rectangle {{\n        {property}\n    }}\n}}\n"
    );
    // Write the fixture.
    std::fs::write(&fixture, source).expect("writing the fixture");
    // Ask the generator for it.
    let refusal =
        window_to_kotlin(&options_for(fixture)).expect_err("the property must be refused");
    // The refusal names the property and its line.
    assert!(refusal.contains(expected_name), "refusal: {refusal}");
    assert!(refusal.contains("fixture.slint:4"), "refusal: {refusal}");
}

// What: `unused_accessibility_properties_stay_refused_by_name_and_line` checks three Slint accessibility parts left out.
// Why: the player never sets orientation, id or selection offsets, so they stay refused instead of written unreliably.
#[test]
fn unused_accessibility_properties_stay_refused_by_name_and_line() {
    // A text-orientation property the player never writes.
    refused_property_fixture(
        "accessible-orientation: Orientation.horizontal;",
        "accessible-orientation",
    );
    // An element id the player never writes.
    refused_property_fixture("accessible-id: \"node\";", "accessible-id");
    // A selection-offsets action the player never writes.
    refused_property_fixture(
        "accessible-action-set-selection-offsets(a, b) => { }",
        "accessible-action-set-selection-offsets",
    );
}

// What: the path example writes both a commands string and child command elements with their fills and strokes.
// Why: a Path drawn from SVG commands and a Path drawn from MoveTo, LineTo, ArcTo, CubicTo and Close children
// must keep their written names, viewbox, fill rule and stroke settings in the generated state.
#[test]
fn path_example_writes_commands_children_and_stroke() {
    // Generated window text for both Path elements.
    let (text, _support, _name) = generate("path.slint");
    // A component inheriting Path extends the Path state and draws through the support Path view.
    assert!(
        text.contains("open class ChipGlyphState : PathState()"),
        "text: {text}"
    );
    assert!(
        text.contains("fun ChipGlyph(state: ChipGlyphState"),
        "text: {text}"
    );
    assert!(text.contains("Path(state, modifier)"), "text: {text}");
    // Each Path keeps its written element id and draws through its component or the support Path view.
    assert!(text.contains("val mark = ChipGlyphState()"), "text: {text}");
    assert!(text.contains("val outline = PathState()"), "text: {text}");
    assert!(text.contains("ChipGlyph(state.mark)"), "text: {text}");
    assert!(text.contains("Path(state.outline)"), "text: {text}");
    // The commands string, fill, fill rule and viewbox bind on the state class.
    assert!(
        text.contains("commands.bind { \"M4 4 L20 4 L20 20 L4 20 Z M8 8 L16 8 L16 16 L8 16 Z\" }"),
        "text: {text}"
    );
    assert!(
        text.contains("fillRule.bind { FillRule.Evenodd }"),
        "text: {text}"
    );
    assert!(text.contains("viewboxWidth.bind { 24f }"), "text: {text}");
    assert!(text.contains("viewboxHeight.bind { 24f }"), "text: {text}");
    // The child command grammar becomes one list of path commands with its bound coordinates.
    assert!(
        text.contains("outline.elements.bind { listOf("),
        "text: {text}"
    );
    assert!(
        text.contains("PathMoveTo(x = 0.5f, y = 0.5f)"),
        "text: {text}"
    );
    assert!(
        text.contains("PathLineTo(x = 71.5f, y = 0.5f)"),
        "text: {text}"
    );
    assert!(text.contains("PathArcTo("), "text: {text}");
    assert!(text.contains("radiusX = 8f"), "text: {text}");
    assert!(text.contains("radiusY = 8f"), "text: {text}");
    assert!(text.contains("sweep = true"), "text: {text}");
    assert!(text.contains("PathCubicTo("), "text: {text}");
    assert!(text.contains("control1X = 0.5f"), "text: {text}");
    assert!(text.contains("control2Y = 0.5f"), "text: {text}");
    assert!(text.contains("PathClose()"), "text: {text}");
    // Fill, stroke, width, caps and joins bind under their written property names.
    assert!(
        text.contains("outline.fill.bind { SolidColor(Color(0xFFDDE2F9)) }"),
        "text: {text}"
    );
    assert!(
        text.contains("outline.stroke.bind { SolidColor(Color(0xFF353B4D)) }"),
        "text: {text}"
    );
    assert!(
        text.contains("outline.strokeWidth.bind { 1f }"),
        "text: {text}"
    );
    assert!(
        text.contains("outline.strokeLineCap.bind { LineCap.Butt }"),
        "text: {text}"
    );
    assert!(
        text.contains("outline.strokeLineJoin.bind { LineJoin.Round }"),
        "text: {text}"
    );
}

// What: the drop shadow example binds its blur, offsets, colour and rounded corner radius.
// Why: a raised Rectangle must keep all four drop-shadow properties in its generated state.
#[test]
fn drop_shadow_example_binds_all_four_properties() {
    // Generated window text for the raised card.
    let (text, _support, _name) = generate("drop_shadow.slint");
    // The rectangle keeps its written field and draws through the support Rectangle view.
    assert!(text.contains("val card = RectangleState()"), "text: {text}");
    assert!(text.contains("Rectangle(state.card)"), "text: {text}");
    // Blur, offsets and colour bind under their written property names.
    assert!(
        text.contains("card.dropShadowBlur.bind { 8f }"),
        "text: {text}"
    );
    assert!(
        text.contains("card.dropShadowOffsetX.bind { 2f }"),
        "text: {text}"
    );
    assert!(
        text.contains("card.dropShadowOffsetY.bind { 3f }"),
        "text: {text}"
    );
    assert!(
        text.contains("card.dropShadowColor.bind { Color(0x66000000) }"),
        "text: {text}"
    );
    assert!(
        text.contains("card.borderRadius.bind { 12f }"),
        "text: {text}"
    );
}

// What: Slint parts of Path and drop-shadow that this piece does not write are refused by name and line.
// Why: QuadraticTo, a Path property outside the written list and drop-shadow-spread must never be skipped silently.
#[test]
fn path_and_shadow_refuse_their_unwritten_parts_by_name() {
    // QuadraticTo is a Path command element Slint allows and this piece leaves out.
    refused_fixture("Path { QuadraticTo { } }", "`QuadraticTo`");
    // A Path property outside viewbox, fill, stroke and line ends/joins.
    refused_fixture("Path { fit: contain; }", "property `fit` of `Path`");
    // A stroke detail outside width, line cap and line join.
    refused_fixture(
        "Path { stroke-miter-limit: 4; }",
        "property `stroke-miter-limit` of `Path`",
    );
    // Drop-shadow spread is outside the four written drop-shadow properties.
    refused_fixture(
        "Rectangle { drop-shadow-spread: 2px; }",
        "property `drop-shadow-spread` of `Rectangle`",
    );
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

// What: a Flickable example writes its content bounds, read and written offsets, interaction flags and callback.
// Why: the player's screens live in Flickables, so the generator maps Slint Flickable to its scroll element.
#[test]
fn flickable_writes_content_bounds_offsets_and_callback() {
    // Generated window text from the example cut from the player's Settings page.
    let (text, _support, name) = generate("flickable.slint");
    // The window file keeps the written component name.
    assert_eq!(name, "FlickablePane.kt");
    // One Flickable state field under the written id.
    assert!(
        text.contains("val flick = FlickableElementState()"),
        "text: {text}"
    );
    // The content size and offsets are bound under their written names.
    assert!(
        text.contains("flick.contentWidth.bind { 260f }"),
        "text: {text}"
    );
    assert!(
        text.contains("flick.contentHeight.bind { 240f }"),
        "text: {text}"
    );
    assert!(
        text.contains("flick.contentX.bind { scrollX.value }"),
        "text: {text}"
    );
    assert!(
        text.contains("flick.contentY.bind { scrollY.value }"),
        "text: {text}"
    );
    // The interaction flags and the flicked callback travel with the element.
    assert!(
        text.contains("flick.interactive.bind { true }"),
        "text: {text}"
    );
    assert!(
        text.contains("flick.mouseDragPanEnabled.bind { false }"),
        "text: {text}"
    );
    assert!(text.contains("flick.flicked.f = {"), "text: {text}");
    // The composable calls the scroll support and attaches the remembered runtime state.
    assert!(
        text.contains("SlintFlickableElement(state.flick)"),
        "text: {text}"
    );
    assert!(
        text.contains("rememberSlintFlickableState()"),
        "text: {text}"
    );
    // Writing content-y in a callback reaches the live scroll property.
    assert!(text.contains("flick.contentY.set("), "text: {text}");
    // A changed content-y handler registers on the live scroll property and observes it in composition.
    assert!(text.contains("flick.contentY.onChanged {"), "text: {text}");
    assert!(
        text.contains("state.flick.contentY.observe()"),
        "text: {text}"
    );
}

// What: a ScrollView example writes the scroll view element with its policies and bars over the content.
// Why: Slint std-widgets ScrollView is a scroll container with its own bars, which the support draws.
#[test]
fn scroll_view_writes_policies_and_content() {
    // Generated window text from the ScrollView example.
    let (text, _support, name) = generate("scroll_view.slint");
    // The window file keeps the written component name.
    assert_eq!(name, "ScrollViewPane.kt");
    // The ScrollView is one state field with its scroll view support class.
    assert!(
        text.contains("val view = ScrollViewElementState()"),
        "text: {text}"
    );
    // Policies, content size and offset and the mouse drag flag bind under their written names.
    assert!(
        text.contains("view.verticalScrollbarPolicy.bind { ScrollBarPolicy.AlwaysOn }"),
        "text: {text}"
    );
    assert!(
        text.contains("view.horizontalScrollbarPolicy.bind { ScrollBarPolicy.AsNeeded }"),
        "text: {text}"
    );
    assert!(
        text.contains("view.contentWidth.bind { 300f }"),
        "text: {text}"
    );
    assert!(
        text.contains("view.contentHeight.bind { 300f }"),
        "text: {text}"
    );
    assert!(
        text.contains("view.contentY.bind { scrollY.value }"),
        "text: {text}"
    );
    assert!(
        text.contains("view.mouseDragPanEnabled.bind { false }"),
        "text: {text}"
    );
    // The composable calls the ScrollView support with its bars.
    assert!(
        text.contains("SlintScrollViewElement(state.view)"),
        "text: {text}"
    );
}

// What: a Flickable function Slint allows but this piece does not write is refused by name and line.
// Why: scroll-to takes a point and a scroll behavior; neither has a Compose mapping in this piece.
#[test]
fn flickable_scroll_to_is_refused_by_name() {
    // A disposable folder for the fixture.
    let folder = fixture_folder();
    // Path of the fixture inside it.
    let fixture = folder.path().join("flickable_scroll_to.slint");
    // The unsupported call stands on line 7.
    let source = "export component ScrollToFixture inherits Window {\n    width: 100px;\n    height: 100px;\n    flick := Flickable {\n        content-height: 200px;\n        init => {\n            flick.scroll-to({ x: 0px, y: 50px }, ScrollBehavior.instant);\n        }\n    }\n}\n";
    // Write the fixture.
    std::fs::write(&fixture, source).expect("writing the fixture");
    // Ask the generator for it.
    let result = window_to_kotlin(&options_for(fixture));
    // It must be refused.
    let refusal = result.expect_err("the fixture must be refused");
    // The refusal names the scroll-to function and its init binding line.
    assert!(refusal.contains("scroll-to"), "refusal: {refusal}");
    assert!(
        refusal.contains("flickable_scroll_to.slint:6"),
        "refusal: {refusal}"
    );
}

// What: a row of focusable stops writes the real focus support calls, key event types and every focus callback.
// Why: a listener tabs, activates and clears focus through the generated calls, never through a stand-in.
#[test]
fn focus_row_is_written_as_the_focus_support() {
    // Generated window text and support files of the focus row example.
    let (text, support, name) = generate("focus_row.slint");
    // The window file keeps the written component name.
    assert_eq!(name, "FocusRow.kt");
    // The focus scope state class uses the real support state.
    assert!(text.contains("SlintFocusScopeElementState"), "text: {text}");
    // The component root creates a focus host and each scope draws through the support wrapper.
    assert!(text.contains("SlintFocusHost"), "text: {text}");
    assert!(
        text.contains("SlintFocusScopeElement(state = state"),
        "text: {text}"
    );
    // Focus calls from init, a handler and a function are written as calls on the state object.
    assert!(text.contains("alpha.focus()"), "text: {text}");
    assert!(text.contains("gamma.focus()"), "text: {text}");
    assert!(text.contains("alpha.clearFocus()"), "text: {text}");
    // Forward focus becomes a generated focus method on the component that carries it.
    assert!(text.contains("override fun focus()"), "text: {text}");
    assert!(text.contains("override fun clearFocus()"), "text: {text}");
    // Focus callbacks take Slint's reason and key event types.
    assert!(text.contains("SlintFocusReason"), "text: {text}");
    assert!(text.contains("focusGained.f = {"), "text: {text}");
    assert!(text.contains("focusChanged.f = {"), "text: {text}");
    assert!(text.contains("keyPressed.f ="), "text: {text}");
    // The support files carry the real focus and key support.
    for file in [
        "support/SlintFocusScope.kt",
        "support/SlintFocusHost.kt",
        "support/SlintKeyEvents.kt",
    ] {
        assert!(
            support.iter().any(|(path, _)| return path == file),
            "missing support file {file}"
        );
    }
}

// What: a root focus scope hears Ctrl+F through its capture handler and keeps the key event fields.
// Why: Slint's root key scope sees every key before the focused field and reads text, modifiers and repeat.
#[test]
fn root_key_scope_writes_capture_and_normal_key_callbacks() {
    // Generated window text of the root key scope example.
    let (text, _support, name) = generate("root_key_scope.slint");
    // The window file keeps the written component name.
    assert_eq!(name, "RootKeyScope.kt");
    // Capture and normal key callbacks are both written.
    assert!(text.contains("captureKeyPressed.f ="), "text: {text}");
    assert!(text.contains("captureKeyReleased.f ="), "text: {text}");
    assert!(text.contains("keyPressed.f ="), "text: {text}");
    assert!(text.contains("keyReleased.f ="), "text: {text}");
    // Key constants arrive as their Slint text and modifiers and repeat are read from the event.
    assert!(text.contains("\"f\""), "text: {text}");
    assert!(text.contains("modifiers).control"), "text: {text}");
    assert!(text.contains("repeat"), "text: {text}");
    // Accept and reject map to the support EventResult enum.
    assert!(text.contains("EventResult.Accept"), "text: {text}");
    assert!(text.contains("EventResult.Reject"), "text: {text}");
}

// What: a focus scope inside an if and inside a list row keeps its state at its place in the model.
// Why: the ringed row moves with the arrow keys and opens with Enter, and a conditional scope exists only while true.
#[test]
fn focus_list_writes_scopes_inside_if_and_for_rows() {
    // Generated window text of the focus list example.
    let (text, _support, name) = generate("focus_list.slint");
    // The window file keeps the written component name.
    assert_eq!(name, "FocusList.kt");
    // The list scope and the row scope draw through the focus support wrapper.
    assert!(
        text.contains("SlintFocusScopeElement(state = state"),
        "text: {text}"
    );
    // The conditional scope state is held and drawn only while its condition is true.
    assert!(text.contains("var scope_FocusList_"), "text: {text}");
    assert!(text.contains("if (scope_FocusList_"), "text: {text}");
    assert!(
        text.contains(": SlintFocusScopeElementState()"),
        "text: {text}"
    );
    // Arrow keys and Return are handled in the list scope's key handler.
    assert!(text.contains("keyPressed.f ="), "text: {text}");
    // The condition and the model stay one expression, not copied rows.
    assert!(text.contains("forEachIndexed"), "text: {text}");
}

// What: a touch area writes pointer events, movement, wheel events, hover, pressed and mouse coordinates.
// Why: a listener's press, move, wheel, hover and press coordinates reach the generated callbacks and state.
#[test]
fn touch_area_is_written_as_the_touch_support() {
    // Generated window text and support files of the touch events example.
    let (text, support, name) = generate("touch_events.slint");
    // The window file keeps the written component name.
    assert_eq!(name, "TouchEvents.kt");
    // The touch area state class uses the real support state and wrapper.
    assert!(text.contains("SlintTouchAreaElementState"), "text: {text}");
    assert!(
        text.contains("SlintTouchAreaElement(state."),
        "text: {text}"
    );
    // All callbacks and properties are written under the support field names.
    assert!(text.contains("pointerEvent.f = {"), "text: {text}");
    assert!(text.contains("moved.f = {"), "text: {text}");
    assert!(text.contains("scrollEvent.f ="), "text: {text}");
    assert!(text.contains("clicked.f = {"), "text: {text}");
    assert!(text.contains("mouseX.value"), "text: {text}");
    assert!(text.contains("pressedY.value"), "text: {text}");
    assert!(text.contains("absoluteY.value"), "text: {text}");
    assert!(text.contains("hasHover.onChanged {"), "text: {text}");
    assert!(text.contains("pressed.onChanged {"), "text: {text}");
    // The support files carry the real touch, key and scroll-container support.
    for file in [
        "support/SlintTouchInput.kt",
        "support/SlintScrollContainer.kt",
        "support/SlintListView.kt",
    ] {
        assert!(
            support.iter().any(|(path, _)| return path == file),
            "missing support file {file}"
        );
    }
    // The generator's old touch stand-in is gone from the copied support.
    let items = support
        .iter()
        .find(|(path, _)| return path == "support/Items.kt")
        .map(|(_path, file_text)| return file_text);
    let items_text = items.expect("Items.kt support file");
    assert!(
        !items_text.contains("class TouchAreaState"),
        "Items.kt: {items_text}"
    );
}

// What: the long press example writes pointer events and changed pressed through the real touch support.
// Why: a hold opens the menu and a release after opening plays no row.
#[test]
fn touch_long_press_is_written_as_the_touch_support() {
    // Generated window text of the long press example.
    let (text, _support, name) = generate("touch_long_press.slint");
    // The window file keeps the written component name.
    assert_eq!(name, "TouchLongPress.kt");
    // The row touch area uses the real touch support.
    assert!(text.contains("SlintTouchAreaElementState"), "text: {text}");
    assert!(text.contains("pointerEvent.f = {"), "text: {text}");
    // The row's clicked handler reads the suppress property.
    assert!(text.contains("clicked.f = {"), "text: {text}");
}

// What: Slint's double-clicked callback on TouchArea is refused by its name and line.
// Why: this piece writes click, movement, pointer and wheel events; double click stays left out and refused.
#[test]
fn touch_double_clicked_is_refused_by_name_and_line() {
    // A disposable folder for the fixture.
    let folder = fixture_folder();
    // Path of the fixture inside it.
    let fixture = folder.path().join("double_click.slint");
    // The unsupported callback stands on line 4.
    let source = "export component DoubleClick inherits Window {\n    width: 100px;\n    TouchArea {\n        double-clicked => { }\n    }\n}\n";
    // Write the fixture.
    std::fs::write(&fixture, source).expect("writing the fixture");
    // Ask the generator for it.
    let result = window_to_kotlin(&options_for(fixture));
    // It must be refused.
    let refusal = result.expect_err("double-clicked must be refused");
    // The refusal names the callback and its line.
    assert!(refusal.contains("double-clicked"), "refusal: {refusal}");
    assert!(
        refusal.contains("double_click.slint:4"),
        "refusal: {refusal}"
    );
}

// What: Slint's KeyBinding element is refused by its name and line.
// Why: the player does not use KeyBinding; its shortcuts travel through focus scope key handlers and shared Rust.
#[test]
fn key_binding_is_refused_by_name_and_line() {
    // A disposable folder for the fixture.
    let folder = fixture_folder();
    // Path of the fixture inside it.
    let fixture = folder.path().join("key_binding.slint");
    // The unsupported element stands on line 4.
    let source = "export component Shortcut inherits Window {\n    width: 100px;\n    FocusScope {\n        KeyBinding { keys: @keys(Control + F); }\n    }\n}\n";
    // Write the fixture.
    std::fs::write(&fixture, source).expect("writing the fixture");
    // Ask the generator for it.
    let result = window_to_kotlin(&options_for(fixture));
    // It must be refused.
    let refusal = result.expect_err("KeyBinding must be refused");
    // The refusal names KeyBinding and its line.
    assert!(refusal.contains("KeyBinding"), "refusal: {refusal}");
    assert!(
        refusal.contains("key_binding.slint:4"),
        "refusal: {refusal}"
    );
}

// What: Slint's PointerEvent modifiers field is refused by name and line.
// Why: the touch support event carries the local place and finger id but no modifier flags.
#[test]
fn pointer_event_modifiers_is_refused_by_name_and_line() {
    // A disposable folder for the fixture.
    let folder = fixture_folder();
    // Path of the fixture inside it.
    let fixture = folder.path().join("pointer_modifiers.slint");
    // The unsupported field read stands in the pointer-event handler on line 4.
    let source = "export component PointerModifiers inherits Window {\n    width: 100px;\n    TouchArea {\n        pointer-event(event) => { if (event.modifiers.control) { } }\n    }\n}\n";
    // Write the fixture.
    std::fs::write(&fixture, source).expect("writing the fixture");
    // Ask the generator for it.
    let result = window_to_kotlin(&options_for(fixture));
    // It must be refused.
    let refusal = result.expect_err("PointerEvent.modifiers must be refused");
    // The refusal names the field, its event and its line.
    assert!(refusal.contains("modifiers"), "refusal: {refusal}");
    assert!(refusal.contains("PointerEvent"), "refusal: {refusal}");
    assert!(
        refusal.contains("pointer_modifiers.slint:4"),
        "refusal: {refusal}"
    );
}

// What: a text's line-height factor is written as a binding on its text state.
// Why: the shared screens set the factor from the theme, and the support must draw and measure the same height.
#[test]
fn line_height_factor_is_written_as_a_text_binding() {
    // Generated window text, support files and file name.
    let (text, _support, name) = generate("line_height.slint");
    // The window file is named after the exported component.
    assert_eq!(name, "LineHeight.kt");
    // The tall text binds its factor onto the text state the support measures and draws with.
    assert!(
        text.contains("tallText.lineHeightFactor.bind { 1.5f }"),
        "text: {text}"
    );
    // The tight text binds its own factor.
    assert!(
        text.contains("compactText.lineHeightFactor.bind { 0.75f }"),
        "text: {text}"
    );
}
