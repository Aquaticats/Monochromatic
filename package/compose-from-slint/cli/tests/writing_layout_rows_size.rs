//! What:
//! the generator's tests for the size functions of layouts that hold `for` or `if` children.
//! Why:
//! a layout's preferred and least heights must count every repeated row and every present conditional cell,
//! so the generated cells list reads the same row states the composable draws,
//! at the root or in a child layout.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! describe('layout row sizes', () => { ... });
//! ```

// What: `use compose_from_slint::{GeneratorOptions, window_to_kotlin};` imports the entry point and its options.
// Why: the tests run the exact call the command line runs on the fixture.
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
// Why: fixture and example paths outlive the helper calls.
//
// In TS you'd write (pseudocode):
// ```ts
// import { PathBuf } from 'std/path';
// ```
use std::path::PathBuf;

// What: `example_folder()` is the folder holding one `.slint` file per piece.
// Why: the layout row fixture lives beside the other examples.
//
// In TS you'd write (pseudocode):
// ```ts
// function exampleFolder(): string { return path.join(__dirname, '..', 'example'); }
// ```
fn example_folder() -> PathBuf {
    // The crate's own folder plus its `example` subfolder.
    return PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("example");
}

// What: `fixture_folder()` creates a disposable folder under cargo's target test directory.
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

// What: `layout_cells_count_repeated_rows_and_conditionals` checks the generated cells of the example.
// Why: the layout size functions must read the holder rows and the present conditional state, not only static cells.
#[test]
fn layout_cells_count_repeated_rows_and_conditionals() {
    // Generated window text.
    let text = generate("layout_rows_size.slint");
    // The repeated row holder is declared on the component state.
    assert!(
        text.contains("SlintRepeatedRows<Scope_LayoutRowsSize_"),
        "text: {text}"
    );
    // The repeated rows are synced from the model before the cells are built.
    assert!(
        text.contains("namesLayout.cells = { syncSlintScopes()"),
        "text: {text}"
    );
    // The repeated rows enter the layout's cell list through their reusable holder cells.
    assert!(text.contains(".cells("), "text: {text}");
    assert!(
        text.contains("create = { slintRow -> SlintBoxCell(source = slintRow) }"),
        "text: {text}"
    );
    // A conditional child's state is held only while the condition is true and adds one cell then.
    assert!(text.contains("if (showExtra.value)"), "text: {text}");
    assert!(
        text.contains("add(SlintBoxCell(source = slintConditional"),
        "text: {text}"
    );
    // The wrapped text row's constraint and width reach the layout's cell list.
    assert!(
        text.contains("wrappedLayout.cells = { syncSlintScopes()"),
        "text: {text}"
    );
    // The component's own window properties include the measured layout sizes.
    assert!(
        text.contains("namesHeight.bind { namesLayout.intrinsicInfoV("),
        "text: {text}"
    );
}

// What: `root_layout_cells_count_its_rows_and_conditions` checks a component whose root is a layout.
// Why: a root layout inherits the layout state class and must fill its own cells too, not only child layout fields.
#[test]
fn root_layout_cells_count_its_rows_and_conditions() {
    // A disposable folder for the fixture.
    let folder = fixture_folder();
    // Path of the fixture file.
    let fixture = folder.path().join("root_rows.slint");
    // A component inheriting VerticalLayout with both a repeated row and a conditional row.
    let source = "export component RootRows inherits VerticalLayout {\n    in-out property <bool> show: true;\n    for name in [\"Harbour\", \"Lantern\"] : Rectangle { min-height: 20px; }\n    if root.show : Rectangle { min-height: 30px; }\n}\n";
    // Write the fixture.
    std::fs::write(&fixture, source).expect("writing the fixture");
    // Ask the generator for it.
    let files = window_to_kotlin(&options_for(fixture)).expect("the fixture must be generated");
    // The generated window text.
    let text = files[0].1.clone();
    // The root layout fills its own cells lambda with the sync call and both kinds of children.
    assert!(text.contains("cells = { syncSlintScopes()"), "text: {text}");
    assert!(
        text.contains("SlintRepeatedRows<Scope_RootRows_"),
        "text: {text}"
    );
    assert!(
        text.contains("create = { slintRow -> SlintBoxCell(source = slintRow) }"),
        "text: {text}"
    );
    assert!(text.contains("if (show.value)"), "text: {text}");
    assert!(
        text.contains("add(SlintBoxCell(source = slintConditional"),
        "text: {text}"
    );
}

// What: `image_row_without_fixed_size_is_refused_by_line` checks the refusal of a row whose picture file has no known size.
// Why: a size function must never write a smaller number for an image whose natural size cannot be read from its source.
#[test]
fn image_row_without_fixed_size_is_refused_by_line() {
    // A disposable folder for the fixture.
    let folder = fixture_folder();
    // Path of the fixture file.
    let fixture = folder.path().join("image_row.slint");
    // The Image inside the for row has no fixed size, on line 4.
    let source = "export component ImageRow inherits Window {\n    width: 100px;\n    VerticalLayout {\n        for item in [1, 2] : Image { source: @image-url(\"x.png\"); }\n    }\n}\n";
    // Write the fixture.
    std::fs::write(&fixture, source).expect("writing the fixture");
    // Ask the generator for it.
    let refusal =
        window_to_kotlin(&options_for(fixture)).expect_err("an unfixed image row must be refused");
    // The refusal names the image, drawing, and its line.
    assert!(refusal.contains("Image"), "refusal: {refusal}");
    assert!(refusal.contains("drawing"), "refusal: {refusal}");
    assert!(refusal.contains("image_row.slint:4"), "refusal: {refusal}");
}

// What: `image_row_with_a_readable_source_is_written` checks a conditional picture with a known file size is accepted.
// Why: Slint gives such a picture the size of its file before drawing, so the layout size function can count it.
#[test]
fn image_row_with_a_readable_source_is_written() {
    // A disposable folder for the fixture.
    let folder = fixture_folder();
    // Path of the fixture file.
    let fixture = folder.path().join("picture_row.slint");
    // Copy the example picture beside the fixture so its relative @image-url resolves.
    std::fs::copy(
        example_folder().join("picture_mark.svg"),
        folder.path().join("picture_mark.svg"),
    )
    .expect("copying the picture");
    // A conditional picture in a vertical layout, with no fixed width or height.
    let source = "export component PictureRow inherits Window {\n    in-out property <bool> show: true;\n    width: 120px;\n    height: 80px;\n    VerticalLayout {\n        if root.show : Image { source: @image-url(\"picture_mark.svg\"); }\n    }\n}\n";
    // Write the fixture.
    std::fs::write(&fixture, source).expect("writing the fixture");
    // Ask the generator for it.
    let files =
        window_to_kotlin(&options_for(fixture)).expect("a readable picture must be written");
    // The generated window binds the picture with its file's 32 by 16 natural size.
    let text = &files[0].1;
    assert!(text.contains("Img("), "text: {text}");
    assert!(text.contains("32f"), "text: {text}");
    assert!(text.contains("16f"), "text: {text}");
}
