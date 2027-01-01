//! What:
//! the generator's tests for the host accent answer and for an animation on a Flickable offset with no
//! written binding.
//! Why:
//! the player's theme asks the host for its accent through `SlintInternal.accent-color`,
//! and its folder rail animates `content-y` without writing a `content-y` expression;
//! the compiler stores that animation with an `Invalid` placeholder instead of an expression.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! describe('the host accent and the last single place', () => { ... });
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

// What: `options_for(file) -> GeneratorOptions` builds the options for one fixture file.
// Why: every test runs the same generator entry point the command line runs.
//
// In TS you'd write (pseudocode):
// ```ts
// function optionsFor(file: string): GeneratorOptions { return { slintFile: file, components: ['*'], ... }; }
// ```
fn options_for(file: PathBuf) -> GeneratorOptions {
    // One window per file; `*` selects the exported component.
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

// What: `generate_with(name)` runs the generator on one example and returns its window text and support files.
// Why: the tests check both the generated expression and the shipped host-answer support.
//
// In TS you'd write (pseudocode):
// ```ts
// function generateWith(name: string): [string, Map<string, string>] { ... }
// ```
fn generate_with(name: &str) -> (String, Vec<(String, String)>) {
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
    // Support files are the ones under the support folder.
    let support = files
        .iter()
        .filter(|(path, _text)| return path.starts_with("support/"))
        .cloned()
        .collect::<Vec<(String, String)>>();
    return (text, support);
}

// What: `accent_color_is_the_host_answer` checks the example writes the host accent answer.
// Why: the player's theme root reads `SlintInternal.accent-color` and the screens must follow the host's colour.
//
// In TS you'd write (pseudocode):
// ```ts
// test('writes the host accent answer', () => { ... });
// ```
#[test]
fn accent_color_is_the_host_answer() {
    // Generated window text and support files.
    let (text, support) = generate_with("accent_color.slint");
    // The accent answer reads the support object the host answer fills.
    assert!(
        text.contains("SlintHostAnswers.accentColor"),
        "text: {text}"
    );
    // The host answer carries a default transparent accent and the bridge documents its state.
    let props = support
        .iter()
        .find(|(name, _text)| return name.ends_with("Props.kt"))
        .map(|(_name, file_text)| return file_text.clone())
        .expect("Props.kt is shipped");
    assert!(
        props.contains("val accentColor: Color get() = Color.Transparent"),
        "support: {props}"
    );
    let host = support
        .iter()
        .find(|(name, _text)| return name.ends_with("SlintHostAnswers.kt"))
        .map(|(_name, file_text)| return file_text.clone())
        .expect("SlintHostAnswers.kt is shipped");
    assert!(
        host.contains("var accentColor: Color by mutableStateOf"),
        "support: {host}"
    );
}

// What: `animated_flickable_content_y_without_a_binding_is_written` checks the placeholder animation is written.
// Why: Slint stores an `Invalid` placeholder for `animate content-y` without a written binding; it means
// "animate assignments to the live offset", not a missing expression.
//
// In TS you'd write (pseudocode):
// ```ts
// test('writes animated Flickable content-y without a binding', () => { ... });
// ```
#[test]
fn animated_flickable_content_y_without_a_binding_is_written() {
    // Generated window text.
    let (text, _support) = generate_with("flickable_animated_content_y.slint");
    // The live offset gets the animation and no binding pins it to zero.
    assert!(
        text.contains("rail.contentY.animate { SlintAnimationSpec("),
        "text: {text}"
    );
    assert!(!text.contains("rail.contentY.bindAnimated"), "text: {text}");
}

// What: `a_written_binding_animated_on_a_flickable_offset_is_refused_by_name` checks the rest is refused.
// Why: Slint allows an animate block on a written content-y binding too, which this piece does not write;
// refusing it by name keeps the gap visible instead of emitting an unknown method.
//
// In TS you'd write (pseudocode):
// ```ts
// test('refuses a written animated Flickable binding by name', () => { ... });
// ```
#[test]
fn a_written_binding_animated_on_a_flickable_offset_is_refused_by_name() {
    // A disposable folder for one fixture.
    let folder = fixture_folder();
    // Path of the fixture.
    let fixture = folder.path().join("bound_animation.slint");
    // A Flickable that both binds and animates content-y.
    let source = "export component BoundRail inherits Window {\n    width: 120px;\n    height: 80px;\n    rail := Flickable {\n        width: 40px;\n        height: 80px;\n        content-y: 0px;\n        animate content-y { duration: 100ms;}\n    }\n}\n";
    // Write the fixture.
    std::fs::write(&fixture, source).expect("writing the fixture");
    // Ask the generator for it.
    let refusal = window_to_kotlin(&options_for(fixture))
        .expect_err("a written animated offset must be refused");
    // The refusal names the property at its written line.
    assert!(
        refusal.contains("bound_animation.slint:7"),
        "refusal: {refusal}"
    );
    assert!(refusal.contains("content-y"), "refusal: {refusal}");
}

// What: `an_animated_list_offset_is_refused_by_name` checks a ListView offset animation is named.
// Why: Slint allows `animate content-y` on a ListView, while this piece animates only a Flickable offset;
// a named refusal keeps the list animation visibly open instead of emitting an absent method.
//
// In TS you'd write (pseudocode):
// ```ts
// test('refuses an animated ListView offset by name', () => { ... });
// ```
#[test]
fn an_animated_list_offset_is_refused_by_name() {
    // A disposable folder for one fixture.
    let folder = fixture_folder();
    // Path of the fixture.
    let fixture = folder.path().join("animated_list.slint");
    // A ListView that animates content-y.
    let source = "import { ListView } from \"std-widgets.slint\";\nexport component AnimatedList inherits Window {\n    width: 120px;\n    height: 80px;\n    view := ListView {\n        width: 120px;\n        height: 80px;\n        animate content-y { duration: 100ms; }\n        for item in 3 : Rectangle { height: 30px; }\n    }\n}\n";
    // Write the fixture.
    std::fs::write(&fixture, source).expect("writing the fixture");
    // Ask the generator for it.
    let refusal = window_to_kotlin(&options_for(fixture))
        .expect_err("an animated list offset must be refused");
    // The refusal names the list and the property.
    assert!(refusal.contains("ListView"), "refusal: {refusal}");
    assert!(refusal.contains("content-y"), "refusal: {refusal}");
}
