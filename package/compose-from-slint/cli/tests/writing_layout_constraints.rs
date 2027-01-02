//! What:
//! the generator's tests for the sizes and stretch an element asks for.
//! Why:
//! min,
//! max,
//! preferred,
//! stretch and cross-axis self alignment must reach the layout cells and the
//! element's pure info functions,
//! and the one percentage Slint allows that has no support stays refused.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! describe('layout constraints', () => { ... });
//! ```

// What: `use compose_from_slint::{GeneratorOptions, window_to_kotlin};` imports the entry point and its options.
// Why: the tests run the exact call the command line and the compile test run.
//
// In TS you'd write (pseudocode):
// ```ts
// import { GeneratorOptions, windowToKotlin } from './lib';
// ```
use compose_from_slint::{
    GeneratorOptions,
    window_to_kotlin,
};
// What: `use monochromatic_empty_home as _;` installs an empty home before every test starts.
// Why: rule `HOM` keeps tests from touching the person's real home folder.
use monochromatic_empty_home as _;
// What: `use std::path::PathBuf;` imports the owned path type.
// Why: test fixtures and options need paths that outlive the helper call.
//
// In TS you'd write (pseudocode):
// ```ts
// import { PathBuf } from 'std/path';
// ```
use std::path::PathBuf;

// What: `example_folder()` is the folder holding one `.slint` file per piece.
// Why: the layout constraint example lives beside the other examples.
//
// In TS you'd write (pseudocode):
// ```ts
// function exampleFolder(): string { return path.join(__dirname, '..', 'example'); }
// ```
fn example_folder() -> PathBuf {
    // The crate's own folder plus its `example` subfolder.
    return PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("example");
}

// What: `fixture_folder()` creates a disposable folder under cargo's target temp directory.
// Why: rule `ATH` keeps test scratch out of the system temporary folder.
//
// In TS you'd write (pseudocode):
// ```ts
// function fixtureFolder(): TempDir { return mkdtempSync(join(targetTmpDir, 'fixture-')); }
// ```
fn fixture_folder() -> tempfile::TempDir {
    // Create the folder under cargo's own target tmp directory.
    return tempfile::tempdir_in(env!("CARGO_TARGET_TMPDIR")).expect("a disposable folder");
}

// What: `options_for(file)` builds the generator options for one `.slint` file.
// Why: every test goes through the same option record the command line builds.
//
// In TS you'd write (pseudocode):
// ```ts
// function optionsFor(file: string): GeneratorOptions { return { slintFile: file, components: ['*'], ... }; }
// ```
fn options_for(file: PathBuf) -> GeneratorOptions {
    // One file with every exported component selected.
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

// What: `generate(name)` runs the generator on one example and returns its window text.
// Why: the tests inspect the Kotlin the generator wrote for the example.
//
// In TS you'd write (pseudocode):
// ```ts
// function generate(name: string): string { return windowToKotlin(optionsFor(exampleFolder().join(name)))[0][1]; }
// ```
fn generate(name: &str) -> String {
    // Options naming one example file.
    let options = options_for(example_folder().join(name));
    // Run the generator; a refusal panics with its text.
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
    return text;
}

// What: `layout_constraints_example_is_written_with_its_bounds_stretch_and_cells` generates the example.
// Why: each written constraint must become a Prop binding and reach both the Cell and the layout's cell list.
#[test]
fn layout_constraints_example_is_written_with_its_bounds_stretch_and_cells() {
    // Generated window text.
    let text = generate("layout_constraints.slint");
    // Direct limits and stretch on a text element.
    assert!(text.contains("heading.minWidth.init(140f)"), "text: {text}");
    assert!(text.contains("heading.maxWidth.init(140f)"), "text: {text}");
    assert!(text.contains("heading.minHeight.init(24f)"), "text: {text}");
    assert!(
        text.contains("heading.horizontalStretch.init(1f)"),
        "text: {text}"
    );
    // Preferred and maximum width on a rectangle.
    assert!(
        text.contains("capped.preferredWidth.init(30f)"),
        "text: {text}"
    );
    assert!(text.contains("capped.maxWidth.init(50f)"), "text: {text}");
    // A binding that depends on the window's properties.
    assert!(
        text.contains("wordsColumn.minWidth.bind { maxOf(0f,"),
        "text: {text}"
    );
    assert!(text.contains("breakpointWidth.value"), "text: {text}");
    assert!(text.contains("controlsWidth.value"), "text: {text}");
    // A component root's own constraints and its inherited use.
    assert!(text.contains("preferredWidth.init(50f)"), "text: {text}");
    assert!(text.contains("minWidth.init(30f)"), "text: {text}");
    assert!(text.contains("horizontalStretch.init(1f)"), "text: {text}");
    // 100 percent width and height become percent bindings, not fixed lengths.
    assert!(
        text.contains("column.widthPercent.init(100f)"),
        "text: {text}"
    );
    assert!(
        text.contains("column.heightPercent.init(100f)"),
        "text: {text}"
    );
    assert!(
        text.contains("cover.widthPercent.init(100f)"),
        "text: {text}"
    );
    assert!(
        text.contains("half.widthPercent.init(100f)"),
        "text: {text}"
    );
    // The layout cell carries the drawn element's bounds, stretch and self alignment.
    assert!(text.contains("Cell(source = state.badge"), "text: {text}");
    assert!(
        text.contains("minWidth = state.badge.minWidth.value"),
        "text: {text}"
    );
    assert!(
        text.contains("preferredWidth = state.badge.preferredWidth.value"),
        "text: {text}"
    );
    assert!(
        text.contains("horizontalStretch = state.badge.horizontalStretch.value"),
        "text: {text}"
    );
    assert!(
        text.contains("crossAxisAlignment = state.badge.crossAxisSelfAlignment.value"),
        "text: {text}"
    );
    assert!(
        text.contains("crossAxisAlignment = state.centered.crossAxisSelfAlignment.value"),
        "text: {text}"
    );
    assert!(
        text.contains("SlintPlace({ this.x = state.inner.x.value; this.y = state.inner.y.value; this.width = state.inner.width.value; this.height = state.inner.height.value; this.widthPercent = state.inner.widthPercent.value; this.heightPercent = state.inner.heightPercent.value })"),
        "text: {text}"
    );
    assert!(
        text.contains("widthPercent = state.half.widthPercent.value"),
        "text: {text}"
    );
    // A nested layout's own pure info uses the same bounds for its cells.
    assert!(
        text.contains("SlintBoxCell(source = heading,"),
        "text: {text}"
    );
    assert!(
        text.contains("minWidth = heading.minWidth.value"),
        "text: {text}"
    );
    assert!(
        text.contains("horizontalStretch = heading.horizontalStretch.value"),
        "text: {text}"
    );
}

// What: `percentage_preferred_width_is_refused_by_name_and_line` checks one percentage Slint allows but Compose does not.
// Why: the code refuses by name where Slint allows more, instead of dropping the constraint.
#[test]
fn percentage_preferred_width_is_refused_by_name_and_line() {
    // A disposable folder for the fixture.
    let folder = fixture_folder();
    // Path of the fixture file.
    let fixture = folder.path().join("fixture.slint");
    // The percentage preferred width stands on line 4.
    let source = "export component Refused inherits Window {\n    width: 100px;\n    Rectangle {\n        preferred-width: 100%;\n    }\n}\n";
    // Write the fixture.
    std::fs::write(&fixture, source).expect("writing the fixture");
    // Ask the generator for it.
    let refusal = window_to_kotlin(&options_for(fixture)).expect_err("the fixture must be refused");
    // The refusal names the property and its line.
    assert!(refusal.contains("preferred-width"), "refusal: {refusal}");
    assert!(refusal.contains("fixture.slint:4"), "refusal: {refusal}");
}

// What: `a_component_without_children_hands_none_over` checks how the drawn view of a component is called.
// Why: a component that has children composes them only once it knows its size, which costs a composition of its own, and a
// shade or a line that only draws itself would pay that in every list row.
#[test]
fn a_component_without_children_hands_none_over() {
    // A disposable folder for the fixture.
    let folder = fixture_folder();
    // Path of the fixture file.
    let fixture = folder.path().join("fixture.slint");
    // One component that only draws itself beside one that holds a child.
    let source = "component Shade inherits Rectangle {\n    background: red;\n}\n\ncomponent Holder inherits Rectangle {\n    Rectangle { width: 4px; height: 4px; }\n}\n\nexport component TwoWindow inherits Window {\n    width: 100px;\n    height: 100px;\n    Shade { width: 10px; height: 10px; }\n    Holder { width: 10px; height: 10px; }\n}\n";
    // Write the fixture.
    std::fs::write(&fixture, source).expect("writing the fixture");
    // Generated files of the fixture.
    let files = window_to_kotlin(&options_for(fixture)).expect("the fixture must be written");
    // Text of the component with this name.
    let text_of = |name: &str| {
        return files
            .iter()
            .find(|(path, _text)| return path.ends_with(name))
            .map(|(_path, text)| return text.clone())
            .expect("the component must be written");
    };
    // The shade is called without a body, and the holder with one.
    assert!(
        text_of("Shade.kt").contains("SlintComponent(state = state, modifier = modifier)\n"),
        "text: {}",
        text_of("Shade.kt")
    );
    assert!(
        text_of("Holder.kt").contains("SlintComponent(state = state, modifier = modifier) {"),
        "text: {}",
        text_of("Holder.kt")
    );
}

// What: `a_component_inheriting_a_layout_is_placed_once` checks where a layout-root component is placed in its parent.
// Why: a component inheriting a layout places its own written y once through its layout, so a second SlintPlace
// around it would move it twice.
#[test]
fn a_component_inheriting_a_layout_is_placed_once() {
    // A disposable folder for the fixture.
    let folder = fixture_folder();
    // Path of the fixture file.
    let fixture = folder.path().join("fixture.slint");
    // One component inheriting HorizontalLayout, placed at y 20 by a Rectangle parent.
    let source = "export component LayoutRow inherits HorizontalLayout {\n    Rectangle {\n        width: 10px;\n        height: 10px;\n    }\n}\n\nexport component PlaceWindow inherits Window {\n    width: 100px;\n    height: 100px;\n    LayoutRow {\n        x: 4px;\n        y: 20px;\n        width: 40px;\n        height: 12px;\n    }\n}\n";
    // Write the fixture.
    std::fs::write(&fixture, source).expect("writing the fixture");
    // Generate it; a refusal panics with its text.
    let files = match window_to_kotlin(&options_for(fixture)) {
        // Success: the produced files.
        Ok(files) => files,
        // Failure: the refusal text names the file and line.
        Err(refusal) => panic!("fixture was refused:\n{refusal}"),
    };
    // Join every generated component, global and type file so assertions can read them together.
    let text = files
        .iter()
        .filter(|(path, _text)| return !path.starts_with("support/"))
        .map(|(_path, text)| return text.clone())
        .collect::<Vec<String>>()
        .join("\n");
    // The parent writes the layout-root component's place on its state and places it once.
    assert!(text.contains("layoutRow.x.init(4f)"), "text: {text}");
    assert!(text.contains("layoutRow.y.init(20f)"), "text: {text}");
    assert!(
        text.contains(
            "SlintPlace({ this.x = state.layoutRow.x.value; this.y = state.layoutRow.y.value"
        ),
        "text: {text}"
    );
    assert!(text.contains("LayoutRow(state.layoutRow)"), "text: {text}");
    // The child draws through its own layout without applying the place a second time.
    assert!(
        text.contains("SlintHorizontalLayout(state, modifier, placeSelf = false)"),
        "text: {text}"
    );
}

// What: `a_drawing_only_component_is_composed_only_while_it_shows` checks the guard written around a component that
// draws only rectangles.
// Why: a row holds a hover layer at rest and a ring without focus; both draw nothing, so composing them cost every row
// a composition each, while a component with a child of another kind must keep being composed.
#[test]
fn a_drawing_only_component_is_composed_only_while_it_shows() {
    // A disposable folder for the fixture.
    let folder = fixture_folder();
    // Path of the fixture file.
    let fixture = folder.path().join("fixture.slint");
    // One transparent leaf shade, one visibility-bound shape with a rectangle child, one component holding text and
    // one app-drawn transparent root.
    let source = "component Shade inherits Rectangle {\n    background: transparent;\n}\n\ncomponent Ring inherits Rectangle {\n    in property <bool> on: false;\n    visible: root.on;\n    background: transparent;\n    Rectangle {\n        width: 4px;\n        height: 4px;\n        background: red;\n    }\n}\n\ncomponent Label inherits Rectangle {\n    background: transparent;\n    Text {\n        text: \"x\";\n    }\n}\n\ncomponent Painted inherits Rectangle {\n    background: transparent;\n}\n\nexport component GuardWindow inherits Window {\n    width: 100px;\n    height: 100px;\n    Shade { width: 10px; height: 10px; }\n    Ring { width: 10px; height: 10px; }\n    Label { width: 10px; height: 10px; }\n    Painted { width: 10px; height: 10px; }\n}\n";
    // Write the fixture.
    std::fs::write(&fixture, source).expect("writing the fixture");
    // The app draws Painted's body itself, so its empty Slint root is not guarded.
    let mut options = options_for(fixture);
    options.app_drawn_components = vec!["Painted".to_string()];
    // Generate it; a refusal panics with its text.
    let files = window_to_kotlin(&options).expect("the fixture must be written");
    // Text of the window component alone.
    let text = files
        .iter()
        .find(|(path, _text)| return path.ends_with("GuardWindow.kt"))
        .map(|(_path, text)| return text.clone())
        .expect("the window must be written");
    // The leaf shade checks its own transparent rectangle and the shape with a child checks only its visibility.
    assert!(
        text.contains("SlintShownComponent(state.shade, drawsItselfOnly = true) {"),
        "text: {text}"
    );
    assert!(
        text.contains("SlintShownComponent(state.ring, drawsItselfOnly = false) {"),
        "text: {text}"
    );
    // The component holding text is still composed directly, because its text draws even over a transparent root.
    assert!(text.contains("Label(state.label)"), "text: {text}");
    assert!(
        !text.contains("SlintShownComponent(state.label"),
        "text: {text}"
    );
    // The app-drawn component keeps its wrapper, because the app's own body draws inside the transparent root.
    assert!(text.contains("Painted(state.painted)"), "text: {text}");
    assert!(
        !text.contains("SlintShownComponent(state.painted"),
        "text: {text}"
    );
}
