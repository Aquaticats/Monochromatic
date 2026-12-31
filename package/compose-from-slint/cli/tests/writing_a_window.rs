//! What:
//! the generator's tests:
//! each example `.slint` file produces the Kotlin text a reader expects,
//! and each unsupported element,
//! property or expression stops the run naming its file and line.
//! Why:
//! the output is only trusted when its text names the `.slint` components,
//! items and properties,
//! and a gap must never pass silently.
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

// What: `example_folder() -> PathBuf` is the folder holding one `.slint` file per element and property.
// Why: the tests and the bench both read these examples.
//
// In TS you'd write (pseudocode):
// ```ts
// function exampleFolder(): string { return path.join(__dirname, '..', 'example'); }
// ```
fn example_folder() -> PathBuf {
    // The crate's own folder, two levels up from the test's source path.
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("example")
}

// What: `options_for(file) -> GeneratorOptions` builds the options for one example file.
// Why: every test runs the same generator entry point the command line runs.
//
// In TS you'd write (pseudocode):
// ```ts
// function optionsFor(file: string): GeneratorOptions { return { slintFile: file, component: '*', kotlinPackage: 'test.screens', ... }; }
// ```
fn options_for(file: PathBuf) -> GeneratorOptions {
    // One window per example file; `*` selects the exported component.
    GeneratorOptions {
        slint_file: file,
        component: "*".to_string(),
        kotlin_package: "test.screens".to_string(),
        output_folder: PathBuf::from("unused"),
        style_folder: None,
        app_drawn_components: Vec::new(),
    }
}

// What: `generate(name) -> (String, Vec<(String, String)>)` runs the generator on one example and
// returns its window file text and the other produced files.
// Why: tests check the generated text directly, as the plan asks.
//
// In TS you'd write (pseudocode):
// ```ts
// function generate(name: string): [string, [string, string][]] {
//   const files = windowToKotlin(optionsFor(path.join(exampleFolder(), name)));
//   if (files instanceof Error) throw files;
//   return [files[0][1], files.slice(1)];
// }
// ```
fn generate(name: &str) -> (String, Vec<(String, String)>, String) {
    // Options for this example file.
    let options = options_for(example_folder().join(name));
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
    (first_text, rest, first_name)
}

// What: a red rectangle example produces its state class, item fields and bound geometry.
// Why: the smallest screen shows names from the `.slint` file, the fill casting and the solved place.
#[test]
fn one_rectangle_is_written_with_names_and_geometry() {
    // Generated window text, support files and file name.
    let (text, support, name) = generate("one_rectangle.slint");
    // The window file is named after the exported component.
    assert_eq!(name, "OneRectangle.kt");
    // The composable is named from the `.slint` component.
    assert!(text.contains("fun OneRectangle(ctx: SlintContext): OneRectangleState"));
    // One item field per element, named from the `.slint` ids.
    assert!(text.contains("val i_root_1 = WindowItem()"));
    assert!(text.contains("val i_rectangle_2 = RectItem()"));
    // The red fill binds through a solid brush cast.
    assert!(text.contains("i_rectangle_2.background.init(SolidColor(Color(0xFFFF0000)))"));
    // The place and size bind from the compiler's geometry.
    assert!(text.contains("i_rectangle_2.x.bind { 10.0f }"));
    assert!(text.contains("i_rectangle_2.width.bind { 40.0f }"));
    // The tree places each item in its own cell.
    assert!(text.contains("SlintCell({ state.x(1) }"));
    // The generated file carries the GPL notice and the output exception of D213.
    assert!(text.contains("GNU General Public License"));
    assert!(text.contains("As an additional permission under section 7"));
    // The support files are produced under `support/` with the same notice.
    assert!(support.iter().any(|(path, _)| path == "support/Props.kt"));
    // Every support file carries the licence notice and the caller's package.
    for (_path, support_text) in &support {
        assert!(support_text.contains("package test.screens.support"));
        assert!(support_text.contains("As an additional permission under section 7"));
    }
}

// What: a text example binds its characters, font, alignment and wrap, and tells a screen reader.
// Why: text is the element most screens read aloud; its font properties must reach Compose text.
#[test]
fn one_text_binds_its_font_and_reads_aloud() {
    // Generated window text.
    let (text, _support, _name) = generate("one_text.slint");
    // Characters.
    assert!(text.contains("i_text_2.text.init(\"Hello\")"));
    // Font size and weight.
    assert!(text.contains("i_text_2.fontSize.init(16.0f)"));
    assert!(text.contains("i_text_2.fontWeight.init(700)"));
    // Alignment and wrap use the support enum names.
    assert!(text.contains("i_text_2.horizontalAlignment.init(HorizontalAlignment.Center)"));
    assert!(text.contains("i_text_2.wrap.init(TextWrap.WordWrap)"));
    // A screen reader hears the text itself and its role.
    assert!(text.contains("i_text_2.accessibleLabel.bind { \"Hello\" }"));
    assert!(text.contains("i_text_2.accessibleRole.bind { AccessibleRole.Text }"));
}

// What: a touch area example binds its click callback, the property it changes and its screen-reader
// role, name and action.
// Why: what a screen reader hears (role, name, value, state, action) comes out of the same `.slint` file.
#[test]
fn touch_area_binds_clicks_and_accessibility() {
    // Generated window text.
    let (text, _support, _name) = generate("touch_and_callback.slint");
    // The click handler is a lambda assigned to the callback's handler field.
    assert!(text.contains("i_ta_3.cb_clicked.f = {"));
    // The handler increments the property and calls the declared callback.
    assert!(text.contains("p_root_1_clicks.set("));
    assert!(text.contains("cb_root_1_chosen.f?.invoke(p_root_1_clicks.value)"));
    // The text reads the property, so it redraws when a click changes it.
    assert!(
        text.contains("i_text_4.text.bind { (\"clicks: \" + numberText(p_root_1_clicks.value)) }")
    );
    // The public callback and property are exposed on the state class.
    assert!(text.contains("var chosen: ((Int) -> Unit)?"));
    assert!(text.contains("var clicks: Int"));
    // What a screen reader hears: the touch area is a button named "Count me".
    assert!(text.contains("i_ta_3.accessibleRole.bind { AccessibleRole.Button }"));
    assert!(text.contains("i_ta_3.accessibleLabel.bind { \"Count me\" }"));
    // The text is read as text with its own characters.
    assert!(text.contains("i_text_4.accessibleRole.bind { AccessibleRole.Text }"));
    // The touch area fills its parent rectangle.
    assert!(text.contains("i_ta_3.width.bind { 120.0f }"));
    assert!(text.contains("i_ta_3.height.bind { 60.0f }"));
    // The text sits where the source placed it.
    assert!(text.contains("i_text_4.x.bind { 8.0f }"));
}

// What: an example with a child component writes one composable per component, named from the file.
// Why: one composable per component, names from the `.slint` file, is the plan's rule.
#[test]
fn child_component_gets_its_own_class_and_composable() {
    // Generated window text.
    let (text, _support, _name) = generate("child_component.slint");
    // The child component's state class, named from its `.slint` name.
    assert!(text.contains("class C_Pill_root_1("));
    // The parent holds one instance per written child.
    assert!(text.contains("val s_pill_2 = C_Pill_root_1(g, this)"));
    assert!(text.contains("val s_pill_3 = C_Pill_root_1(g, this)"));
    // Each instance's place is bound on the child state.
    assert!(text.contains("s_pill_2.p_root_1_x.init(4.0f)"));
    assert!(text.contains("s_pill_3.p_root_1_x.init(50.0f)"));
    // The child composable is named from the component.
    assert!(text.contains("fun Pill_root_1(c: C_Pill_root_1)"));
}

// What: a layout element stops the run naming the file and line in the `.slint` file.
// Why: layouts are left out for now and must never be skipped in silence.
#[test]
fn a_layout_is_refused_with_file_and_line() {
    // A temporary `.slint` file with a vertical layout on line 3.
    let folder = tempfile::tempdir().expect("a disposable folder");
    // Path of the fixture inside it.
    let fixture = folder.path().join("layout.slint");
    // Write the fixture with the layout on a known line.
    std::fs::write(
        &fixture,
        "export component LayoutWindow inherits Window {\n    width: 100px;\n    VerticalLayout {\n        Rectangle { }\n    }\n}\n",
    )
    .expect("writing the fixture");
    // Ask the generator for it.
    let result = window_to_kotlin(&options_for(fixture.clone()));
    // It must be refused.
    let refusal = result.expect_err("a layout must be refused");
    // The refusal names the layout and the line it stands on.
    assert!(refusal.contains("layout.slint:3"), "refusal: {refusal}");
    assert!(refusal.contains("a layout"), "refusal: {refusal}");
}

// What: an unknown element kind stops the run naming the file and line.
// Why: the plan says nothing is skipped in silence.
#[test]
fn an_unknown_element_is_refused_with_file_and_line() {
    // A temporary `.slint` file with a text input on line 3.
    let folder = tempfile::tempdir().expect("a disposable folder");
    // Path of the fixture inside it.
    let fixture = folder.path().join("input.slint");
    // Write the fixture with the element on a known line.
    std::fs::write(
        &fixture,
        "export component InputWindow inherits Window {\n    width: 100px;\n    TextInput { }\n}\n",
    )
    .expect("writing the fixture");
    // Ask the generator for it.
    let result = window_to_kotlin(&options_for(fixture.clone()));
    // It must be refused.
    let refusal = result.expect_err("a text input must be refused");
    // The refusal names the element class and its line.
    assert!(refusal.contains("TextInput"), "refusal: {refusal}");
    assert!(refusal.contains("input.slint:3"), "refusal: {refusal}");
}

// What: a `for` repeater stops the run naming the file and line.
// Why: repeaters are left out of this piece and must be refused at the line that writes one.
#[test]
fn a_repeater_is_refused_with_file_and_line() {
    // A temporary `.slint` file with a repeater on line 3.
    let folder = tempfile::tempdir().expect("a disposable folder");
    // Path of the fixture inside it.
    let fixture = folder.path().join("repeat.slint");
    // Write the fixture with the repeater on a known line.
    std::fs::write(
        &fixture,
        "export component RepeatWindow inherits Window {\n    width: 100px;\n    for x in 3 : Rectangle { }\n}\n",
    )
    .expect("writing the fixture");
    // Ask the generator for it.
    let result = window_to_kotlin(&options_for(fixture.clone()));
    // It must be refused.
    let refusal = result.expect_err("a repeater must be refused");
    // The refusal names the repeater and its line.
    assert!(refusal.contains("repeater"), "refusal: {refusal}");
    assert!(refusal.contains("repeat.slint:3"), "refusal: {refusal}");
}

// What: asking for a component the file does not export stops the run naming the component and file.
// Why: a mistyped window name must not produce an empty output in silence.
#[test]
fn a_missing_component_name_is_refused() {
    // Options naming a component the example does not have.
    let mut options = options_for(example_folder().join("one_rectangle.slint"));
    // A name no example exports.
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
