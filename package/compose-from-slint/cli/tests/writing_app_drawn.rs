//! What:
//! the generator's tests for a component the app draws itself.
//! Why:
//! the window must still place it,
//! link its state,
//! bind its callbacks and call its public functions,
//! while the component's own body stays out of the output and its public members become what the app draws from.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! describe('app-drawn components', () => { ... });
//! ```

use compose_from_slint::{
    GeneratorOptions,
    list_what_is_missing,
    window_to_kotlin,
};
use monochromatic_empty_home as _;
use std::path::PathBuf;

// What: `example_folder()` returns the folder holding the `.slint` examples.
// Why: the app-drawn example lives beside every other generator example.
//
// In TS you'd write (pseudocode):
// ```ts
// function exampleFolder(): string { return path.join(__dirname, '..', 'example'); }
// ```
fn example_folder() -> PathBuf {
    // The crate's own folder plus its `example` subfolder.
    return PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("example");
}

// What: `options_for(file)` builds the generator options for one example.
// Why: every test runs the same entry point the command line runs.
//
// In TS you'd write (pseudocode):
// ```ts
// function optionsFor(file: string): GeneratorOptions { return { slintFile: file, components: ['*'], appDrawnComponents: ['DrawnPane'], ... }; }
// ```
fn options_for(file: PathBuf) -> GeneratorOptions {
    // One exported window; DrawnPane is the component the app draws itself.
    return GeneratorOptions {
        slint_file: file,
        components: vec!["*".to_string()],
        kotlin_package: "test.screens".to_string(),
        output_folder: PathBuf::from("unused"),
        style_folder: None,
        heading_component: None,
        app_drawn_components: vec!["DrawnPane".to_string()],
    };
}

// What: `generate(name)` runs the generator on one example and returns its files by name.
// Why:
// tests check each file's Kotlin without depending on the order other files come in.
//
// In TS you'd write (pseudocode):
// ```ts
// function generate(name: string): Map<string, string> { ... }
// ```
fn generate(name: &str) -> Vec<(String, String)> {
    // Options naming this example and its app-drawn component.
    let options = options_for(example_folder().join(name));
    // Run the generator; a refusal panics with its text.
    return match window_to_kotlin(&options) {
        // Success: every generated file.
        Ok(files) => files,
        // Failure: the refusal text names the file and line.
        Err(refusal) => panic!("example {name} was refused:\n{refusal}"),
    };
}

// What: `file_named(files, name)` returns one generated file's text.
// Why:
// assertions name the file that must hold a declaration.
//
// In TS you'd write (pseudocode):
// ```ts
// function fileNamed(files: [string, string][], name: string): string { return files.find(([path]) => path === name)?.[1] ?? panic(name); }
// ```
fn file_named(
    files: &[(String, String)],
    name: &str,
) -> String {
    // Find the file by its relative path.
    return match files.iter().find(|(path, _text)| return path == name) {
        // Found: its text.
        Some((_path, text)) => text.clone(),
        // Missing: fail naming the file.
        None => panic!("{name} was not generated"),
    };
}

// What: `app_drawn_component_gets_a_state_and_an_app_interface` checks the app's side of the contract.
// Why:
// the app needs the component's public properties and callbacks on its state and a compile-time interface to implement.
#[test]
fn app_drawn_component_gets_a_state_and_an_app_interface() {
    // Generated files for the example.
    let files = generate("app_drawn.slint");
    // The component's own file holds only its state class.
    let pane = file_named(&files, "DrawnPane.kt");
    assert!(
        pane.contains("open class DrawnPaneState(val drawnPaneApp: DrawnPaneApp) : SlintFocusScopeElementState()"),
        "pane: {pane}"
    );
    // Public properties and callbacks become typed fields the app draws from.
    assert!(
        pane.contains("val caption = Prop<String>(\"\", true)"),
        "pane: {pane}"
    );
    assert!(pane.contains("caption.init(\"plain\")"), "pane: {pane}");
    assert!(
        pane.contains("val accent = Prop<Boolean>(false, true)"),
        "pane: {pane}"
    );
    assert!(
        pane.contains("val count = Prop<Int>(0, true)"),
        "pane: {pane}"
    );
    assert!(
        pane.contains("val scrollY = Prop<Float>(0f, true)"),
        "pane: {pane}"
    );
    assert!(
        pane.contains("val picked = Cb<(Int) -> Unit>()"),
        "pane: {pane}"
    );
    // No body is written: the unsupported GridLayout must not appear, and the composable only hands to the app.
    assert!(!pane.contains("GridLayout"), "pane: {pane}");
    assert!(
        pane.contains("state.drawnPaneApp.DrawnPane(state, appModifier)"),
        "pane: {pane}"
    );
    // The public function is forwarded to the app's interface with the state as first argument.
    assert!(
        pane.contains("fun bump(by: Int): Int = drawnPaneApp.bump(this, by)"),
        "pane: {pane}"
    );
    // The component root's own preferred and least width remain state bindings the layout reads.
    assert!(pane.contains("minWidth.init(50f)"), "pane: {pane}");
    assert!(pane.contains("preferredWidth.init(80f)"), "pane: {pane}");
    assert!(pane.contains("height.init(36f)"), "pane: {pane}");
    // The app interface takes the state, a modifier for its drawing and every public function.
    let app_file = file_named(&files, "DrawnPaneApp.kt");
    assert!(
        app_file.contains("interface DrawnPaneApp"),
        "app: {app_file}"
    );
    assert!(
        app_file
            .contains("@Composable\n    fun DrawnPane(state: DrawnPaneState, modifier: Modifier)"),
        "app: {app_file}"
    );
    assert!(
        app_file.contains("fun bump(state: DrawnPaneState, by: Int): Int"),
        "app: {app_file}"
    );
}

// What: `window_places_the_app_drawn_component_everywhere` checks the window written around it.
// Why:
// layout size, visibility, conditionals, two-way links, callbacks and public function calls must all reach the app state.
#[test]
fn window_places_the_app_drawn_component_everywhere() {
    // Generated files for the example.
    let files = generate("app_drawn.slint");
    // The window file.
    let window = file_named(&files, "AppDrawnSample.kt");
    // The window state takes the app interface as a required constructor parameter.
    assert!(
        window.contains("open class AppDrawnSampleState(val drawnPaneApp: DrawnPaneApp)"),
        "window: {window}"
    );
    // Every place calls the generated wrapper inside a focus order scope, with the app interface in the state.
    assert!(
        window.contains("DrawnPane(state.widePane)"),
        "window: {window}"
    );
    assert!(window.contains("SlintFocusOrderScope("), "window: {window}");
    // The public function call reaches the component's forwarding method from state initialization.
    assert!(window.contains("widePane.bump("), "window: {window}");
    // Two-way links attach both places to the window property and callbacks bind on the app state.
    assert!(
        window.contains("scrollY.linkTwoWay(outer.sharedScroll)"),
        "window: {window}"
    );
    assert!(
        window.contains("widePane.scrollY.linkTwoWay(sharedScroll)"),
        "window: {window}"
    );
    assert!(window.contains("picked.f = {"), "window: {window}");
    // The support wrapper handles visibility, assignment and the focus-scope root for the app's drawing.
    let support = file_named(&files, "support/AppDrawn.kt");
    assert!(support.contains("fun SlintAppDrawn("), "support: {support}");
    assert!(
        support.contains("SlintFocusScopeElement("),
        "support: {support}"
    );
}

// What: `app_drawn_component_body_is_not_checked_and_does_not_need_the_flag` checks the counterpart.
// Why:
// without the option the unsupported body is refused at its written line, so the option is what leaves it alone.
#[test]
fn app_drawn_component_body_is_not_checked() {
    // Options without any app-drawn name.
    let mut options = options_for(example_folder().join("app_drawn.slint"));
    options.app_drawn_components = Vec::new();
    // The generator refuses the GridLayout in the body.
    let refusal = match window_to_kotlin(&options) {
        // Success would mean the body was wrongly accepted without the option.
        Ok(_files) => panic!("the example without --app-drawn must be refused"),
        // Failure: its line names the GridLayout.
        Err(refusal) => refusal,
    };
    assert!(refusal.contains("GridLayout"), "refusal: {refusal}");
    // The listing mode is also clean when the component is app-drawn.
    let listed_options = options_for(example_folder().join("app_drawn.slint"));
    let missing =
        list_what_is_missing(&listed_options).expect("the app-drawn example lists no gaps");
    assert!(missing.is_empty(), "missing: {missing:?}");
}

// What: `drawn_page_fixture()` writes a component the app draws with a picture in a conditional layout child,
// standing as an `if` child of a layout in the window.
// Why: the row measurement walk must end at an app-drawn component's wrapper instead of visiting its unwritten body.
//
// In TS you'd write (pseudocode):
// ```ts
// function drawnPageFixture(): string { writeFileSync(fixture, source); return fixture; }
// ```
fn drawn_page_fixture() -> (tempfile::TempDir, PathBuf) {
    // A disposable folder for the fixture.
    let folder = tempfile::tempdir_in(env!("CARGO_TARGET_TMPDIR")).expect("a disposable folder");
    // Path of the fixture file inside the folder.
    let fixture = folder.path().join("drawn_page.slint");
    // The app-drawn component stands in an `if` child of a layout and its body has an unreadable picture in one.
    let source = "export component DrawnPage inherits Rectangle {\n    preferred-width: 60px;\n    min-height: 30px;\n    in property <bool> show: true;\n    VerticalLayout {\n        if root.show : Image { source: @image-url(\"absent.png\"); }\n    }\n}\n\nexport component WindowWithDrawnPage inherits Window {\n    width: 160px;\n    height: 120px;\n    in property <bool> show: true;\n    VerticalLayout {\n        if root.show : page := DrawnPage { }\n        after := Rectangle { height: 20px; }\n    }\n}\n";
    // Write the fixture.
    std::fs::write(&fixture, source).expect("writing the fixture");
    // Keep the folder alive beside the path it holds.
    return (folder, fixture);
}

// What: `app_drawn_component_in_a_conditional_layout_child_is_not_walked` checks the walker stops at the wrapper.
// Why: a picture in a page the app draws itself must not keep the whole window from being written.
#[test]
fn app_drawn_component_in_a_conditional_layout_child_is_not_walked() {
    // A disposable folder and the fixture path it holds.
    let (_folder, fixture) = drawn_page_fixture();
    // The fixture with DrawnPage left to the app.
    let options = GeneratorOptions {
        slint_file: fixture,
        components: vec!["*".to_string()],
        kotlin_package: "test.screens".to_string(),
        output_folder: PathBuf::from("unused"),
        style_folder: None,
        heading_component: None,
        app_drawn_components: vec!["DrawnPage".to_string()],
    };
    // The generator writes the window without walking the app-drawn body.
    let files = match window_to_kotlin(&options) {
        // Success: the generated files.
        Ok(files) => files,
        // Failure: the refusal should have ended at the app-drawn component.
        Err(refusal) => panic!("the app-drawn page still refused the window:\n{refusal}"),
    };
    // The app-drawn component's body is not written, but its state is.
    let page = file_named(&files, "DrawnPage.kt");
    assert!(page.contains("open class DrawnPageState"), "page: {page}");
    assert!(!page.contains("Image("), "page: {page}");
    // The window around it is written and places the wrapper.
    let window = file_named(&files, "WindowWithDrawnPage.kt");
    assert!(window.contains("DrawnPage("), "window: {window}");
}

// What: `unmeasurable_row_refusal_names_the_component_and_way_out` checks the refusal names what can't be written.
// Why: a line in a library file tells nobody which page failed or that `--app-drawn` leaves that page to the app.
#[test]
fn unmeasurable_row_refusal_names_the_component_and_way_out() {
    // A disposable folder and the fixture path it holds.
    let (_folder, fixture) = drawn_page_fixture();
    // The same fixture without the app-drawn option.
    let options = GeneratorOptions {
        slint_file: fixture,
        components: vec!["*".to_string()],
        kotlin_package: "test.screens".to_string(),
        output_folder: PathBuf::from("unused"),
        style_folder: None,
        heading_component: None,
        app_drawn_components: Vec::new(),
    };
    // The generator refuses the unreadable picture inside the layout's conditional child.
    let refusal = match window_to_kotlin(&options) {
        // Success would hide the refusal this test names.
        Ok(_files) => panic!("the unreadable picture must be refused"),
        // Failure: its text names the component and the way out.
        Err(refusal) => refusal,
    };
    // The refusal names the component that can't be written, that the rest can be, and the option that leaves it to the app.
    assert!(refusal.contains("DrawnPage"), "refusal: {refusal}");
    assert!(
        refusal.contains("--app-drawn DrawnPage"),
        "refusal: {refusal}"
    );
    assert!(refusal.contains("around it"), "refusal: {refusal}");
}
