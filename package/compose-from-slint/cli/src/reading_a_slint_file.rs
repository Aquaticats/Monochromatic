//! Reads a `.slint` file with Slint's compiler and returns the low-level form the writer walks.
//!
//! What:
//! the module turns a path and the generator's options into `i_slint_compiler::llr::CompilationUnit`,
//! or into one refusal text naming the file and line of each compiler error.
//! Why:
//! `i-slint-compiler` is the only reader of `.slint`,
//! and its configuration decides what the later
//! stages see (style,
//! include folders,
//! debug locations),
//! so it lives in one place.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! export function read(options: GeneratorOptions): CompilationUnit
//! ```

// What: `use i_slint_compiler as slint_compiler;` imports Slint's compiler crate under a short local name.
// Why: the crate is used as a library; every item below comes from this one namespace.
//
// In TS you'd write (pseudocode):
// ```ts
// import * as slintCompiler from 'i-slint-compiler';
// ```
use i_slint_compiler as slint_compiler;

// What: `use crate::GeneratorOptions;` imports the record the command line filled in.
// Why: reading needs the file path, the component choice and the Material 3 folder from it.
//
// In TS you'd write (pseudocode):
// ```ts
// import type { GeneratorOptions } from './lib';
// ```
use crate::GeneratorOptions;

// What: `slint_compiler::CompilerConfiguration` holds every switch the compiler takes; one record is
// built here and never changed later.
// Why: keeping the switches in one function makes it visible what the generator asks the compiler for
// (low-level output, accessibility, debug locations, the style).
//
// In TS you'd write (pseudocode):
// ```ts
// const config = new CompilerConfiguration('Llr');
// ```
use slint_compiler::CompilerConfiguration;

// What: `slint_compiler::source_path::SourcePath` names the file the compiler reads, as a path it can
// print in diagnostics.
// Why: the compiler resolves imports and diagnostics relative to this value.
//
// In TS you'd write (pseudocode):
// ```ts
// const source = new SourcePath(filePath);
// ```
use slint_compiler::source_path::SourcePath;

// What: `slint_compiler::diagnostics::DiagnosticLevel` is the severity of one compiler message.
// Why: only errors stop the generator; warnings stay silent so the output is the files the caller asked for.
//
// In TS you'd write (pseudocode):
// ```ts
// type DiagnosticLevel = 'error' | 'warning' | 'note' | 'info';
// ```
use slint_compiler::diagnostics::DiagnosticLevel;

// What: `slint_compiler::llr::CompilationUnit` is the compiler's last form: items, sub-components,
// globals, bindings and expressions already resolved and lowered.
// Why: the writer walks this form directly; it is public API the crate keeps for its own code generators.
//
// In TS you'd write (pseudocode):
// ```ts
// type CompilationUnit = { subComponents: SubComponent[]; globals: Global[]; publicComponents: PublicComponent[] };
// ```
use slint_compiler::llr::CompilationUnit;

// What: `pub fn read(options: &GeneratorOptions) -> Result<CompilationUnit, String>` reads the `.slint`
// file named in `options`, compiles it with the style and include folders the options select, and
// returns the unit or the joined compiler errors, each ending in `file:line:column`.
// Why: the command line and the tests share this one entry point, and the compile diagnostics already
// carry the file and line a refusal must show.
//
// In TS you'd write (pseudocode):
// ```ts
// export function read(options: GeneratorOptions): CompilationUnit {
//   // ... throws joined "file:line:col: message" text on compiler errors
// }
// ```
pub fn read(options: &GeneratorOptions) -> Result<CompilationUnit, String> {
    // What: `let mut configuration = ...` is the compiler's switch board for this run.
    // Why: output format `Llr` is the last form the writer walks; `accessibility` keeps the IFC's
    // accessible roles and names that a screen reader needs; `debug_info` records each element's
    // source location so a refusal names a line.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const configuration = new CompilerConfiguration({
    //   format: 'Llr',
    //   accessibility: true,
    //   debugInfo: true,
    //   inlineAllElements: false,
    // });
    // ```
    let mut configuration =
        CompilerConfiguration::new(slint_compiler::generator::OutputFormat::Llr);
    // What: `configuration.style = Some(...)` names Slint's widget style; Material 3 when a style folder
    // is given, else Slint's `fluent` default.
    // Why: the plan says a default color comes from Material 3 and never from Slint's own default, so the
    // app's Material 3 parts are selected whenever the caller supplies them.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // configuration.style = options.styleFolder ? 'material3' : 'fluent';
    // ```
    configuration.style = Some(match &options.style_folder {
        // Some(...) wraps the present case; see `dum-dum-non-ts`.
        Some(_) => "material3".to_string(),
        None => "fluent".to_string(),
    });
    // What: when the options carry a Material 3 folder, it and its `material3` subfolder join the
    // compiler's include paths.
    // Why: the `.slint` files import `std-widgets.slint` and `material3` files by bare name, and the
    // compiler finds them only in these two folders.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (options.styleFolder) {
    //   configuration.includePaths.push(path.join(options.styleFolder, 'material3'));
    //   configuration.includePaths.push(options.styleFolder);
    // }
    // ```
    if let Some(folder) = &options.style_folder {
        // What: `.join("material3")` builds the subfolder path; `clone()` duplicates the `PathBuf` we own.
        // Why: the compiler keeps its own copy of every include path, so the option's path is cloned.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // configuration.includePaths.push(path.join(folder, 'material3'));
        // ```
        configuration.include_paths.push(folder.join("material3"));
        // The style folder itself holds the shared `.slint` files the parts import.
        configuration.include_paths.push(folder.clone());
    }
    // What: `inline_all_elements = false` keeps user components as sub-components instead of copying
    // every element into its parent.
    // Why: one composable per user component is what the plan asks; inlining would flatten them.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // configuration.inlineAllElements = false;
    // ```
    configuration.inline_all_elements = false;
    // What: `debug_info = true` makes the low-level form carry each item's source location.
    // Why: a refusal must name the file and line of the element or binding it stops at.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // configuration.debugInfo = true;
    // ```
    configuration.debug_info = true;
    // What: `accessibility = true` runs the pass that records roles, names, values and actions of every
    // element into `accessible_prop`.
    // Why: what a screen reader hears comes out of the same `.slint` file (D211, plan).
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // configuration.accessibility = true;
    // ```
    configuration.accessibility = true;
    // What: `experimental_features` enables the `internal-types` list, which the player's `.slint` files
    // need (`Palette`, `ColorScheme` and the accent color through `SlintInternal`).
    // Why: the shared screen files use those names, and the trial needed the same switch.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // configuration.experimentalFeatures = parseList('internal-types');
    // ```
    configuration.experimental_features =
        slint_compiler::ExperimentalFeatures::parse_list("internal-types").0;
    // What: a named component narrows generation to that window; `*` keeps every exported component.
    // Why: the plan's "window in it" option selects one component, while tests and previews may want all.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (options.component !== '*') configuration.componentsToGenerate = { named: options.component };
    // ```
    if options.component != "*" {
        configuration.components_to_generate =
            slint_compiler::ComponentSelection::Named(options.component.clone().into());
    }
    // What: `read_to_string(&options.slint_file)` reads the whole `.slint` file into memory; `?` returns
    // the operating system's message when it cannot be read.
    // Why: `load_root_file` takes the file's text beside its path.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const text = fs.readFileSync(options.slintFile, 'utf8');
    // ```
    let text = std::fs::read_to_string(&options.slint_file)
        .map_err(|error| format!("{}: {error}", options.slint_file.display()))?;
    // What: `SourcePath::new(path.to_str()...)` builds the compiler's path value from the option's path.
    // Why: paths are always valid UTF-8 here because the command line gave them as text.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const source = new SourcePath(options.slintFile);
    // ```
    let source = SourcePath::new(
        options
            .slint_file
            .to_str()
            .ok_or_else(|| format!("{}: path is not UTF-8", options.slint_file.display()))?,
    );
    // What: `spin_on::spin_on(...)` blocks until the compiler's async file reader finishes and returns
    // `(BuildDiagnostics, TypeLoader)`; the compiler reads the root file and its imports inside.
    // Why: the reading function is async, and the generator is a plain synchronous program.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const [diagnostics, loader] = await loadRootFile(source, text, {}, configuration);
    // ```
    let (diagnostics, loader) = spin_on::spin_on(slint_compiler::load_root_file(
        &source,
        text,
        Default::default(),
        configuration,
    ));
    // What: when the diagnostics hold errors, join each error's `file:line:column: message` and return.
    // Why: a `.slint` file the compiler itself refuses stops the run with the same file-and-line shape
    // the generator's own refusals use, so a person always learns where to look.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (diagnostics.hasErrors()) {
    //   throw diagnostics.filter(isError).map(d => `${d.sourceFile}:${d.line}:${d.col}: ${d.message}`).join('\n');
    // }
    // ```
    if diagnostics.has_errors() {
        // What: `Vec<String>` holds one text line per compiler error, in the order the compiler emitted them.
        // Why: joining them gives one refusal text that shows every error at once.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const lines: string[] = [];
        // ```
        let mut lines = Vec::new();
        // `for diagnostic in diagnostics.iter()` walks every message; only `Error` stops the run.
        for diagnostic in diagnostics.iter() {
            // What: `diagnostic.level() == DiagnosticLevel::Error` selects the messages that stop the run.
            // Why: warnings and notes are not refusals; printing them would change the command's output shape.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // if (diagnostic.level !== 'error') continue;
            // ```
            if diagnostic.level() != DiagnosticLevel::Error {
                // `continue` moves to the next diagnostic without adding a line.
                continue;
            }
            // What: `(line, column) = diagnostic.line_column()` asks the compiler for the one-based line
            // and column of the error's span.
            // Why: the refusal names the place in the `.slint` file a person edits.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const [line, column] = diagnostic.lineColumn();
            // ```
            let (line, column) = diagnostic.line_column();
            // What: `source_file` prints the path of the file the error sits in, or empty when it has none.
            // Why: an import's error must name that imported file, not always the root file.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const file = diagnostic.sourceFile?.toString() ?? '';
            // ```
            let file = diagnostic
                .source_file()
                // `map_or` substitutes the empty text when there is no source file.
                .map_or(String::new(), |path| path.display().to_string());
            // What: `format!("{file}:{line}:{column}: {}", diagnostic.message())` builds one refusal line.
            // Why: a reader parses `file:line:column` the way every compiler prints it.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // lines.push(`${file}:${line}:${column}: ${diagnostic.message()}`);
            // ```
            lines.push(format!("{file}:{line}:{column}: {}", diagnostic.message()));
        }
        // What: `Err(lines.join("\n"))` is the failure variant carrying one text block of all errors.
        // Why: the caller prints one refusal and exits nonzero.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // throw new Error(lines.join('\n'));
        // ```
        return Err(lines.join("\n"));
    }
    // What: `loader.get_document(&source)` returns the typed document (before lowering); `ok_or` turns a
    // missing document into an error text.
    // Why: lowering needs the document, and a missing one means the root path was not the one loaded.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const document = loader.getDocument(source) ?? throw new Error('no document');
    // ```
    let document = loader.get_document(&source).ok_or_else(|| {
        format!(
            "{}: the compiler returned no document",
            options.slint_file.display()
        )
    })?;
    // What: `document` is the typed tree before lowering; the strict check reads it while bindings
    // still carry their written names and source spans.
    // Why: after lowering, source lines are gone and an unknown property or expression cannot be
    // reported at the line a person edits.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // checkDocument(document);
    // ```
    crate::checking_what_can_be_written::check_document(document)?;
    // What: `lower_to_item_tree(document, &loader.compiler_config)` runs the compiler's remaining
    // passes and returns the low-level unit the writer walks.
    // Why: the writer reads items, bindings and expressions from this one form.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return lowerToItemTree(document, loader.compilerConfig);
    // ```
    Ok(slint_compiler::llr::lower_to_item_tree::lower_to_item_tree(
        document,
        &loader.compiler_config,
    ))
}
