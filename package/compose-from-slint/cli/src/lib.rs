//! Writes Jetpack Compose Kotlin from a `.slint` window read with Slint's own compiler.
//!
//! The library is `package/compose-from-slint/cli`'s whole behaviour;
//! `src/main.rs` only reads the
//! command line and calls [`window_to_kotlin`].
//! A caller that the generator does not know,
//! an element
//! kind,
//! property,
//! function or expression it cannot write stops with the file and line in the `.slint`
//! file,
//! never with a skipped piece.
//!
//! What:
//! `pub mod` declares the four sibling modules this crate is split into.
//! Why:
//! each module holds one stage of the work (reading,
//! refusing,
//! writing in pieces,
//! support files),
//! so a reader opens the stage they need instead of one long file.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! export * as reading from './reading_a_slint_file';
//! export * as checking from './checking_what_can_be_written';
//! export * as writing from './writing_kotlin';
//! export * as support from './support_files';
//! ```
// `pub mod` makes the module reachable from the crate root and from tests (tests/ imports the library).
pub mod checking_what_can_be_written;
// The stage that turns the compiler's low-level form into Kotlin source text.
pub mod writing_kotlin;
// The stage that reads a `.slint` file with Slint's compiler and turns errors into file and line text.
pub mod reading_a_slint_file;
// The Kotlin support files copied into every output, embedded at build time.
pub mod support_files;

// What: `pub const GENERATED_FILE_LICENSE_TEXT` is the licence notice every generated Kotlin file carries.
// Why: D213 chose the GPL with an exception for what the generator writes; a generated file must say so
// wherever it travels, because an output file has no package README beside it.
//
// In TS you'd write (pseudocode):
// ```ts
// export const GENERATED_FILE_LICENSE_TEXT = `...`;
// ```
pub const GENERATED_FILE_LICENSE_TEXT: &str = "\
// compose-from-slint writes this file. Do not edit it; edit the .slint file it came from.
//
// This work is free software: you can redistribute it and/or modify it under the terms of the GNU
// General Public License as published by the Free Software Foundation, either version 3 of the
// License, or (at your option) any later version.
//
// This work is distributed in the hope that it will be useful, but WITHOUT ANY WARRANTY; without even
// the implied warranty of MERCHANTABILITY or FITNESS FOR A PARTICULAR PURPOSE. See the GNU General
// Public License for more details.
//
// You should have received a copy of the GNU General Public License along with this work. If not,
// see <https://www.gnu.org/licenses/>.
//
// As an additional permission under section 7 of the GNU General Public License version 3, you may
// convey a work that contains output of compose-from-slint, including the support files it copies
// into that output, changed or unchanged, under terms of your choice, so long as that work is not
// itself a program that generates screens from those support files.
";

// What: `pub struct GeneratorOptions` carries every value the command line gives the generator.
// Why: the plan names all of them as options (no environment variable steers the generator), so one
// record keeps them together and tests can build the same record the command line builds.
//
// In TS you'd write (pseudocode):
// ```ts
// type GeneratorOptions = {
//   slintFile: string;
//   component: string;
//   kotlinPackage: string;
//   outputFolder: string;
//   styleFolder?: string;
//   appDrawnComponents: string[];
// };
// ```
#[derive(Debug, Clone)]
pub struct GeneratorOptions {
    // The `.slint` file to read, given by the person on the command line.
    pub slint_file: std::path::PathBuf,
    // The window (component) inside that file to write; `*` writes every exported component.
    pub component: String,
    // The Kotlin `package` line of the generated window file.
    pub kotlin_package: String,
    // The folder that receives the window file and a `support/` folder of support files.
    pub output_folder: std::path::PathBuf,
    // The folder holding the Material 3 `.slint` parts, when the app supplies them.
    pub style_folder: Option<std::path::PathBuf>,
    // Components the app draws with its own Compose part instead of the generated one.
    pub app_drawn_components: Vec<String>,
}

// What: `pub fn window_to_kotlin(options: &GeneratorOptions) -> Result<Vec<(String, String)>, String>`
// runs the whole pipeline and returns each output file as `(relative path, text)`, or the joined refusal
// text in `Err`.
// Why: the command line writes the pairs to the output folder and the tests inspect the same text; a
// refusal is a `String` naming `file:line` so both show the person where the `.slint` file stops.
//
// In TS you'd write (pseudocode):
// ```ts
// function windowToKotlin(options: GeneratorOptions): [string, string][] {
//   const unit = readSlintFile(options);
//   return writeKotlinFiles(unit, options);
// }
// ```
pub fn window_to_kotlin(options: &GeneratorOptions) -> Result<Vec<(String, String)>, String> {
    // What: `let unit = ...?;` reads and compiles the file; `?` returns the joined refusal text on error.
    // Why: a `.slint` file the compiler itself refuses must stop here with the same file:line shape.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const unit = readSlintFile(options); // throws joined refusal text
    // ```
    let unit = reading_a_slint_file::read(options)?;
    // What: the strict check already ran inside `read`, before the compiler lowered layouts and spans;
    // the writer now only meets what it can write, or returns the place it could not.
    // Why: what the generator cannot write has stopped the run by now, naming the line.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return writeKotlinFiles(unit, options);
    // ```
    writing_kotlin::write(&unit, options)
}
