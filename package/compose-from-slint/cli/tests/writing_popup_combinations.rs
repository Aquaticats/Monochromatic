//! What:
//! the generator's tests for the popup and tooltip shapes that meet the other generated pieces:
//! a component with contents in a popup,
//! a popup in supplied contents,
//! a text field in a popup,
//! a tooltip on a layout cell with sizes,
//! and an animated popup place.
//! Why:
//! each example cuts one such combination from the player's files with invented words,
//! and the combined output must keep both features whole and leave no refusal.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! describe('popup combinations', () => { ... });
//! ```

use compose_from_slint::{
    GeneratorOptions,
    list_what_is_missing,
    window_to_kotlin,
};
use monochromatic_empty_home as _;
use std::path::PathBuf;

// What: `example_folder()` is the folder holding one `.slint` file per piece and combination.
// Why: every test runs the generator on the written example for one combination.
//
// In TS you'd write (pseudocode):
// ```ts
// function exampleFolder(): string { return path.join(__dirname, '..', 'example'); }
// ```
fn example_folder() -> PathBuf {
    // The crate's own folder plus its `example` subfolder.
    return PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("example");
}

// What: `options_for(file)` builds the options for one example file.
// Why: every test goes through the same entry point the command line uses.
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

// What: `generate(name)` runs the generator on one example and returns its window text.
// Why: a refusal panics the test with the file and line the generator stopped at.
//
// In TS you'd write (pseudocode):
// ```ts
// function generate(name: string): string { return windowToKotlin(optionsFor(exampleFolder().join(name)))[0][1]; }
// ```
fn generate(name: &str) -> String {
    // The options for this example.
    let options = options_for(example_folder().join(name));
    // Run the generator; a refusal panics with its text.
    let files = match window_to_kotlin(&options) {
        // Success: the generated files.
        Ok(files) => files,
        // Failure: the refusal text.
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

// What: `a_component_with_contents_in_a_popup_keeps_its_slot_and_child_sizes` checks the supplied children.
// Why: the component takes a content parameter, gets its child inside the popup, and the popup child's
// percent width, minimum width and stretch are written as properties and place sizes.
#[test]
fn a_component_with_contents_in_a_popup_keeps_its_slot_and_child_sizes() {
    // Generated window text.
    let text = generate("popup_contents_slot.slint");
    // The frame takes a layout content parameter and is called with its supplied children.
    assert!(text.contains("fun MenuFrame("), "text: {text}");
    assert!(
        text.contains("content: @Composable SlintBoxScope.() -> Unit = {}"),
        "text: {text}"
    );
    assert!(text.contains("MenuFrame(state.frame) {"), "text: {text}");
    // Its children live in the popup's content state.
    assert!(
        text.contains("val frame = MenuFrameState()"),
        "text: {text}"
    );
    assert!(text.contains("val rowText = TextState()"), "text: {text}");
    // A percent width stays a percent value and is not written as a fixed length override.
    assert!(
        text.contains("frame.widthPercent.init(100f)"),
        "text: {text}"
    );
    assert!(
        text.contains("frame.horizontalStretch.init(1f)"),
        "text: {text}"
    );
    assert!(
        text.contains("SlintPlace({ this.x = state.frame.x.value; this.y = state.frame.y.value; this.width = Float.NaN; this.height = state.frame.height.value; this.widthPercent = state.frame.widthPercent.value"),
        "text: {text}"
    );
    // The layout cells under the popup's child carry minimum sizes, stretch and percent sizes as layout_cell writes.
    assert!(text.contains("rowText.minWidth.init(80f)"), "text: {text}");
    assert!(
        text.contains("rowText.horizontalStretch.init(1f)"),
        "text: {text}"
    );
    assert!(
        text.contains("choose.widthPercent.init(100f)"),
        "text: {text}"
    );
    assert!(
        text.contains("Cell(source = state.rowText, visible = state.rowText.visible.value, layoutOrder = state.rowText.layoutOrder.value, sizes = { this.height = state.rowText.height.value; this.minWidth = state.rowText.minWidth.value"),
        "text: {text}"
    );
    assert!(
        text.contains("horizontalStretch = state.rowText.horizontalStretch.value"),
        "text: {text}"
    );
    assert!(
        text.contains("Cell(source = state.choose, visible = state.choose.visible.value, layoutOrder = state.choose.layoutOrder.value, sizes = { this.height = state.choose.height.value; this.minWidth = state.choose.minWidth.value"),
        "text: {text}"
    );
    assert!(
        text.contains("widthPercent = state.choose.widthPercent.value"),
        "text: {text}"
    );
    assert!(
        text.contains("SlintBoxCell(source = rowText, height = rowText.height.value, minWidth = rowText.minWidth.value"),
        "text: {text}"
    );
    assert!(
        text.contains("SlintBoxCell(source = choose, height = choose.height.value, minWidth = choose.minWidth.value"),
        "text: {text}"
    );
}

// What: `a_popup_inside_supplied_contents_is_written_in_the_callers_scope` checks the popup under a slot.
// Why: a listener opens and closes the popup that sits in another component's contents, so its state belongs
// to the enclosing screen and its call sits inside the supplied content lambda.
#[test]
fn a_popup_inside_supplied_contents_is_written_in_the_callers_scope() {
    // Generated window text.
    let text = generate("popup_in_supplied_contents.slint");
    // The host component takes the supplied content and the popup state lives in the screen root.
    assert!(text.contains("fun PopupHost("), "text: {text}");
    assert!(text.contains("PopupHost(state.host) {"), "text: {text}");
    assert!(
        text.contains("val innerPopup = PopupWindowState()"),
        "text: {text}"
    );
    // The popup is drawn inside the supplied content lambda with its own content state.
    assert!(text.contains("SlintPopupWindow("), "text: {text}");
    assert!(
        text.contains("remember(state.innerPopup.isOpen)"),
        "text: {text}"
    );
    assert!(text.contains("innerPopup.show()"), "text: {text}");
    assert!(text.contains("outer.innerPopup.close()"), "text: {text}");
}

// What: `a_text_field_in_a_popup_keeps_its_state_callbacks_and_functions` checks the field inside the content scope.
// Why: a listener types in a popup's field and its edited handler writes the enclosing screen's property.
#[test]
fn a_text_field_in_a_popup_keeps_its_state_callbacks_and_functions() {
    // Generated window text.
    let text = generate("popup_text_input.slint");
    // The field is one state in the popup's content state and is drawn by the text field support.
    assert!(
        text.contains("val field = TextInputState()"),
        "text: {text}"
    );
    assert!(text.contains("TextInput(state.field)"), "text: {text}");
    // Its binding reads the enclosing screen's draft property and its handler writes back to it.
    assert!(text.contains("field.text.bind {"), "text: {text}");
    assert!(text.contains("outer.draft.value"), "text: {text}");
    assert!(text.contains("outer.draft.set("), "text: {text}");
    assert!(text.contains("outer.editedCount.set("), "text: {text}");
    // The popup still opens and closes from its handlers.
    assert!(text.contains("cardPopup.show()"), "text: {text}");
    assert!(text.contains("outer.cardPopup.close()"), "text: {text}");
}

// What: `a_tooltip_on_a_layout_cell_keeps_the_cells_sizes` checks the tooltip wrapper inside a cell.
// Why: a tip on a sized layout cell must keep the cell's percent width, minimum width and stretch in both
// the cell and the layout's pure cell list.
#[test]
fn a_tooltip_on_a_layout_cell_keeps_the_cells_sizes() {
    // Generated window text.
    let text = generate("tooltip_layout_cell.slint");
    // The header cell carries its percent width, minimum width and stretch around the tooltip.
    assert!(
        text.contains("Cell(source = state.header, visible = state.header.visible.value, layoutOrder = state.header.layoutOrder.value, sizes = { this.height = state.header.height.value; this.minWidth = state.header.minWidth.value"),
        "text: {text}"
    );
    assert!(
        text.contains("horizontalStretch = state.header.horizontalStretch.value"),
        "text: {text}"
    );
    assert!(
        text.contains("widthPercent = state.header.widthPercent.value"),
        "text: {text}"
    );
    // The cell holds the tooltip wrapper around the header text.
    let header_cell = text
        .find("Cell(source = state.header")
        .expect("the header cell");
    let tooltip = text[header_cell..]
        .find("SlintTooltip(")
        .expect("the header tooltip");
    let header_text = text[header_cell..]
        .find("Text(state.header)")
        .expect("the header text");
    assert!(tooltip < header_text, "text: {text}");
    // The fixed cell keeps its preferred and minimum width under its own tooltip.
    assert!(
        text.contains("preferredWidth = state.fixed.preferredWidth.value"),
        "text: {text}"
    );
    assert!(
        text.contains("minWidth = state.fixed.minWidth.value"),
        "text: {text}"
    );
    // The layout's pure cell list carries the same constraints as layout_cell writes.
    assert!(
        text.contains("SlintBoxCell(source = header, height = header.height.value"),
        "text: {text}"
    );
    assert!(
        text.contains("minWidth = header.minWidth.value"),
        "text: {text}"
    );
    assert!(
        text.contains("horizontalStretch = header.horizontalStretch.value"),
        "text: {text}"
    );
    // Both tooltip content scopes are made only while their tip shows.
    assert!(text.contains("CellTip(state.cellTip)"), "text: {text}");
}

// What: `an_animated_popup_place_binds_an_animated_property` checks the popup's place animation.
// Why: a popup whose place is animated must keep its authored `animate` block instead of jumping to the end.
#[test]
fn an_animated_popup_place_binds_an_animated_property() {
    // Generated window text.
    let text = generate("popup_animated_place.slint");
    // The popup's x binding is animated with the authored duration and easing.
    assert!(
        text.contains("outer.cardPopup.x.bindAnimated({ SlintAnimationSpec(duration = 100f, delay = 0f, easing = SlintEasing.Linear"),
        "text: {text}"
    );
    assert!(
        text.contains("{ (if (outer.moved.value) 160f else 20f) }"),
        "text: {text}"
    );
    // Its place and size still draw through the popup support.
    assert!(text.contains("SlintPopupWindow("), "text: {text}");
    assert!(text.contains("state.cardPopup.x.value"), "text: {text}");
}

// What: `popup_combination_examples_leave_no_refusal_on_their_places` checks listing mode on all five examples.
// Why: after these combinations, every place that writes a popup, tooltip, text field, slot or animation in them is written.
#[test]
fn popup_combination_examples_leave_no_refusal_on_their_places() {
    // Each example's name and the names its listing must not mention.
    let cases: [(&str, &[&str]); 5] = [
        (
            "popup_contents_slot.slint",
            &["PopupWindow", "Tooltip", "can't be written as Compose yet"],
        ),
        (
            "popup_in_supplied_contents.slint",
            &["PopupWindow", "can't be written as Compose yet"],
        ),
        (
            "popup_text_input.slint",
            &[
                "PopupWindow",
                "TextInput",
                "can't be written as Compose yet",
            ],
        ),
        (
            "tooltip_layout_cell.slint",
            &["Tooltip", "can't be written as Compose yet"],
        ),
        (
            "popup_animated_place.slint",
            &["PopupWindow", "can't be written as Compose yet"],
        ),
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
