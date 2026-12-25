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
/// A shared pointer that can be sent between threads.
/// What:
///     `Arc` counts how many owners a value has and frees it after the last.
///     Its sibling `Rc` cannot cross threads.
/// Why:
///     The server shares its last complete list with each window without copying it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Shared by reference: every holder sees the same array.
/// ```
use std::sync::Arc;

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
    ///     `Arc<Vec<Choice>>` is a list shared between threads.
    /// Why:
    ///     A link shows the server's last complete list without copying it.
    pub choices: Arc<Vec<Choice>>,
    /// The line of explanation under the rows;
    /// empty when there is nothing to explain.
    pub message: String,
}

/// What:
///     What the command line asks a window to show,
///     apart from the rows and the missing-browser sentence.
///     `enum` declares a value that is one of its variants.
/// Why:
///     The server reads the command line and asks the disk on the connection's own thread,
///     and hands this finished reading to the event loop's thread.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Reading =
///   | { kind: 'message'; message: string }
///   | { kind: 'target'; shownTarget: string; address: string };
/// ```
pub enum Reading {
    /// The arguments name nothing the window can open;
    /// the text says what to do.
    Message(String),
    /// The arguments name something to open;
    /// the window shows the path and a browser is given the address.
    Target {
        /// The link or path as the window prints it.
        /// What:
        ///     `String` is owned UTF-8 text,
        ///     the sibling of the borrowed `&str`.
        shown_target: String,
        /// The address a browser is given.
        address: String,
    },
}

/// What:
///     Reads the command line of one request,
///     asking the disk whether a local path is a file.
///     `&[OsString]` lends the list;
///     `&Path` lends the folder a relative path is read against.
/// Why:
///     The caller chooses the thread that asks the disk;
///     a web link asks it nothing.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export function read(args: readonly string[], currentFolder: string): Reading;
/// ```
pub fn read(
    arguments: &[OsString],
    current_folder: &Path,
) -> Reading {
    // What:     `match arguments { [] => ..., [input] => ..., _ => ... }` branches on how many entries the list has:
    //           none, exactly one (named `input`) or anything else.
    // Why:      The picker takes exactly one.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (args.length === 0) return { kind: 'message', message: '...' };
    // ```
    return match arguments {
        // `.to_owned()` copies the fixed text into owned text the reading keeps.
        [] => Reading::Message("Open a link or HTML file to choose a browser.".to_owned()),
        [input] => {
            // What:     `match` on the `Result` ("success or error"): `Ok(resolved)` with the argument's kind,
            //           `Err(error)` with the reason it was refused.
            // Why:      A refused input shows its reason in the window.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // try { const resolved = resolve(input, currentFolder); } catch (error) { return { kind: 'message', message: String(error) }; }
            // ```
            match target::resolve(input, current_folder) {
                Ok(resolved) => {
                    // What:     `match` on the result of the file check: the target, or why it was refused.
                    // Why:      A missing file shows the same sentence as before.
                    //
                    // In TS you'd write (pseudocode):
                    // ```ts
                    // try { const incoming = openable(resolved); return { kind: 'target', shownTarget: incoming.display, address: incoming.uri }; }
                    // catch (error) { return { kind: 'message', message: String(error) }; }
                    // ```
                    match target::openable(resolved) {
                        // `Ok(incoming)` is the success case with the checked target.
                        Ok(incoming) => {
                            // What:     `Reading::Target { ... }` constructs the target case with the shown path and the
                            //           address.
                            // Why:      The window needs the one and the browser the other.
                            //
                            // In TS you'd write (pseudocode):
                            // ```ts
                            // return { kind: 'target', shownTarget: incoming.display, address: incoming.uri };
                            // ```
                            return Reading::Target {
                                shown_target: incoming.display,
                                address: incoming.uri,
                            };
                        }
                        // `.to_string()` writes the error's own words into text.
                        Err(error) => Reading::Message(error.to_string()),
                    }
                }
                // `.to_string()` writes the error's own words into text.
                Err(error) => Reading::Message(error.to_string()),
            }
        }
        _ => Reading::Message("Open one link or local file per request.".to_owned()),
    };
}

/// What:
///     The content of a window for a reading already made,
///     with the rows to show.
/// Why:
///     The server hands the reading it made on the connection's thread to the event loop,
///     which adds the browser list kept in memory.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export function contentFromReading(reading: Reading, choices: Choice[]): Content;
/// ```
pub fn content_from_reading(
    reading: Reading,
    choices: Arc<Vec<Choice>>,
) -> Content {
    // What:     `match` on the reading picks the message or the target case.
    // Why:      Only a target gets rows and the missing-browser sentence.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (reading.kind === 'message') return { shownTarget: '', address: '', choices: [], message: reading.message };
    // ```
    return match reading {
        // What:     `Reading::Message(message)` takes the owned message out of the reading.
        // Why:      The window shows it without rows.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return { shownTarget: '', address: '', choices: [], message };
        // ```
        Reading::Message(message) => Content {
            shown_target: String::new(),
            address: String::new(),
            choices: Arc::new(Vec::new()),
            message,
        },
        // What:     `Reading::Target { shown_target, address }` takes the two texts out of the target case.
        // Why:      They become the window's shown path and the browser's address.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const { shownTarget, address } = reading;
        // ```
        Reading::Target {
            shown_target,
            address,
        } => {
            // What:     `let mut content` builds the record; `String::new()` is empty text.
            // Why:      The message is filled only when no browser is registered.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const content = { shownTarget, address, choices, message: '' };
            // ```
            let mut content = Content {
                shown_target,
                address,
                choices,
                message: String::new(),
            };
            if content.choices.is_empty() {
                content.message = "No browsers are registered on this desktop.".to_owned();
            }
            // What:     `content` as the tail expression returns the filled record.
            // Why:      The caller makes the window from it.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // return content;
            // ```
            content
        }
    };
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
    return content_with_choices(arguments, current_folder, &mut || {
        return Arc::new(browser_discovery::find_choices());
    });
}

/// What:
///     The content of a window for one request,
///     using rows another code path already read.
///     It asks the disk where it is called.
/// Why:
///     Tests and callers that already hold a list can show the same content without discovering it again.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export function contentForWithChoices(args: readonly string[], currentFolder: string, choices: readonly Choice[]): Content;
/// ```
pub fn content_for_with_choices(
    arguments: &[OsString],
    current_folder: &Path,
    choices: Arc<Vec<Choice>>,
) -> Content {
    return content_with_choices(arguments, current_folder, &mut || return Arc::clone(&choices));
}

/// What:
///     The shared body of `content_for` and `content_for_with_choices`.
/// Why:
///     Both read the address the same way and differ only in where the rows come from.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function contentWithChoices(args: readonly string[], currentFolder: string, choices: () => Choice[]): Content;
/// ```
fn content_with_choices(
    arguments: &[OsString],
    current_folder: &Path,
    choices: &mut dyn FnMut() -> Arc<Vec<Choice>>,
) -> Content {
    // What:     `read` resolves the arguments and asks the disk for a local path.
    // Why:      The result says whether there is a target at all, so rows are discovered only then.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const reading = read(arguments, currentFolder);
    // ```
    let reading = read(arguments, current_folder);
    // What:     `match &reading` looks at the reading without moving it; only the target case calls `choices()`.
    // Why:      A refused input never reads the desktop's browsers.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const rows = reading.kind === 'target' ? choices() : [];
    // ```
    let rows = match &reading {
        Reading::Message(_) => Arc::new(Vec::new()),
        Reading::Target { .. } => choices(),
    };
    return content_from_reading(reading, rows);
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
    // `?` returns the failure at once.
    let picker = Picker::new()?;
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
    // `format!` builds the text from the two parts.
    return format!("Could not open {label}. {reason}").into();
}

/// The tests of this file stand beside it.
#[cfg(test)]
#[path = "picker_window_tests.rs"]
mod picker_window_tests;
