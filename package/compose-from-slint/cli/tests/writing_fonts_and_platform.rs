//! What:
//! the generator's tests for the tied font,
//! its variation axes,
//! the window icon and the host's operating system.
//! Why:
//! the player's texts all use one family with per-text axes,
//! and a window icon or an OS check must either
//! degrade or reach the host answer instead of being refused.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! describe('fonts and platform', () => { ... });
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
// function optionsFor(file: string): GeneratorOptions { return { slintFile: file, components: ['*'], ... }; }
// ```
fn options_for(file: PathBuf) -> GeneratorOptions {
    // One window per example file; `*` selects every exported component.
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

// What: `generate(name)` generates one example file and returns its window text.
// Why: the written Kotlin is checked without compiling it in this Rust test.
//
// In TS you'd write (pseudocode):
// ```ts
// function generate(name: string): string { return windowToKotlin(optionsFor(exampleFolder() + '/' + name))[0][1]; }
// ```
fn generate(name: &str) -> String {
    // Run the generator on the named example.
    let files = match window_to_kotlin(&options_for(example_folder().join(name))) {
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

// What: `font_variations_and_window_default_family_are_written` checks the family default and both per-text properties.
// Why: the player names "Roboto Flex" once on the window and sets opsz and GRAD on every text.
//
// In TS you'd write (pseudocode):
// ```ts
// test('writes default-font-family and font-variations', () => { ... });
// ```
#[test]
fn font_variations_and_window_default_family_are_written() {
    // Generated window text.
    let text = generate("font_variations.slint");
    // The window default family becomes a Prop binding under its written name.
    assert!(
        text.contains("defaultFontFamily.bind { \"Roboto Flex\" }"),
        "text: {text}"
    );
    // Each text carries the variation list its source binds.
    assert!(text.contains("fontVariations.bind {"), "text: {text}");
    assert!(text.contains("FontTheme.variations("), "text: {text}");
    // The variation call reads the text's own font size.
    assert!(text.contains(".fontSize.value"), "text: {text}");
}

// What: `font_family_on_a_text_is_written` checks the desktop file's older per-text family binding.
// Why: the player files still name Inter at individual texts on the fix branch.
//
// In TS you'd write (pseudocode):
// ```ts
// test('writes font-family on a text', () => { ... });
// ```
#[test]
fn font_family_on_a_text_is_written() {
    // A disposable folder for one fixture.
    let folder = fixture_folder();
    // A fixture that names a family at one text.
    let fixture = folder.path().join("family.slint");
    // The family stands on line 5.
    let source = "export component Family inherits Window {\n    width: 120px;\n    height: 40px;\n    Text {\n        font-family: \"Inter Variable\";\n        text: \"Harbour\";\n    }\n}\n";
    // Write the fixture.
    std::fs::write(&fixture, source).expect("writing the fixture");
    // Generate the window.
    let files = match window_to_kotlin(&options_for(fixture)) {
        // Success: the produced files.
        Ok(files) => files,
        // Failure: the refusal names the family binding.
        Err(refusal) => panic!("font-family was refused:\n{refusal}"),
    };
    // The window text holds the family binding.
    let text = &files[0].1;
    assert!(
        text.contains("fontFamily.bind { \"Inter Variable\" }"),
        "text: {text}"
    );
}

// What: `default_font_weight_is_refused_by_name_and_line` keeps a Slint font property this piece does not write refused.
// Why: the player names no default weight and a silently dropped weight would change every text.
//
// In TS you'd write (pseudocode):
// ```ts
// test('refuses default-font-weight by name and line', () => { ... });
// ```
#[test]
fn default_font_weight_is_refused_by_name_and_line() {
    // A disposable folder for one fixture.
    let folder = fixture_folder();
    // A fixture writing the refused window property on line 3.
    let fixture = folder.path().join("weight.slint");
    // The property sits on line 4 of the file.
    let source = "export component Weight inherits Window {\n    width: 100px;\n    height: 40px;\n    default-font-weight: 600;\n}\n";
    // Write the fixture.
    std::fs::write(&fixture, source).expect("writing the fixture");
    // Ask the generator for it.
    let refusal =
        window_to_kotlin(&options_for(fixture)).expect_err("default-font-weight must be refused");
    // The refusal names the property and its line.
    assert!(
        refusal.contains("default-font-weight"),
        "refusal: {refusal}"
    );
    assert!(refusal.contains("weight.slint:4"), "refusal: {refusal}");
}

// What: `window_icon_is_accepted_and_left_undrawn` checks the window icon degrades on Android.
// Why: an Android window has no icon of its own, so the binding must not be refused or drawn.
//
// In TS you'd write (pseudocode):
// ```ts
// test('accepts a window icon and draws nothing for it', () => { ... });
// ```
#[test]
fn window_icon_is_accepted_and_left_undrawn() {
    // Generated window text.
    let text = generate("window_icon.slint");
    // The window title and its label still bind.
    assert!(text.contains("title.bind { \"Lantern\" }"), "text: {text}");
    // The icon binding is not written as a property assignment.
    assert!(!text.contains("icon.bind"), "text: {text}");
    // The picture name does not reach the generated drawing.
    assert!(!text.contains("window_mark.svg"), "text: {text}");
}

// What: `platform_os_is_written_as_the_host_answer` checks the OS check reads the host answer.
// Why: an Android host answers android, so the Linux-only description stays empty there.
//
// In TS you'd write (pseudocode):
// ```ts
// test('writes Platform.os as the host answer', () => { ... });
// ```
#[test]
fn platform_os_is_written_as_the_host_answer() {
    // Generated window text.
    let text = generate("platform_os.slint");
    // The property reads the host's OS answer.
    assert!(text.contains("SlintPlatform.os"), "text: {text}");
    // The comparison uses Slint's own enum value name.
    assert!(text.contains("OperatingSystemType.Linux"), "text: {text}");
}

// What: `text_input_writes_font_family_and_variations` checks the font properties the player's fields bind.
// Why: the player's TextInput binds font-variations like every Text, and the generator must pass it to the field.
//
// In TS you'd write (pseudocode):
// ```ts
// test('writes TextInput font-family and font-variations', () => { ... });
// ```
#[test]
fn text_input_writes_font_family_and_variations() {
    // A disposable folder for one fixture.
    let folder = fixture_folder();
    // A TextInput carrying both font properties.
    let fixture = folder.path().join("field_font.slint");
    // Both properties are written on lines 5 and 6.
    let source = "export component FieldFont inherits Window {\n    width: 120px;\n    height: 40px;\n    TextInput {\n        font-family: \"Roboto Flex\";\n        font-variations: [\"'opsz' 16\", \"'GRAD' 150\"];\n        text: \"Harbour\";\n    }\n}\n";
    // Write the fixture.
    std::fs::write(&fixture, source).expect("writing the fixture");
    // Generate the window.
    let files = match window_to_kotlin(&options_for(fixture)) {
        // Success: the produced files.
        Ok(files) => files,
        // Failure: the refusal names the font property.
        Err(refusal) => panic!("TextInput font properties were refused:\n{refusal}"),
    };
    // The generated state binds both font properties under their written names.
    let text = &files[0].1;
    assert!(
        text.contains("fontFamily.bind { \"Roboto Flex\" }"),
        "text: {text}"
    );
    assert!(text.contains("fontVariations.bind {"), "text: {text}");
}

// What: `palette_color_scheme_reads_the_hosts_system_dark_answer` checks Slint's standard Palette global.
// Why: the player's theme asks the standard Palette global whether the system is dark, and the Compose output
// needs a host-backed answer and no undefined `Palette` symbol.
//
// In TS you'd write (pseudocode):
// ```ts
// test('writes Palette.color-scheme as the host system dark answer', () => { ... });
// ```
#[test]
fn palette_color_scheme_reads_the_hosts_system_dark_answer() {
    // A disposable folder for one fixture.
    let folder = fixture_folder();
    // A fixture that reads the standard Palette global's color scheme.
    let fixture = folder.path().join("palette_probe.slint");
    // The standard import and the scheme comparison.
    let source = "import { Palette } from \"std-widgets.slint\";\nexport component PaletteProbe inherits Window {\n    width: 120px;\n    height: 40px;\n    out property <bool> dark: Palette.color-scheme == ColorScheme.dark;\n}\n";
    // Write the fixture.
    std::fs::write(&fixture, source).expect("writing the fixture");
    // Generate the window.
    let files = match window_to_kotlin(&options_for(fixture)) {
        // Success: the produced files.
        Ok(files) => files,
        // Failure: the refusal names the missing piece.
        Err(refusal) => panic!("Palette.color-scheme was refused:\n{refusal}"),
    };
    // The generated binding reads the host's system dark answer and its generated enum constants.
    let text = &files[0].1;
    assert!(text.contains("SlintPlatform.systemDark"), "text: {text}");
    assert!(text.contains("E_ColorScheme.Dark"), "text: {text}");
    // No undefined Palette object is named.
    assert!(!text.contains("Palette.colorScheme"), "text: {text}");
}
