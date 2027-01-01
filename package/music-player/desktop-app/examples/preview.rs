//! What:
//!     `preview` is the example program that draws or shows one exported `.slint` window with the player's Slint copy.
//! Why:
//!     The desktop player's markup uses the fork's `font-variations` property (D218),
//!     so its preview windows and screenshot task need a viewer built from the same Slint crates.
//!     Run it from this package with
//!     `cargo run --example preview -- --project-root . --component <name> <file>`.

/// Import the preview viewer implementation from the test-side support folder.
/// What:
///     `#[path = "../tests/ui_preview_viewer/viewer.rs"]` points `mod viewer` at the shared implementation file,
///     which both this example and the integration test compile.
/// Why:
///     One implementation serves the example command,
/// the screenshot task and the integration test.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as viewer from "../tests/ui_preview_viewer/viewer.ts";
/// ```
#[path = "../tests/ui_preview_viewer/viewer.rs"]
mod viewer;

/// Start the preview viewer from the process arguments.
/// What:
///     `main` hands the native command-line words to `viewer::run_from_arguments`.
/// Why:
///     Running the example is how a person or task draws or opens a preview window.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// try {
///   runFromArguments(process.argv);
/// } catch (error) {
///   console.error(String(error));
///   process.exit(1);
/// }
/// ```
fn main() {
    // What: Run the viewer and explain a failure on standard error.
    // Why: A command that cannot compile or write must exit nonzero with its reason.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // try {
    //   runFromArguments(process.argv);
    // } catch (error) {
    //   console.error(String(error));
    //   process.exit(1);
    // }
    // ```
    if let Err(error) = viewer::run_from_arguments(std::env::args_os()) {
        // What: Print the error chain with its context.
        // Why: The terminal shows why the preview command failed.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // console.error(String(error));
        // ```
        eprintln!("{error:#}");
        // What: Stop with status one.
        // Why: A failed compile or write must not look like success to a task or script.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // process.exit(1);
        // ```
        std::process::exit(1);
    }
}
