//! What:
//! the generator's tests for `TextInput`:
//! its state,
//! properties,
//! callbacks,
//! builtin functions and the
//! parts of Slint's field that stay refused.
//! Why:
//! the player's three fields use one subset of Slint's `TextInput`,
//! and a screen must never skip a
//! property or function the writer has no Kotlin for.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! describe('text input', () => { ... });
//! ```

use compose_from_slint::{
    GeneratorOptions,
    window_to_kotlin,
};
use monochromatic_empty_home as _;
use std::path::PathBuf;

// What: `example_folder()` is the folder holding one `.slint` file per element and property.
// Why: the supported text field example sits beside the other examples.
//
// In TS you'd write (pseudocode):
// ```ts
// function exampleFolder(): string { return path.join(__dirname, '..', 'example'); }
// ```
fn example_folder() -> PathBuf {
    // The crate's own folder plus its `example` subfolder.
    return PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("example");
}

// What: `options_for(file)` builds the options for one fixture file.
// Why: every test runs the same generator entry point the command line runs.
//
// In TS you'd write (pseudocode):
// ```ts
// function optionsFor(file: string): GeneratorOptions { return { slintFile: file, components: ['*'], ... }; }
// ```
fn options_for(file: PathBuf) -> GeneratorOptions {
    // One window per fixture; `*` selects the exported component.
    return GeneratorOptions {
        slint_file: file,
        components: vec!["*".to_string()],
        kotlin_package: "test.screens".to_string(),
        output_folder: PathBuf::from("unused"),
        style_folder: None,
        heading_component: None,
        app_drawn_components: Vec::new(),
    };
}

// What: `fixture_folder()` creates a disposable folder under cargo's build test directory.
// Why: rule ATH keeps test scratch out of the system temporary folder.
//
// In TS you'd write (pseudocode):
// ```ts
// function fixtureFolder(): TempDir { return mkdtempSync(join(targetTmpDir, 'fixture-')); }
// ```
fn fixture_folder() -> tempfile::TempDir {
    // Create the folder under cargo's own target tmp directory.
    return tempfile::tempdir_in(env!("CARGO_TARGET_TMPDIR")).expect("a disposable folder");
}

// What: `generate(name)` generates the example and returns its window text and support file pairs.
// Why: the test compares the written Kotlin and the support files the generator emits.
//
// In TS you'd write (pseudocode):
// ```ts
// function generate(name: string): [string, [string, string][]] { ... }
// ```
fn generate(name: &str) -> (String, Vec<(String, String)>) {
    // Options for this example file.
    let options = options_for(example_folder().join(name));
    // Run the generator; a refusal panics the test with its text.
    let files = match window_to_kotlin(&options) {
        // Success: the produced files.
        Ok(files) => files,
        // Failure: the refusal text names the file and line.
        Err(refusal) => panic!("example {name} was refused:\n{refusal}"),
    };
    // Join every generated component, global and type file so assertions can read them together.
    let text = files
        .iter()
        .filter(|(path, _text)| return !path.starts_with("support/"))
        .map(|(_path, text)| return text.clone())
        .collect::<Vec<String>>()
        .join("\n");
    // Support files are the ones under the support folder.
    let support = files
        .iter()
        .filter(|(path, _text)| return path.starts_with("support/"))
        .cloned()
        .collect::<Vec<(String, String)>>();
    return (text, support);
}

// What: `text_input_writes_the_state_properties_callbacks_and_functions` checks the generated Kotlin.
// Why: the player's three fields use every listed property, callback and function, so each must reach
// the text field state under its written name and never be refused.
#[test]
fn text_input_writes_the_state_properties_callbacks_and_functions() {
    // Generated window text and support files.
    let (text, support) = generate("text_input.slint");
    // Each written field becomes one text input state under its written id.
    assert!(
        text.contains("val numberField = TextInputState()"),
        "text: {text}"
    );
    assert!(
        text.contains("val bodyField = TextInputState()"),
        "text: {text}"
    );
    // The text binding and the alignment, wrap, spacing and colour properties reach the wrapper.
    assert!(
        text.contains("numberField.text.bind { appliedText.value }"),
        "text: {text}"
    );
    assert!(
        text.contains("numberField.fontSize.bind { 16f }"),
        "text: {text}"
    );
    assert!(
        text.contains("numberField.color.bind { SolidColor(Color(0xFF202020)) }"),
        "text: {text}"
    );
    assert!(
        text.contains("numberField.singleLine.bind { true }"),
        "text: {text}"
    );
    assert!(
        text.contains("numberField.horizontalAlignment.bind { HorizontalAlignment.Center }"),
        "text: {text}"
    );
    assert!(
        text.contains("numberField.verticalAlignment.bind { VerticalAlignment.Center }"),
        "text: {text}"
    );
    assert!(
        text.contains("numberField.selectionBackgroundColor.bind { Color(0xFF336699) }"),
        "text: {text}"
    );
    assert!(
        text.contains("numberField.selectionForegroundColor.bind { Color(0xFFFFFFFF) }"),
        "text: {text}"
    );
    assert!(
        text.contains("bodyField.wrap.bind { TextWrap.WordWrap }"),
        "text: {text}"
    );
    assert!(
        text.contains("bodyField.singleLine.bind { false }"),
        "text: {text}"
    );
    // Read-only and input-type reach their Slint-facing names.
    assert!(
        text.contains("readField.readOnly.bind { true }"),
        "text: {text}"
    );
    assert!(
        text.contains("digitsField.inputType.bind { InputType.Number }"),
        "text: {text}"
    );
    // Accessibility role and label travel on the field state.
    assert!(
        text.contains("numberField.accessibleRole.bind { AccessibleRole.TextInput }"),
        "text: {text}"
    );
    assert!(
        text.contains("numberField.accessibleLabel.bind { \"Number field\" }"),
        "text: {text}"
    );
    // Callbacks become handlers on the wrapper, and the key handler reads the key event and answers accept or reject.
    assert!(text.contains("numberField.edited.f = {"), "text: {text}");
    assert!(text.contains("numberField.accepted.f = {"), "text: {text}");
    assert!(
        text.contains("numberField.keyPressed.f = handler@{ a0 ->"),
        "text: {text}"
    );
    assert!(text.contains("(a0).text == "), "text: {text}");
    assert!(text.contains("(a0).modifiers"), "text: {text}");
    assert!(text.contains("EventResult.Accept"), "text: {text}");
    assert!(text.contains("EventResult.Reject"), "text: {text}");
    // Selection, focus and offset calls become the wrapper's methods and properties.
    assert!(text.contains("numberField.focus()"), "text: {text}");
    assert!(text.contains("numberField.selectAll()"), "text: {text}");
    assert!(
        text.contains("numberField.setSelectionOffsets("),
        "text: {text}"
    );
    assert!(text.contains("bodyField.clearFocus()"), "text: {text}");
    assert!(text.contains("bodyField.clearSelection()"), "text: {text}");
    assert!(text.contains("bodyField.copy()"), "text: {text}");
    assert!(text.contains("bodyField.cut()"), "text: {text}");
    assert!(text.contains("bodyField.paste()"), "text: {text}");
    // Changed callbacks on the read-only properties register on their properties.
    assert!(
        text.contains("numberField.hasFocus.onChanged {"),
        "text: {text}"
    );
    assert!(
        text.contains("bodyField.cursorPositionByteOffset.onChanged {"),
        "text: {text}"
    );
    assert!(
        text.contains("bodyField.anchorPositionByteOffset.onChanged {"),
        "text: {text}"
    );
    // The read-only offset and preedit properties travel into the generated expressions and conditions.
    assert!(
        text.contains("bodyField.cursorPositionByteOffset.value"),
        "text: {text}"
    );
    assert!(
        text.contains("bodyField.anchorPositionByteOffset.value"),
        "text: {text}"
    );
    assert!(text.contains("bodyField.preeditText.value"), "text: {text}");
    assert!(
        text.contains("bodyField.preeditText.value == \"\""),
        "text: {text}"
    );
    assert!(text.contains("emptyHint.visible.bind {"), "text: {text}");
    assert!(
        text.contains("bodyField.hasSelection.value"),
        "text: {text}"
    );
    // A preferred width and height read the field's intrinsic layout info through the installed metrics.
    assert!(
        text.contains("numberField.intrinsicInfoH().preferred"),
        "text: {text}"
    );
    assert!(text.contains("numberField.intrinsicInfoV("), "text: {text}");
    assert!(
        text.contains("state.numberField.metrics = metrics"),
        "text: {text}"
    );
    // The real text field support and the generator's wrapper travel with the output.
    for file in ["SlintTextInput.kt", "TextInputItem.kt"] {
        assert!(
            support
                .iter()
                .any(|(path, _)| return path == &format!("support/{file}")),
            "missing support/{file}"
        );
    }
}

// What: `refused_text_input_fixture(body, expected_name, expected_line)` checks the generator refuses one gap.
// Why: what the text field support leaves out must stop with the file and line of the written place.
//
// In TS you'd write (pseudocode):
// ```ts
// function refusedFixture(body: string, name: string, line: number) { ... }
// ```
fn refused_text_input_fixture(
    extra: &str,
    body: &str,
    expected_name: &str,
    expected_line: usize,
) {
    // A disposable folder for the fixture.
    let folder = fixture_folder();
    // Path of the fixture inside it.
    let fixture = folder.path().join("fixture.slint");
    // The refused property, callback or call stands at the line the test names.
    let source = format!(
        "export component Refused inherits Window {{\n    width: 100px;\n    height: 40px;\n    {extra}\n    TextInput {{\n        {body}\n    }}\n}}\n"
    );
    // Write the fixture.
    std::fs::write(&fixture, source).expect("writing the fixture");
    // Ask the generator for it.
    let refusal = window_to_kotlin(&options_for(fixture)).expect_err("the fixture must be refused");
    // The refusal names the feature and its line.
    assert!(
        refusal.contains(expected_name),
        "fixture {body}: refusal: {refusal}"
    );
    assert!(
        refusal.contains(&format!("fixture.slint:{expected_line}")),
        "fixture {body}: refusal: {refusal}"
    );
}

// What: `text_input_refuses_the_properties_callbacks_and_functions_it_leaves_out` checks each left-out part.
// Why: Slint's field allows more than the Compose support writes, and each gap is refused by name and line.
#[test]
fn text_input_refuses_the_properties_callbacks_and_functions_it_leaves_out() {
    // Properties of the builtin field the support leaves out.
    for property in [
        "page-height: 20px;",
        "text-cursor-width: 2px;",
        "font-metrics: self.font-metrics;",
        "line-height-factor: 1.5;",
        "accessible-placeholder-text: \"Type here\";",
    ] {
        // The property stands on line 6 inside the TextInput.
        refused_text_input_fixture(
            "",
            property,
            property.split(':').next().unwrap_or(property),
            6,
        );
    }
    // The input method hints struct is parsed before the generator sees it.
    refused_text_input_fixture(
        "in property <InputMethodHints> hints;",
        "input-method-hints: root.hints;",
        "input-method-hints",
        6,
    );
    // A callback the support leaves out is refused on its own line.
    refused_text_input_fixture(
        "",
        "cursor-position-changed(pos) => { }",
        "cursor-position-changed",
        6,
    );
    // Undo and redo are not written.
    refused_text_input_fixture("", "edited => { self.undo(); }", "TextInputUndo", 6);
    refused_text_input_fixture("", "edited => { self.redo(); }", "TextInputRedo", 6);
    // A read of a left-out property in another binding is refused too.
    refused_text_input_fixture(
        "",
        "property <length> page: self.page-height;",
        "page-height",
        6,
    );
}
