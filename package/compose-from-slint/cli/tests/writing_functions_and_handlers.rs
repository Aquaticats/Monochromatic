//! What:
//! the generator's tests for functions,
//! handlers,
//! init callbacks,
//! global callbacks and element references.
//! Why:
//! these pieces all go through how a body is written,
//! so one test file holds their examples and their listings together.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! describe('functions, handlers and callbacks', () => { ... });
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

// What: `options_for(file)` builds the options for one example file.
// Why: every test uses the same entry point the command line uses.
//
// In TS you'd write (pseudocode):
// ```ts
// function optionsFor(file: string): GeneratorOptions { return { slintFile: file, component: '*', ... }; }
// ```
fn options_for(file: PathBuf) -> GeneratorOptions {
    // One window per example file; `*` selects the exported component.
    return GeneratorOptions {
        slint_file: file,
        component: "*".to_string(),
        kotlin_package: "test.screens".to_string(),
        output_folder: PathBuf::from("unused"),
        style_folder: None,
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
    // The first file is the generated window.
    return files[0].1.clone();
}

// What: functions with parameters, results, locals and number rules become Kotlin methods on the state classes.
// Why: Slint's `/` gives a float before an int result truncates, and a global function or callback must be called.
#[test]
fn functions_write_methods_and_slint_numbers() {
    // Generated window text.
    let text = generate("functions.slint");
    // Global methods keep their written names and Kotlin types.
    assert!(
        text.contains("fun tag(value: String): String"),
        "text: {text}"
    );
    assert!(
        text.contains("fun share(part: Int, whole: Int): Int"),
        "text: {text}"
    );
    assert!(
        text.contains("fun half(seconds: Float): Float"),
        "text: {text}"
    );
    assert!(
        text.contains("fun line(value: Float, count: Int): Float"),
        "text: {text}"
    );
    assert!(
        text.contains("fun floored(value: Float): Int"),
        "text: {text}"
    );
    assert!(
        text.contains("fun rounded(value: Float): Int"),
        "text: {text}"
    );
    assert!(
        text.contains("fun risen(value: Float): Int"),
        "text: {text}"
    );
    // A block used as a value runs its statements in a Kotlin run block.
    assert!(text.contains("run block@{"), "text: {text}");
    // The global object is emitted because calls reference it.
    assert!(text.contains("object Tally {"), "text: {text}");
    // A local variable is a Kotlin val.
    assert!(text.contains("val ratio ="), "text: {text}");
    // A component function call resolves to the component's own method.
    assert!(text.contains("fun step(by: Int): Int"), "text: {text}");
    // A pure callback invocation supplies its default value when no handler is wired.
    assert!(text.contains("stamp.f?.invoke("), "text: {text}");
}

// What: a handler body with locals, early returns and a callback result is a labeled lambda when it returns.
// Why: Kotlin cannot use a bare return inside a lambda; the returned value also drives the callback's result.
#[test]
fn handlers_write_locals_returns_and_changed_callbacks() {
    // Generated window text.
    let text = generate("handlers.slint");
    // The callback handler with an early return is a labeled lambda.
    assert!(text.contains("accepted.f = "), "text: {text}");
    assert!(text.contains("return@"), "text: {text}");
    // The local variable is written as a Kotlin val.
    assert!(text.contains("val first ="), "text: {text}");
    // The changed callback registers on the property after its binding.
    assert!(text.contains("value.onChanged {"), "text: {text}");
    // Compound assignment writes through the property setter.
    assert!(text.contains("changes.set("), "text: {text}");
}

// What: init callbacks become state initialization code in inside-out order.
// Why: Slint runs a component's own init after the init of the elements it contains.
#[test]
fn init_callbacks_run_children_then_root() {
    // Generated window text.
    let text = generate("init_callback.slint");
    // Both child init bodies and the root init body are written.
    assert!(text.contains("+ \"a\""), "text: {text}");
    assert!(text.contains("+ \"b\""), "text: {text}");
    assert!(text.contains("+ \"r\""), "text: {text}");
    // The first child's init comes before the root's init.
    let first_child = text.find("+ \"a\"").expect("first child init");
    let root_init = text.find("+ \"r\"").expect("root init");
    assert!(first_child < root_init, "text: {text}");
}

// What: global callback handlers and functions, and a child component's public function, all get calls.
// Why: globals are not selected by property reads alone, and a callback with no handler needs its default result.
#[test]
fn global_callbacks_and_child_functions_are_written() {
    // Generated window text.
    let text = generate("global_callback.slint");
    // The global object holds the callback handler and function.
    assert!(text.contains("object Ledger {"), "text: {text}");
    assert!(text.contains("label.f = "), "text: {text}");
    assert!(
        text.contains("fun doubled(value: Int): Int"),
        "text: {text}"
    );
    // The child component's public function is called on its state.
    assert!(text.contains("fun mark(value: Int): Int"), "text: {text}");
    assert!(text.contains(".mark("), "text: {text}");
    // A global callback call supplies the default value of its result type.
    assert!(text.contains("Ledger.unset.f?.invoke("), "text: {text}");
}

// What: an element handed on as a value is no longer an expression refusal.
// Why: the timer's restart call still needs the timers piece, but the element reference itself must be written.
#[test]
fn element_reference_is_not_refused() {
    // The options for the element reference example.
    let options = options_for(example_folder().join("element_reference.slint"));
    // Run the listing mode so every refusal at every place is printed.
    let listed = match list_what_is_missing(&options) {
        // Success: the refusal lines.
        Ok(lines) => lines,
        // Failure: a reading error, not a missing piece.
        Err(error) => panic!("listing failed: {error}"),
    };
    // The joined listing is what the test inspects.
    let joined = listed.join("\n");
    // The element reference expression itself is written now.
    assert!(!joined.contains("ElementReference"), "listing: {joined}");
    // The timer element and its restart builtin still belong to another piece and are refused by name.
    assert!(joined.contains("`Timer`"), "listing: {joined}");
    assert!(joined.contains("RestartTimer"), "listing: {joined}");
}
