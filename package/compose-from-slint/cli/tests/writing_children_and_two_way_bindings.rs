//! What:
//! the generator's tests for `@children` content slots and `<=>` two-way bindings.
//! Why:
//! a component must draw the children its caller supplies at its slot,
//! nested and inherited with layout cells and `if`/`for` among them,
//! and a two-way binding must make two properties one with the right-hand value winning at the start,
//! refusing the other shapes Slint allows by name and line.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! describe('children slots and two-way bindings', () => { ... });
//! ```

use compose_from_slint::{
    GeneratorOptions,
    window_to_kotlin,
};
use monochromatic_empty_home as _;
use std::path::PathBuf;

// What: `fixture_folder()` creates a disposable folder under cargo's build test directory.
// Why: Rule ATH keeps test scratch out of the system temporary folder.
//
// In TS you'd write (pseudocode):
// ```ts
// function fixtureFolder(): TempDir { return mkdtempSync(join(targetTmpDir, 'fixture-')); }
// ```
fn fixture_folder() -> tempfile::TempDir {
    return tempfile::tempdir_in(env!("CARGO_TARGET_TMPDIR")).expect("a disposable folder");
}

// What: `example_folder()` is the folder holding one `.slint` file per element and property.
// Why: the tests read the examples in that folder.
//
// In TS you'd write (pseudocode):
// ```ts
// function exampleFolder(): string { return path.join(__dirname, '..', 'example'); }
// ```
fn example_folder() -> PathBuf {
    return PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("example");
}

// What: `options_for(file)` builds the options for one example file.
// Why: every test runs the same generator entry point the command line runs.
//
// In TS you'd write (pseudocode):
// ```ts
// function optionsFor(file: string): GeneratorOptions { return { slintFile: file, components: ['*'], ... }; }
// ```
fn options_for(file: PathBuf) -> GeneratorOptions {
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
// Why: the tests inspect the generated Kotlin directly, as the plan asks.
//
// In TS you'd write (pseudocode):
// ```ts
// function generate(name: string): string { return windowToKotlin(optionsFor(exampleFolder().join(name)))[0][1]; }
// ```
fn generate(name: &str) -> String {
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
    return text;
}

// What: a component with @children takes a content parameter, inherited stops forward it and a layout slot
// draws the supplied children as cells with an `if` and a `for` among them.
// Why: FocusStop, DeckAsAButton and OpenPill style components must show what their caller puts inside them.
#[test]
fn children_slots_write_content_parameters_and_layout_cells() {
    // Generated window text.
    let text = generate("children_slots.slint");
    // The component declaring @children at its root takes a plain content parameter.
    assert!(
        text.contains(
            "fun SlotFrame(state: SlotFrameState, modifier: Modifier = Modifier, content: @Composable () -> Unit = {})"
        ),
        "text: {text}"
    );
    // The code inside SlotFrame calls that content at the @children placeholder.
    let slot_frame_start = text.find("fun SlotFrame(").expect("SlotFrame composable");
    let slot_frame_end = text[slot_frame_start..]
        .find("\n}\n")
        .map(|offset| return slot_frame_start + offset)
        .expect("SlotFrame end");
    assert!(
        text[slot_frame_start..slot_frame_end].contains("content()"),
        "text: {text}"
    );
    // The inherited stop takes the same content parameter and forwards it to its base.
    assert!(
        text.contains(
            "fun SlotStop(state: SlotStopState, modifier: Modifier = Modifier, content: @Composable () -> Unit = {})"
        ),
        "text: {text}"
    );
    assert!(
        text.contains("SlotFrame(state, modifier, content)"),
        "text: {text}"
    );
    // A layout slot's content parameter receives the layout scope so its children become cells.
    assert!(
        text.contains(
            "fun Shelf(state: ShelfState, modifier: Modifier = Modifier, content: @Composable SlintBoxScope.() -> Unit = {})"
        ),
        "text: {text}"
    );
    // The layout's pure cells include the supplied cells between its own heading and footer,
    // each with the sizes it asks for.
    let heading_at = text
        .find("add(SlintBoxCell(source = heading, ")
        .expect("the shelf's heading cell");
    let slot_at = text
        .find("addAll(slintContentCells())")
        .expect("the shelf's supplied cells");
    let footer_at = text
        .find("add(SlintBoxCell(source = footer, ")
        .expect("the shelf's footer cell");
    assert!(
        heading_at < slot_at && slot_at < footer_at,
        "the shelf's cells stay in declaration order"
    );
    // The caller tells the layout which direct cell children its slot supplies.
    assert!(
        text.contains("shelf.slintContentCells = { syncSlintScopes()"),
        "text: {text}"
    );
    assert!(
        text.contains("add(SlintBoxCell(source = direct, "),
        "text: {text}"
    );
    // The shelf is called with a trailing content lambda that renders the if and for children.
    assert!(text.contains("Shelf(state.shelf) {"), "text: {text}");
    assert!(text.contains("if (extra.value)"), "text: {text}");
    assert!(
        text.contains("SlintRepeatedRows<Scope_ChildrenSlots_"),
        "text: {text}"
    );
    assert!(text.contains(".instances().forEachIndexed"), "text: {text}");
    // A row's state belongs to its place in the model, so no row carries a key.
    assert!(!text.contains("key("), "text: {text}");
    // The inherited stop's caller supplies its TouchArea child as the content lambda.
    assert!(text.contains("SlotStop(state.stop) {"), "text: {text}");
    assert!(
        text.contains("SlintTouchAreaElement(state.inside)"),
        "text: {text}"
    );
}

// What: a two-way binding links a property to a child's property, across a component boundary and to a global.
// Why: writes from either side must reach the one shared property and the right-hand side wins at the start.
#[test]
fn two_way_bindings_link_child_component_and_global_properties() {
    // Generated window text.
    let text = generate("two_way.slint");
    // The page links its own scroll-y to its panel's content-y inside the child component.
    assert!(
        text.contains("scrollY.linkTwoWay(panel.contentY)"),
        "text: {text}"
    );
    // The window links the page instance's scroll-y to the window's own page-scroll property.
    assert!(
        text.contains("page.scrollY.linkTwoWay(pageScroll)"),
        "text: {text}"
    );
    // The window and the dial each link a property to the global Meter's level.
    assert_eq!(
        text.matches("level.linkTwoWay(Meter.level)").count(),
        2,
        "text: {text}"
    );
    // The right-hand binding still installs normally, after the link, so its value starts the shared property.
    let link_position = text
        .find("panel.contentY.bind { 7f }")
        .expect("panel binding");
    let scroller_state_start = text
        .find("open class ScrollerState")
        .expect("Scroller state");
    assert!(link_position > scroller_state_start, "text: {text}");
    assert!(
        text[scroller_state_start..link_position].contains("scrollY.linkTwoWay(panel.contentY)"),
        "text: {text}"
    );
    // No placeholder expression leaks into a property binding.
    assert!(
        !text.contains("linkTwoWay") || !text.contains(".bind { Unit }"),
        "text: {text}"
    );
}

// What: two-way bindings through a struct field and into repeated-row model data are refused by name and line.
// Why: Slint allows both shapes and the writer only links whole properties.
#[test]
fn two_way_targets_beyond_whole_properties_are_refused_by_name() {
    // A disposable folder for the two fixtures.
    let folder = fixture_folder();
    // The struct field fixture has its two-way binding on line 6.
    let struct_fixture = folder.path().join("struct_twoway.slint");
    let struct_source = "export struct Pair { low: int, high: int }\nexport component Refused inherits Window {\n    width: 100px;\n    height: 40px;\n    in-out property <Pair> pair: { low: 1, high: 2 };\n    in-out property <int> low <=> root.pair.low;\n}\n";
    std::fs::write(&struct_fixture, struct_source).expect("writing the struct fixture");
    let struct_refusal = window_to_kotlin(&options_for(struct_fixture))
        .expect_err("the struct-field two-way binding must be refused");
    assert!(
        struct_refusal.contains("two-way binding through struct field `low`"),
        "refusal: {struct_refusal}"
    );
    assert!(
        struct_refusal.contains("struct_twoway.slint:6"),
        "refusal: {struct_refusal}"
    );
    // The model-data fixture has its two-way binding on line 6.
    let model_fixture = folder.path().join("model_twoway.slint");
    let model_source = "export component Refused inherits Window {\n    width: 100px;\n    height: 40px;\n    in-out property <[int]> values: [1, 2];\n    for item in root.values : Rectangle {\n        property <int> held;\n        held <=> item;\n    }\n}\n";
    std::fs::write(&model_fixture, model_source).expect("writing the model fixture");
    let model_refusal = window_to_kotlin(&options_for(model_fixture))
        .expect_err("the model-data two-way binding must be refused");
    assert!(
        model_refusal.contains("two-way binding into a repeated row's model data"),
        "refusal: {model_refusal}"
    );
    assert!(
        model_refusal.contains("model_twoway.slint:7"),
        "refusal: {model_refusal}"
    );
}
