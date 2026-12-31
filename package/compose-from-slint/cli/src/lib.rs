//! Writes Jetpack Compose Kotlin from a `.slint` window read with Slint's own compiler.
//!
//! The library is `package/compose-from-slint/cli`'s whole behaviour;
//! `src/main.rs` only reads the command line and calls [`window_to_kotlin`].
//! A caller that the generator does not know,
//! an element kind,
//! property,
//! function or expression it cannot write stops with the file and line in the `.slint` file,
//! never with a skipped piece.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! export * as reading from './reading_a_slint_file';
//! export * as checking from './checking_what_can_be_written';
//! export * as selection from './selection';
//! export * as writing from './writing_kotlin';
//! export * as support from './support_files';
//! ```

// What: `pub mod checking_what_can_be_written;` declares the stage that refuses unsupported shapes.
// Why: every gap stops with the written file and line before the writer runs.
//
// In TS you'd write (pseudocode):
// ```ts
// export * as checking from './checking_what_can_be_written';
// ```
pub mod checking_what_can_be_written;

// What: `mod checking_expressions;` declares the sibling module that checks binding expressions.
// Why: expression shapes live in one small file beside the element and property checks.
//
// In TS you'd write (pseudocode):
// ```ts
// // import './checking_expressions';
// ```
mod checking_expressions;

// What: `pub mod writing_kotlin;` declares the stage that turns the early document into Kotlin text.
// Why: one component becomes one state class and one composable.
//
// In TS you'd write (pseudocode):
// ```ts
// export * as writing from './writing_kotlin';
// ```
pub mod writing_kotlin;

// What: `pub mod reading_a_slint_file;` declares the stage that reads a `.slint` file with Slint's compiler.
// Why: the raw loader keeps written names, component boundaries and source locations.
//
// In TS you'd write (pseudocode):
// ```ts
// export * as reading from './reading_a_slint_file';
// ```
pub mod reading_a_slint_file;

// What: `pub mod selection;` declares the stage that chooses the components and globals one run writes.
// Why: the checker and writer both walk the same reachable set.
//
// In TS you'd write (pseudocode):
// ```ts
// export * as selection from './selection';
// ```
pub mod selection;

// What: `pub mod support_files;` declares the stage that embeds the Kotlin support files.
// Why: support files are copied into every output and carry the same package and licence.
//
// In TS you'd write (pseudocode):
// ```ts
// export * as support from './support_files';
// ```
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

// What: `pub fn window_to_kotlin(options)` runs the whole pipeline and returns each output file as
// `(relative path, text)`, or the joined refusal text in `Err`.
// Why: the command line writes the pairs to the output folder and the tests inspect the same text.
//
// In TS you'd write (pseudocode):
// ```ts
// function windowToKotlin(options: GeneratorOptions): [string, string][] {
//   const file = readSlintFile(options);
//   const components = select(file, options);
//   checkComponents(components);
//   return writeKotlin(components, options);
// }
// ```
pub fn window_to_kotlin(options: &GeneratorOptions) -> Result<Vec<(String, String)>, String> {
    // What: `let file = ...?;` reads and compiles the root `.slint` file into the raw loader.
    // Why: a file the compiler itself refuses stops here with its file:line:column diagnostics.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const file = readSlintFile(options); // throws joined refusal text
    // ```
    let file = reading_a_slint_file::read(options)?;
    // What: `select` chooses the requested roots and every component and global they reach.
    // Why: one output file holds exactly the composables and objects those components need.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const components = select(file, options); // throws missing component text
    // ```
    let components = selection::select(&file, options)?;
    // What: `check_components` refuses every unsupported element, property or expression with file and line.
    // Why: nothing unwritable reaches the writer and gets dropped silently.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // checkComponents(components); // throws joined refusal text
    // ```
    checking_what_can_be_written::check_components(&components)?;
    // What: the writer emits one file plus support files for the selected components.
    // Why: the command line saves each pair into the output folder.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return writeKotlin(components, options);
    // ```
    return writing_kotlin::write(&components, options);
}
