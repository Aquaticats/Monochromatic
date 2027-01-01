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

/// What:
/// `pub mod checking_what_can_be_written;` declares the stage that refuses unsupported shapes.
/// Why:
/// every gap stops with the written file and line before the writer runs.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export * as checking from './checking_what_can_be_written';
/// ```
pub mod checking_what_can_be_written;

/// What:
/// `mod checking_two_way_bindings;` declares the check for unsupported `<=>` targets.
/// Why:
/// the element checker sends each written two-way binding to it before its expression is judged.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // import './checking_two_way_bindings';
/// ```
mod checking_two_way_bindings;

/// What:
/// `mod children_slots;` declares the default-slot lookup and named-slot refusals.
/// Why:
/// the checker and writer share one slot shape for `@children` and implicit builtin-root children.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // import './children_slots';
/// ```
mod children_slots;

/// What:
/// `mod checking_expressions;` declares the sibling module that checks binding expressions.
/// Why:
/// expression shapes live in one small file beside the element and property checks.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // import './checking_expressions';
/// ```
mod checking_expressions;

/// What:
/// `mod image_source_size;` declares the sibling module that reads a picture file's natural size.
/// Why:
/// the checker and the writer both ask how large a picture is before drawing it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // import './image_source_size';
/// ```
mod image_source_size;

/// What:
/// `pub mod writing_kotlin;` declares the stage that turns the early document into Kotlin text.
/// Why:
/// one component becomes one state class and one composable.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export * as writing from './writing_kotlin';
/// ```
pub mod writing_kotlin;

/// What:
/// `pub mod reading_a_slint_file;` declares the stage that reads a `.slint` file with Slint's compiler.
/// Why:
/// the raw loader keeps written names,
/// component boundaries and source locations.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export * as reading from './reading_a_slint_file';
/// ```
pub mod reading_a_slint_file;

/// What:
/// `pub mod selection;` declares the stage that chooses the components and globals one run writes.
/// Why:
/// the checker and writer both walk the same reachable set.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export * as selection from './selection';
/// ```
pub mod selection;

/// What:
/// `pub mod support_files;` declares the stage that embeds the Kotlin support files.
/// Why:
/// support files are copied into every output and carry the same package and licence.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export * as support from './support_files';
/// ```
pub mod support_files;

/// What:
/// `pub const GENERATED_FILE_LICENSE_TEXT` is the licence notice every generated Kotlin file carries.
/// Why:
/// D213 chose the GPL with an exception for what the generator writes;
/// a generated file must say so
/// wherever it travels,
/// because an output file has no package README beside it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export const GENERATED_FILE_LICENSE_TEXT = `...`;
/// ```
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

/// What:
/// `pub struct GeneratorOptions` carries every value the command line gives the generator.
/// Why:
/// the plan names all of them as options (no environment variable steers the generator),
/// so one
/// record keeps them together and tests can build the same record the command line builds.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type GeneratorOptions = {
///   slintFile: string;
///   components: string[];
///   kotlinPackage: string;
///   outputFolder: string;
///   styleFolder?: string;
///   appDrawnComponents: string[];
/// };
/// ```
#[derive(Debug, Clone)]
pub struct GeneratorOptions {
    /// The `.slint` file to read,
    /// given by the person on the command line.
    pub slint_file: std::path::PathBuf,
    /// The windows (components) inside that file to write;
    /// `*` adds every exported component.
    pub components: Vec<String>,
    /// The Kotlin `package` line of the generated window file.
    pub kotlin_package: String,
    /// The folder that receives the window file and a `support/` folder of support files.
    pub output_folder: std::path::PathBuf,
    /// The folder holding the Material 3 `.slint` parts,
    /// when the app supplies them.
    pub style_folder: Option<std::path::PathBuf>,
    /// Components the app draws with its own Compose part instead of the generated one.
    pub app_drawn_components: Vec<String>,
}

/// What:
/// `pub fn window_to_kotlin(options)` runs the whole pipeline and returns each output file as
/// `(relative path, text)`,
/// or the joined refusal text in `Err`.
/// Why:
/// the command line writes the pairs to the output folder and the tests inspect the same text.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function windowToKotlin(options: GeneratorOptions): [string, string][] {
///   const file = readSlintFile(options);
///   const components = select(file, options);
///   checkComponents(components);
///   return writeKotlin(components, options);
/// }
/// ```
pub fn window_to_kotlin(options: &GeneratorOptions) -> Result<Vec<(String, String)>, String> {
    // What: `let file = ...?;` reads and compiles the root `.slint` file into the raw loader.
    // Why: a file the compiler itself refuses stops here with its file:line:column diagnostics.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const file = readSlintFile(options); // throws joined refusal text
    // ```
    let profiling = std::env::var_os("COMPOSE_FROM_SLINT_PROFILE").is_some();
    let phase_started = std::time::Instant::now();
    let file = reading_a_slint_file::read(options)?;
    if profiling {
        eprintln!("PROFILE read {:?}", phase_started.elapsed());
    }
    let phase_started = std::time::Instant::now();
    // What: `select` chooses the requested roots and every component and global they reach.
    // Why: one output file holds exactly the composables and objects those components need.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const components = select(file, options); // throws missing component text
    // ```
    let components = selection::select(&file, options)?;
    if profiling {
        eprintln!("PROFILE select {:?} components {}", phase_started.elapsed(), components.len());
    }
    let phase_started = std::time::Instant::now();
    // What: `app_drawn_ids` names the components whose bodies the app draws itself.
    // Why: the checker and writer leave those unwritten bodies alone.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const appDrawnIds = new Set(options.appDrawnComponents);
    // ```
    let app_drawn_ids: std::collections::BTreeSet<String> =
        options.app_drawn_components.iter().cloned().collect();
    // What: `check_components_with_app_drawn` refuses every unsupported element, property or expression with file and line.
    // Why: nothing unwritable reaches the writer and gets dropped silently.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // checkComponentsWithAppDrawn(components, appDrawnIds); // throws joined refusal text
    // ```
    checking_what_can_be_written::check_components_with_app_drawn(&components, &app_drawn_ids)?;
    if profiling {
        eprintln!("PROFILE check {:?}", phase_started.elapsed());
    }
    let phase_started = std::time::Instant::now();
    // What: the writer emits one file plus support files for the selected components.
    // Why: the command line saves each pair into the output folder.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return writeKotlin(components, options);
    // ```
    let result = writing_kotlin::write(&components, options);
    if profiling {
        eprintln!("PROFILE write {:?}", phase_started.elapsed());
    }
    return result;
}

/// What:
/// `pub fn list_what_is_missing(options)` returns every refusal for the selected components,
/// each naming its file,
/// line and kind,
/// once per place and with nothing written.
/// Why:
/// the count of what each screen still needs asks one run for every gap instead of stopping at the first.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function listWhatIsMissing(options: GeneratorOptions): string[] {
///   const file = readSlintFile(options);
///   const components = select(file, options);
///   const refusals = [...collectRefusals(components), ...tryWriteKotlin(components, options)];
///   return dedupeByPlaceAndKind(refusals);
/// }
/// ```
pub fn list_what_is_missing(options: &GeneratorOptions) -> Result<Vec<String>, String> {
    // What: `let file = ...?;` reads the root `.slint` file and its imports into the early document.
    // Why: the checker and writer read the same resolved document as normal generation.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const file = readSlintFile(options);
    // ```
    let file = reading_a_slint_file::read(options)?;
    // What: `let components = ...?;` chooses the requested components and everything they reach.
    // Why: the list covers the same components the generator would write.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const components = select(file, options);
    // ```
    let components = selection::select(&file, options)?;
    // What: `let mut refusals = ...` collects every checker refusal first.
    // Why: the checker finds element, property, animation, state and expression gaps at their lines.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const refusals = collectRefusals(components);
    // ```
    let app_drawn_ids: std::collections::BTreeSet<String> =
        options.app_drawn_components.iter().cloned().collect();
    let mut refusals: Vec<String> =
        checking_what_can_be_written::collect_refusals(&components, &app_drawn_ids);
    // What: `match writing_kotlin::write(...)` also runs the writer to collect the gaps only it sees.
    // Why: user function calls, function declarations, types and some expression shapes are refused there.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // try { writeKotlin(components, options); } catch (e) { refusals.push(...String(e).split('\n')); }
    // ```
    match writing_kotlin::write(&components, options) {
        // `Ok(_files)` means the writer found no further gap.
        Ok(_files) => {}
        // `Err(writer_refusals)` carries the writer's joined refusal lines.
        Err(writer_refusals) => {
            // Add each writer refusal line to the checker's list.
            for line in writer_refusals.lines() {
                refusals.push(line.to_string());
            }
        }
    }
    // What: `seen_keys` remembers the place and kind of each refusal already kept.
    // Why: shared and inherited components are walked for several selected screens, and both stages may name one gap.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const seen = new Set<string>();
    // ```
    let mut seen_keys: Vec<String> = Vec::new();
    // What: `unique_refusals` holds one refusal line per place and kind in first-seen order.
    // Why: the listing names every missing piece once for each place.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const unique: string[] = [];
    // ```
    let mut unique_refusals: Vec<String> = Vec::new();
    // Walk each refusal in the order the two stages found it.
    for refusal in refusals {
        // Build the dedupe key from its location and kind.
        let key = refusal_place_and_kind(&refusal);
        // Skip a place and kind already listed.
        if seen_keys.contains(&key) {
            continue;
        }
        // Remember the key and keep the refusal line.
        seen_keys.push(key);
        unique_refusals.push(refusal);
    }
    // What: `Ok(unique_refusals)` hands back the deduplicated refusal lines.
    // Why: the command line prints them to standard output without writing files.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return unique;
    // ```
    return Ok(unique_refusals);
}

/// What:
/// `fn refusal_place_and_kind(refusal)` builds a dedupe key of the refusal's `file:line` and missing kind.
/// Why:
/// one element,
/// property,
/// function,
/// type or expression at one place is one missing piece even when two walks find it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function refusalPlaceAndKind(refusal: string): string {
///   const [location, message] = splitLocation(refusal);
///   return `${location}: ${kindOf(message)}`;
/// }
/// ```
fn refusal_place_and_kind(refusal: &str) -> String {
    // What: `(location, message)` splits `file:line: message` at its first `: ` separator.
    // Why: the location alone does not tell two different gaps on one line apart.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const [location, message] = refusal.split(': ', 2);
    // ```
    let (location, message) = match refusal.split_once(": ") {
        // A refusal with a message keeps both parts.
        Some((refusal_location, refusal_message)) => (refusal_location, refusal_message),
        // A line without a separator is its own location and has no kind text.
        None => (refusal, ""),
    };
    // What: `first_backticked` takes the name between the first pair of backticks.
    // Why: checker and writer word the same missing name differently but both put it in backticks.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const firstBackticked = message.split('`')[1] ?? '';
    // ```
    let first_backticked = message.split('`').nth(1).unwrap_or("");
    // What: `kind` is the missing piece's kind and name, or the whole message when it names no name.
    // Why: two stages naming the same piece at the same line must collapse to one key.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const kind = message.includes('property `') ? `property:${name}` : ...;
    // ```
    let kind = if message.contains("property `") {
        format!("property:{first_backticked}")
    } else if message.contains("function `")
        || message.contains("builtin function `")
        || (message.starts_with('`') && message.contains("needs "))
    {
        format!("function:{first_backticked}")
    } else if message.starts_with('`') && message.contains("can't be written") {
        format!("element:{first_backticked}")
    } else if message.contains("type `") {
        format!("type:{first_backticked}")
    } else if message.contains("cast to `") {
        format!("cast:{first_backticked}")
    } else if message.contains("expression `") {
        format!("expression:{first_backticked}")
    } else if message.contains("animation on `") {
        format!("animation:{first_backticked}")
    } else if message.contains("two-way binding on `") {
        format!("two-way:{first_backticked}")
    } else {
        message.to_string()
    };
    // What: `format!("{location}: {kind}")` is the refusal's dedupe key.
    // Why: the same place and kind keep only the first refusal line.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return `${location}: ${kind}`;
    // ```
    return format!("{location}: {kind}");
}
