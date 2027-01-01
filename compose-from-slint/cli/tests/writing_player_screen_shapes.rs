//! What:
//! the generator's tests for shapes the player's twenty screens reach that earlier small examples did not.
//! Why:
//! each shape a full screen compile exposed has its own small example and a check that the writer handles it.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! describe('player screen shapes', () => { ... });
//! ```

use compose_from_slint::{
    GeneratorOptions,
    window_to_kotlin,
};
use monochromatic_empty_home as _;
use std::path::PathBuf;

// What: `example_folder()` is the folder holding one `.slint` file per piece.
// Why: the small fixtures for each screen compile shape live beside the other examples.
//
// In TS you'd write (pseudocode):
// ```ts
// function exampleFolder(): string { return path.join(__dirname, '..', 'example'); }
// ```
fn example_folder() -> PathBuf {
    // The crate's own folder plus its `example` subfolder.
    return PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("example");
}

// What: `options_for(file)` builds the generator options for one small example.
// Why: every test runs the same entry point the command line runs.
//
// In TS you'd write (pseudocode):
// ```ts
// function optionsFor(file: string): GeneratorOptions { return { slintFile: file, components: ['*'], ... }; }
// ```
fn options_for(file: PathBuf) -> GeneratorOptions {
    // One window per example; `*` selects the exported component.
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

// What: `generate(name)` runs the generator on one example and returns its written and support files.
// Why: tests check the generated Kotlin and the support method it calls.
//
// In TS you'd write (pseudocode):
// ```ts
// function generate(name: string): { text: string; support: [string, string][] } { ... }
// ```
fn generate(name: &str) -> (String, Vec<(String, String)>) {
    // Options naming one example file.
    let options = options_for(example_folder().join(name));
    // Run the generator; a refusal panics with its text.
    let files = match window_to_kotlin(&options) {
        // Success: the produced files.
        Ok(files) => files,
        // Failure: the refusal text.
        Err(refusal) => panic!("example {name} was refused:\n{refusal}"),
    };
    // Join every generated component, global and type file so assertions can read them together.
    let text = files
        .iter()
        .filter(|(path, _text)| return !path.starts_with("support/"))
        .map(|(_path, file_text)| return file_text.clone())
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

// What: a component inheriting Text extends TextState and keeps the text, colour and weight bindings.
// Why: SlintRootState only carries window properties, so a Text root lost text and font before this mend.
#[test]
fn component_root_extends_its_builtin_state_class() {
    // Generated window and support text.
    let (text, _support) = generate("text_root_state.slint");
    // The custom Text component extends TextState, not the window state.
    assert!(
        text.contains("open class HeadlineState : TextState()"),
        "text: {text}"
    );
    // Its written bindings reach the inherited text properties.
    assert!(text.contains("fontWeight.bind {"), "text: {text}");
    assert!(
        text.contains("wrap.bind { TextWrap.WordWrap }"),
        "text: {text}"
    );
    assert!(
        text.contains("color.bind { SolidColor(Color(0xFF202020)) }"),
        "text: {text}"
    );
}

// What: a child element with inline properties gets a generated state class that declares them.
// Why: RectangleState is shared by every rectangle and cannot hold properties written on one child.
#[test]
fn child_element_inline_properties_get_a_generated_state_class() {
    // Generated window and support text.
    let (text, _support) = generate("child_inline_props.slint");
    // The child's field uses a generated class extending RectangleState.
    assert!(
        text.contains("class Element_ChildInlineProps_0_RectangleState : RectangleState()"),
        "text: {text}"
    );
    // The inline declarations are fields on that class.
    assert!(
        text.contains("val chosen = Prop<Boolean>(false)"),
        "text: {text}"
    );
    assert!(text.contains("val edge = Prop<Float>(0f)"), "text: {text}");
    // The field's declared type is the generated class.
    assert!(
        text.contains("val rectangle = Element_ChildInlineProps_0_RectangleState()"),
        "text: {text}"
    );
}

// What: a repeated row item whose name matches an inherited property takes a free generated field name.
// Why: a scope state class extending a component state class must not declare a field that hides the base property.
#[test]
fn repeater_item_name_avoids_inherited_component_property() {
    // Generated window and support text.
    let (text, _support) = generate("repeater_item_name.slint");
    // The row item field avoids the inherited caption property and the row binds it to that property.
    assert!(
        text.contains("val caption1 = Prop<String>(initialCaption1)"),
        "text: {text}"
    );
    assert!(
        text.contains("caption.bind { caption1.value }"),
        "text: {text}"
    );
}

// What: Slint's std-widget AboutSlint takes the empty placeholder state and composable.
// Why: Slint's AboutSlint draws its embedded desktop logo; Compose had no class or composable for it.
#[test]
fn about_slint_uses_the_empty_placeholder() {
    // Generated window and support text.
    let (text, _support) = generate("about_slint.slint");
    // The field uses EmptyState and the tree draws Empty.
    assert!(text.contains("val about = EmptyState()"), "text: {text}");
    assert!(text.contains("Empty(state.about)"), "text: {text}");
    // No missing AboutSlint symbols remain.
    assert!(!text.contains("AboutSlintState"), "text: {text}");
    assert!(!text.contains("AboutSlint(state.about)"), "text: {text}");
}

// What: a TextInput's text two-way link calls a link method its text property provides.
// Why: TextInputTextProp kept the text binding but had no linkTwoWay, so the generated init did not compile.
#[test]
fn text_input_text_links_two_way() {
    // Generated window and support files.
    let (text, support) = generate("text_input_two_way.slint");
    // The generated init links the field text to the window property.
    assert!(
        text.contains("field.text.linkTwoWay(draft)"),
        "text: {text}"
    );
    // The field's text property offers that link method.
    let field = support
        .iter()
        .find(|(path, _text)| return path == "support/TextInputItem.kt")
        .map(|(_path, file_text)| return file_text.clone())
        .expect("TextInputItem.kt is shipped");
    assert!(
        field.contains("fun linkTwoWay(other: Prop<String>)"),
        "support: {field}"
    );
}

// What: a property linked to a ListView's content-y calls the list property's link overload.
// Why: ListViewProperty was not a Prop and had no linkTwoWay, so SearchPage's init did not compile.
#[test]
fn list_view_content_y_links_two_way() {
    // Generated window and support files.
    let (text, support) = generate("list_view_scroll_two_way.slint");
    // The generated init links the window property to the list's content-y.
    assert!(
        text.contains("scrollY.linkTwoWay(results.contentY)"),
        "text: {text}"
    );
    // The support Prop offers the link overload that moves the list.
    let props = support
        .iter()
        .find(|(path, _text)| return path == "support/Props.kt")
        .map(|(_path, file_text)| return file_text.clone())
        .expect("Props.kt is shipped");
    assert!(
        props.contains("fun linkTwoWay(other: ListViewProperty<T>)"),
        "support: {props}"
    );
}
