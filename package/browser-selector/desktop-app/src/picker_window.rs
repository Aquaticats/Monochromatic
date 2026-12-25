//! The picker window:
//! what it shows for a command line,
//! and how it is made.
//!
//! The picker that runs on its own and the server's windows use the same functions,
//! so both show the same thing for the same arguments.

/// A piece of the operating system's text,
/// owned.
/// What:
///     `OsString` is a command line argument,
///     which need not be valid Unicode.
///     Its sibling `String` is always valid UTF-8.
/// Why:
///     A path given as an argument can hold any bytes.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in, so there is nothing to import: a `string` from `process.argv`.
/// ```
use std::ffi::OsString;
/// A borrowed path.
/// What:
///     `Path` is a path someone else owns,
///     as `str` is to `String`.
/// Why:
///     The folder a relative path is read against is only read.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in, so there is nothing to import: a `string`.
/// ```
use std::path::Path;

/// A list the window can show.
/// What:
///     `ModelRc` is Slint's shared handle on a list the markup repeats over.
/// Why:
///     The rows' texts are given to the window as one.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { ReadonlyArray } from 'typescript';
/// ```
use slint::ModelRc;
/// Slint's own text type.
/// What:
///     `SharedString` is text the window and the program share without copying.
///     Its siblings are `String` and `&str`.
/// Why:
///     The window's properties take it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in, so there is nothing to import: a `string`.
/// ```
use slint::SharedString;
/// A list model backed by a list.
/// What:
///     `VecModel` is a `ModelRc`'s contents made from a `Vec`,
///     Rust's growable array.
/// Why:
///     The rows' texts are collected into one.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in, so there is nothing to import: an array.
/// ```
use slint::VecModel;

/// A row of the picker,
/// from this crate.
/// What:
///     `crate::` starts a path at this crate's own top.
/// Why:
///     The window's content holds the rows.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { Choice } from './browser_choices.ts';
/// ```
use crate::browser_choices::Choice;
/// The desktop's browsers and their profiles.
/// What:
///     The module `browser_discovery` of this crate.
/// Why:
///     A readable address gets the rows it finds.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as browserDiscovery from './browser_discovery_on_linux.ts';
/// ```
use crate::browser_discovery;
/// The reader of the incoming link or path.
/// What:
///     The module `target` of this crate.
/// Why:
///     It turns the argument into an address a browser takes.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as target from './target.ts';
/// ```
use crate::target;
/// The fonts of the picker's windows.
/// What:
///     The module `fonts_of_picker_windows` of this crate.
/// Why:
///     Every text a window is given needs a font that draws all of it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as fonts from './fonts_of_picker_windows.ts';
/// ```
use crate::fonts_of_picker_windows;

/// Slint emits implicit returns and shadowing in generated Rust.
/// Keep the exemptions inside this module so the maintained source follows the crate lints.
/// See `doc/troubleshooting/slint-generated-rust-implicit-return.md` for the include boundary.
#[allow(
    clippy::implicit_return,
    clippy::shadow_reuse,
    clippy::shadow_same,
    clippy::shadow_unrelated
)]
mod slint_generated {
    // `slint::include_modules!()` puts the Rust the markup was compiled into at this place; the `!` marks a
    // macro, code that writes code.
    slint::include_modules!();
}

/// The window's type,
/// from the compiled markup.
/// What:
///     `pub use` imports a name and offers it to whoever uses this file.
///     `Picker` is the window of `ui/picker.slint`.
/// Why:
///     Both programs keep handles to windows.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export { Picker } from './ui/picker.ts';
/// ```
pub use slint_generated::Picker;

/// What:
///     Everything one window shows,
///     and the address its rows open.
///     `struct` declares a record type.
/// Why:
///     Reading the arguments is kept apart from making the window.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export type Content = { shownTarget: string; address: string; choices: Choice[]; message: string };
/// ```
pub struct Content {
    /// The link or path as the window prints it.
    /// What:
    ///     `String` is owned UTF-8 text,
    ///     the sibling of the borrowed `&str`.
    pub shown_target: String,
    /// The address a browser is given;
    /// empty when there is nothing to open.
    pub address: String,
    /// The rows.
    /// What:
    ///     `Vec<Choice>` is an owned list.
    pub choices: Vec<Choice>,
    /// The line of explanation under the rows;
    /// empty when there is nothing to explain.
    pub message: String,
}

/// What:
///     The content of a window for the command line arguments of one request.
///     `&[OsString]` lends the list;
///     `&Path` lends the folder a relative path is read against.
/// Why:
///     One link or file gets rows;
///     anything else gets a sentence saying what to do.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export function contentFor(args: readonly string[], currentFolder: string): Content;
/// ```
pub fn content_for(
    arguments: &[OsString],
    current_folder: &Path,
) -> Content {
    // What:     `let mut` declares a record that may change; `String::new()` is empty text and `Vec::new()` an empty
    //           list.
    // Why:      Each case below fills in what it has.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const content = { shownTarget: '', address: '', choices: [], message: '' };
    // ```
    let mut content = Content {
        shown_target: String::new(),
        address: String::new(),
        choices: Vec::new(),
        message: String::new(),
    };
    // What:     `match arguments { [] => ..., [input] => ..., _ => ... }` branches on how many entries the list has:
    //           none, exactly one (named `input`) or anything else.
    // Why:      The picker takes exactly one.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (args.length === 0) { } else if (args.length === 1) { const [input] = args; } else { }
    // ```
    match arguments {
        // `.to_owned()` copies the fixed text into owned text the record keeps.
        [] => content.message = "Open a link or HTML file to choose a browser.".to_owned(),
        [input] => {
            // What:     `match` on the `Result` ("success or error"): `Ok(incoming)` with the parsed address,
            //           `Err(error)` with the reason it was refused.
            // Why:      A refused input shows its reason in the window.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // try { const incoming = parse(input, currentFolder); } catch (error) { content.message = String(error); }
            // ```
            match target::parse(input, current_folder) {
                Ok(incoming) => {
                    content.shown_target = incoming.display;
                    content.address = incoming.uri;
                    content.choices = browser_discovery::find_choices();
                    if content.choices.is_empty() {
                        content.message = "No browsers are registered on this desktop.".to_owned();
                    }
                }
                // `.to_string()` writes the error's own words into text.
                Err(error) => content.message = error.to_string(),
            }
        }
        _ => content.message = "Open one link or local file per request.".to_owned(),
    }
    return content;
}

/// What:
///     Makes a window that shows `content`.
///     `&Content` lends it;
///     `Result<Picker, slint::PlatformError>` is "a window,
///     or why none could be made".
///     The window is not shown yet.
/// Why:
///     The caller connects its own actions before showing it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export function newPicker(content: Content): Picker;
/// ```
pub fn new_picker(content: &Content) -> Result<Picker, slint::PlatformError> {
    // What:     `vec![a, b]` is a list of borrowed texts, with `.as_str()` viewing owned text as borrowed;
    //           `.extend` appends the rows' texts.
    // Why:      Every character the window shows has to have a font before the window is made.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // await makeReadyToDraw([content.shownTarget, content.message, ...content.choices.map((choice) => choice.label)]);
    // ```
    let mut texts = vec![content.shown_target.as_str(), content.message.as_str()];
    texts.extend(content.choices.iter().map(|choice| return choice.label.as_str()));
    fonts_of_picker_windows::make_ready_to_draw(&texts);
    // `?` returns the failure at once.
    let picker = Picker::new()?;
    // The window is there; the first one says which fonts it got.
    fonts_of_picker_windows::note_that_a_window_was_made();
    // What:     `.as_str()` views owned text as borrowed text and `.into()` converts it into Slint's text type.
    // Why:      The window's properties take that type.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // picker.target = content.shownTarget;
    // ```
    picker.set_target(content.shown_target.as_str().into());
    picker.set_message(content.message.as_str().into());
    // What:     `.iter()` walks the rows without taking them, `.map(|choice| ...)` turns each into its text (the
    //           `|choice| ...` form is an arrow function), `SharedString::from` converts it, and
    //           `VecModel::from_iter` collects them into the list the markup repeats over.
    // Why:      The window shows only the texts; the program keeps the actions, by row number.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // picker.choices = content.choices.map((choice) => choice.label);
    // ```
    let labels = VecModel::from_iter(content.choices.iter().map(|choice| {
        return SharedString::from(choice.label.as_str());
    }));
    // `ModelRc::new(labels)` wraps the list in the shared handle the property takes.
    picker.set_choices(ModelRc::new(labels));
    return Ok(picker);
}

/// What:
///     The message for a row that could not be opened.
///     `&str` is borrowed text.
/// Why:
///     The picker shows the same words whether it started the browser itself or its client did.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export const couldNotOpen = (label: string, reason: string) => `Could not open ${label}. ${reason}`;
/// ```
pub fn could_not_open(
    label: &str,
    reason: &str,
) -> SharedString {
    // `format!` builds the text from the two parts; `&` lends it on.
    return shown_message(&format!("Could not open {label}. {reason}"));
}

/// What:
///     A message for a window that is already made,
///     with the fonts it needs in place.
/// Why:
///     A reason can be in another language than anything the window shows yet.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export async function shownMessage(message: string): Promise<string>
/// ```
pub fn shown_message(message: &str) -> SharedString {
    fonts_of_picker_windows::make_ready_to_draw(&[message]);
    // `.into()` converts it into Slint's text type.
    return message.into();
}

/// The tests of this file stand beside it.
#[cfg(test)]
#[path = "picker_window_tests.rs"]
mod picker_window_tests;
