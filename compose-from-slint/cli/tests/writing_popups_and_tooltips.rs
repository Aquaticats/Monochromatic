//! What:
//! the generator's tests for PopupWindow and Tooltip,
//! their show() and close() calls,
//! popups inside an `if` and a `for`,
//! and the shapes of those elements that stay refused by name.
//! Why:
//! one test file holds the popup and tooltip examples and their refusals together,
//! beside the support names they call.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! describe('popups and tooltips', () => { ... });
//! ```

use compose_from_slint::{
    GeneratorOptions,
    list_what_is_missing,
    window_to_kotlin,
};
use monochromatic_empty_home as _;
use std::path::PathBuf;

// What: `example_folder()` is the folder holding one `.slint` file per element and body shape.
// Why: each test runs the generator on the written example for one piece.
//
// In TS you'd write (pseudocode):
// ```ts
// function exampleFolder(): string { return path.join(__dirname, '..', 'example'); }
// ```
fn example_folder() -> PathBuf {
    // The crate's own folder plus its `example` subfolder.
    return PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("example");
}

// What: `fixture_folder()` creates a disposable folder under cargo's build test directory.
// Why: rule ATH and clippy keep test scratch out of the system temporary folder.
//
// In TS you'd write (pseudocode):
// ```ts
// function fixtureFolder(): TempDir { return mkdtempSync(join(targetTmpDir, 'fixture-')); }
// ```
fn fixture_folder() -> tempfile::TempDir {
    // Create the folder under cargo's own target tmp directory.
    return tempfile::tempdir_in(env!("CARGO_TARGET_TMPDIR")).expect("a disposable folder");
}

// What: `options_for(file)` builds the options for one example file.
// Why: every test uses the same entry point the command line uses.
//
// In TS you'd write (pseudocode):
// ```ts
// function optionsFor(file: string): GeneratorOptions { return { slintFile: file, components: ['*'], ... }; }
// ```
fn options_for(file: PathBuf) -> GeneratorOptions {
    // One window per example file; `*` selects the exported component.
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

// What: `generate(name)` runs the generator on one example and returns its window text and support files.
// Why: a refusal panics the test with the file and line the generator stopped at.
//
// In TS you'd write (pseudocode):
// ```ts
// function generate(name: string): [string, [string, string][]] { ... }
// ```
fn generate(name: &str) -> (String, Vec<(String, String)>) {
    // The options for this example.
    let options = options_for(example_folder().join(name));
    // Run the generator; a refusal panics with its text.
    let files = match window_to_kotlin(&options) {
        // Success: the generated files.
        Ok(files) => files,
        // Failure: the refusal text.
        Err(refusal) => panic!("example {name} was refused:\n{refusal}"),
    };
    // The root component file is named after the component and ends in .kt.
    let first_name = &files[0].0;
    assert!(
        first_name.ends_with(".kt"),
        "window file name: {first_name}"
    );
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

// What: `refused_fixture(source)` writes one `.slint` fixture and returns the generator's refusal text.
// Why: a shape Slint allows beyond this piece must stop with file and line, never be dropped.
//
// In TS you'd write (pseudocode):
// ```ts
// function refusedFixture(source: string): string { writeFileSync(path.join(dir, 'fixture.slint'), source); return expectErr(windowToKotlin(options)); }
// ```
fn refused_fixture(source: &str) -> String {
    // A disposable folder for one fixture.
    let folder = fixture_folder();
    // Path of the fixture inside it.
    let fixture = folder.path().join("fixture.slint");
    // Write the fixture.
    std::fs::write(&fixture, source).expect("writing the fixture");
    // Ask the generator for it.
    let result = window_to_kotlin(&options_for(fixture));
    // It must be refused.
    return result.expect_err("the fixture must be refused");
}

// What: `popup_menu_writes_the_popup_with_its_place_and_close_policy` checks the generated popup shape.
// Why: the menu opens at its authored place with its close policy, hosts its child content and shows and closes.
#[test]
fn popup_menu_writes_the_popup_with_its_place_and_close_policy() {
    // Generated window text and support files.
    let (text, support) = generate("popup_menu.slint");
    // The popup support files travel with the output.
    for file in ["SlintPopupWindow.kt", "SlintTooltip.kt", "PopupStates.kt"] {
        assert!(
            support
                .iter()
                .any(|(path, _)| return path == &format!("support/{file}")),
            "missing support/{file}"
        );
    }
    // The popup field is our state class holding its open state.
    assert!(
        text.contains("val cardPopup = PopupWindowState()"),
        "text: {text}"
    );
    // Its place, size and close policy bind in the content state it owns.
    assert!(
        text.contains("outer.cardPopup.x.bind { outer.anchorX.value }"),
        "text: {text}"
    );
    assert!(
        text.contains("outer.cardPopup.y.bind { outer.anchorY.value }"),
        "text: {text}"
    );
    assert!(text.contains("outer.cardPopup.width.bind"), "text: {text}");
    assert!(
        text.contains(
            "outer.cardPopup.closePolicy.bind { SlintPopupClosePolicy.CloseOnClickOutside }"
        ),
        "text: {text}"
    );
    // The popup is drawn through SlintPopupWindow with the host's window, insets and fold.
    assert!(text.contains("SlintPopupWindow("), "text: {text}");
    assert!(
        text.contains("state = state.cardPopup.open"),
        "text: {text}"
    );
    assert!(
        text.contains("LocalSlintContext.current.host.windowWidth"),
        "text: {text}"
    );
    assert!(
        text.contains("LocalSlintContext.current.host.foldTop"),
        "text: {text}"
    );
    assert!(
        text.contains("LocalSlintContext.current.host.insetBottom"),
        "text: {text}"
    );
    // Its children live in a content state created only while the popup is open.
    assert!(
        text.contains("remember(state.cardPopup.isOpen)"),
        "text: {text}"
    );
    assert!(text.contains("popupContent"), "text: {text}");
    // show() and close() come from a function and a handler.
    assert!(text.contains(".show()"), "text: {text}");
    assert!(text.contains(".close()"), "text: {text}");
    // is-open is read from the popup state.
    assert!(
        text.contains("menuOpen.bind { cardPopup.isOpen }"),
        "text: {text}"
    );
}

// What: `a_popup_inside_an_if_and_a_for_is_written_in_that_scope` checks the two nested scopes.
// Why: a conditional popup lives only inside its branch and a repeated popup has one state per row.
#[test]
fn a_popup_inside_an_if_and_a_for_is_written_in_that_scope() {
    // Generated conditional example text.
    let (conditional, _) = generate("popup_in_if.slint");
    // The popup sits inside the conditional scope and its content is remembered there.
    assert!(conditional.contains("if ("), "text: {conditional}");
    assert!(
        conditional.contains("SlintPopupWindow("),
        "text: {conditional}"
    );
    assert!(
        conditional.contains("innerPopup.open"),
        "text: {conditional}"
    );
    // The popup content resolves the row's own scope through `outer`.
    assert!(
        conditional.contains("outer.note.value"),
        "text: {conditional}"
    );
    // Generated repeated example text.
    let (repeated, _) = generate("popup_in_for.slint");
    // Each row has its own popup and content state.
    assert!(repeated.contains("forEachIndexed"), "text: {repeated}");
    assert!(
        repeated.contains("val rowPopup = PopupWindowState()"),
        "text: {repeated}"
    );
    assert!(repeated.contains("SlintPopupWindow("), "text: {repeated}");
    // The row item reaches the popup content through the row scope.
    assert!(repeated.contains("outer.name.value"), "text: {repeated}");
}

// What: `tooltip_writes_the_host_answer_and_its_conditional_tip` checks the generated tooltip shape.
// Why: a hovering device shows the authored Tip after the delay, a device without hover draws none,
// and an `if` tooltip is disabled with its condition.
#[test]
fn tooltip_writes_the_host_answer_and_its_conditional_tip() {
    // Generated window text and support files.
    let (text, _support) = generate("tooltip.slint");
    // The tip wrapper reads the device's hovering-pointer answer and window size.
    assert!(text.contains("SlintTooltip("), "text: {text}");
    assert!(
        text.contains("hasHover = LocalSlintContext.current.host.hasHover"),
        "text: {text}"
    );
    assert!(
        text.contains("windowWidth = LocalSlintContext.current.host.windowWidth"),
        "text: {text}"
    );
    // The conditional tip carries its condition as enabled.
    assert!(text.contains("enabled = state.cut.value"), "text: {text}");
    // The authored Tip child is drawn inside the tooltip lambda with its own remembered state.
    assert!(text.contains("tooltip = {"), "text: {text}");
    assert!(text.contains("Tip(state.tip)"), "text: {text}");
    // The Tip reads the owning screen property through the content scope.
    assert!(text.contains("outer.heading.value"), "text: {text}");
}

// What: `slint_popup_shapes_beyond_this_piece_are_refused_by_name_and_line` checks the named refusals.
// Why: the deprecated close-on-click, a simple-text Tooltip, a repeated Tooltip and
// a component inheriting PopupWindow stay refused at their lines rather than being skipped.
#[test]
fn slint_popup_shapes_beyond_this_piece_are_refused_by_name_and_line() {
    // The deprecated boolean close toggle is refused by its property name.
    let close_on_click = refused_fixture(
        "export component Refused inherits Window {\n    width: 100px;\n    popup := PopupWindow {\n        close-on-click: false;\n    }\n}\n",
    );
    assert!(
        close_on_click.contains("`close-on-click`"),
        "refusal: {close_on_click}"
    );
    assert!(
        close_on_click.contains("fixture.slint:4"),
        "refusal: {close_on_click}"
    );
    // A Tooltip with the simple text property is refused by name.
    let tooltip_text = refused_fixture(
        "export component Refused inherits Window {\n    width: 100px;\n    TouchArea {\n        Tooltip {\n            text: @markdown(\"Hi\");\n        }\n    }\n}\n",
    );
    assert!(
        tooltip_text.contains("property `text` of `Tooltip`"),
        "refusal: {tooltip_text}"
    );
    assert!(
        tooltip_text.contains("fixture.slint:5"),
        "refusal: {tooltip_text}"
    );
    // A repeated Tooltip is refused by name, by Slint itself.
    // Its text does not use the row's value: a debug build of Slint 1.20's compiler stops at a check of its own
    // (`object_tree.rs`, `repeated.is_some()`) before it says so.
    let repeated_tooltip = refused_fixture(
        "export component Refused inherits Window {\n    width: 100px;\n    property <[string]> names: [\"a\"];\n    TouchArea {\n        for name in root.names : Tooltip {\n            Text { text: \"Hi\"; }\n        }\n    }\n}\n",
    );
    assert!(
        repeated_tooltip.contains("Tooltip"),
        "refusal: {repeated_tooltip}"
    );
    assert!(
        repeated_tooltip.contains("fixture.slint:5"),
        "refusal: {repeated_tooltip}"
    );
    // A component inheriting PopupWindow is refused by name.
    let inherited_popup = refused_fixture(
        "component MyPopup inherits PopupWindow {\n    width: 100px;\n}\nexport component Refused inherits Window {\n    width: 100px;\n    MyPopup { }\n}\n",
    );
    assert!(
        inherited_popup.contains("PopupWindow"),
        "refusal: {inherited_popup}"
    );
    assert!(
        inherited_popup.contains("fixture.slint:1"),
        "refusal: {inherited_popup}"
    );
}

// What: `popup_and_tooltip_examples_leave_no_refusal_on_those_places` checks the listing mode on the examples.
// Why: after this piece, every place that writes PopupWindow, Tooltip, show or close is written.
#[test]
fn popup_and_tooltip_examples_leave_no_refusal_on_those_places() {
    // Each example's name and the names its listing must not mention.
    let cases: [(&str, &[&str]); 4] = [
        (
            "popup_menu.slint",
            &["PopupWindow", "ShowPopupWindow", "ClosePopupWindow"],
        ),
        (
            "popup_in_if.slint",
            &["PopupWindow", "ShowPopupWindow", "ClosePopupWindow"],
        ),
        (
            "popup_in_for.slint",
            &["PopupWindow", "ShowPopupWindow", "ClosePopupWindow"],
        ),
        ("tooltip.slint", &["Tooltip"]),
    ];
    for (name, forbidden) in cases {
        // The options for this example.
        let options = options_for(example_folder().join(name));
        // Run the listing mode to collect every refusal.
        let listed = match list_what_is_missing(&options) {
            // Success: the refusal lines.
            Ok(lines) => lines,
            // Failure: a reading error, not a missing piece.
            Err(error) => panic!("listing {name} failed: {error}"),
        };
        // The joined listing is what the test inspects.
        let joined = listed.join("\n");
        for refused in forbidden {
            assert!(
                !joined.contains(refused),
                "{name} still refused {refused}: {joined}"
            );
        }
    }
}
