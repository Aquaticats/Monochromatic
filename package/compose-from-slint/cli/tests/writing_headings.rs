//! What:
//! the generator's tests for the `--heading` option and the headings example.
//! Why:
//! a heading component's elements must carry Compose's `heading()` semantics,
//! and a name no component has
//! must be refused with the option's message.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! describe('headings', () => { it('writes heading semantics for the named component', () => {}); });
//! ```

/// What:
/// `use compose_from_slint::{GeneratorOptions, window_to_kotlin};` imports the generator entry point and its options.
/// Why:
/// the tests call the same entry point the command line calls and inspect the files it returns.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { windowToKotlin, type GeneratorOptions } from '../lib';
/// ```
use compose_from_slint::{
    GeneratorOptions,
    window_to_kotlin,
};
/// What:
/// `use monochromatic_empty_home as _;` links the repository's empty-home test helper.
/// Why:
/// every test binary in this repository links it so tests never read a real home.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import 'monochromatic-empty-home';
/// ```
use monochromatic_empty_home as _;
/// What:
/// `use std::path::PathBuf;` imports owned filesystem paths.
/// Why:
/// the example path and output folder are built as `PathBuf` values.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Strings stand in for paths.
/// ```
use std::path::PathBuf;

/// What:
/// `example_folder()` is the folder holding one `.slint` file per piece.
/// Why:
/// the headings example lives beside the other small examples.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function exampleFolder(): string { return path.join(__dirname, '..', 'example'); }
/// ```
fn example_folder() -> PathBuf {
    // The crate's own folder plus its `example` subfolder.
    return PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("example");
}

/// What:
/// `options_for(file, heading)` builds generator options for one example and optional heading component.
/// Why:
/// one helper keeps the refusal test and the written-heading test on the same option record shape.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function optionsFor(file: string, heading: string | undefined): GeneratorOptions
/// ```
fn options_for(
    file: PathBuf,
    heading: Option<&str>,
) -> GeneratorOptions {
    // The options name the example window and optionally the heading component.
    return GeneratorOptions {
        slint_file: file,
        components: vec!["*".to_string()],
        kotlin_package: "test.screens".to_string(),
        output_folder: PathBuf::from("unused"),
        style_folder: None,
        app_drawn_components: Vec::new(),
        heading_component: heading.map(str::to_string),
    };
}

/// What:
/// `heading_component_writes_compose_heading_semantics` checks the generated component file.
/// Why:
/// the option names one component,
/// and every element of it must carry `heading()` in its written Kotlin.
#[test]
fn heading_component_writes_compose_heading_semantics() {
    // Options naming the headings example and its HeadingText component.
    let options = options_for(example_folder().join("headings.slint"), Some("HeadingText"));
    // Generate the example; a refusal panics with the refusal text.
    let files = match window_to_kotlin(&options) {
        // Success: the generated files.
        Ok(files) => files,
        // Failure: print the refusal.
        Err(refusal) => panic!("the headings example was refused:\n{refusal}"),
    };
    // The generated HeadingText file's Kotlin.
    let heading_file = files
        .iter()
        .find(|(path, _text)| return path == "HeadingText.kt")
        .map(|(_path, text)| return text.clone())
        .expect("the HeadingText file is written");
    // The component's composable writes the heading semantics call for every element that uses it.
    assert!(
        heading_file.contains("Text(state, modifier, extraSemantics = { heading() })"),
        "HeadingText.kt:\n{heading_file}"
    );
    // The import of Compose's heading semantics is present.
    assert!(
        heading_file.contains("import androidx.compose.ui.semantics.heading"),
        "HeadingText.kt:\n{heading_file}"
    );
    // The generated screen calls the component composable inside the if, the for and the component.
    let screen_file = files
        .iter()
        .find(|(path, _text)| return path == "HeadingsSample.kt")
        .map(|(_path, text)| return text.clone())
        .expect("the HeadingsSample file is written");
    // The conditional and repeated placements draw through HeadingText.
    assert!(
        screen_file.contains("HeadingText(state."),
        "HeadingsSample.kt:\n{screen_file}"
    );
    // A plain Text element does not get the heading semantics in the screen file itself.
    assert!(
        !screen_file.contains("heading()"),
        "HeadingsSample.kt:\n{screen_file}"
    );
}

/// What:
/// `unknown_heading_component_is_refused_with_its_name` checks the option's validation.
/// Why:
/// a mistyped heading component name must stop the run instead of writing screens with no headings.
#[test]
fn unknown_heading_component_is_refused_with_its_name() {
    // Options naming a heading component no loaded file declares.
    let options = options_for(
        example_folder().join("headings.slint"),
        Some("NoSuchHeading"),
    );
    // Run the generator; the unknown name must be refused.
    let refusal = match window_to_kotlin(&options) {
        // Success would hide the missing component.
        Ok(_files) => panic!("an unknown heading component must be refused"),
        // The refusal text names the missing component.
        Err(refusal) => refusal,
    };
    // The refusal names the option and the missing component.
    assert!(
        refusal.contains("--heading") && refusal.contains("NoSuchHeading"),
        "refusal:\n{refusal}"
    );
}
