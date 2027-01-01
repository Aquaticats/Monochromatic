//! Reads a `.slint` file with Slint's compiler and returns the early document the writer walks.
//!
//! What:
//! the module turns a path and the generator's options into the compiler's raw `TypeLoader`,
//! whose `Document` still has written names,
//! component boundaries and resolved expressions,
//! after running every compiler pass so Slint's own errors stop the generator before any lowering is kept.
//! Why:
//! one composable per written component needs the tree before inlining,
//! and every refusal needs the file and line of the written element or binding.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! export function read(options: GeneratorOptions): RawSlint
//! ```

/// What:
/// `use i_slint_compiler as slint_compiler;` imports Slint's compiler crate under a short local name.
/// Why:
/// every compiler item below comes from this one namespace.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as slintCompiler from 'i-slint-compiler';
/// ```
use i_slint_compiler as slint_compiler;

/// What:
/// `use crate::GeneratorOptions;` imports the record the command line filled in.
/// Why:
/// reading needs the file path,
/// the component choice and the Material 3 folder from it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { GeneratorOptions } from './lib';
/// ```
use crate::GeneratorOptions;

/// What:
/// `CompilerConfiguration` holds every switch the compiler takes for one run.
/// Why:
/// the style and include folders decide which `.slint` files resolve;
/// the switches stay in one place.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const config = new CompilerConfiguration();
/// ```
use slint_compiler::CompilerConfiguration;

/// What:
/// `ComponentSelection` chooses which exported components the compiler keeps as roots.
/// Why:
/// the generator selects every exported component itself,
/// so the compiler must not drop an exported component that does not inherit `Window`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type ComponentSelection = 'ExportedWindows' | 'LastExported' | 'AllExported' | { Named: string };
/// ```
use slint_compiler::ComponentSelection;

/// What:
/// `SlintEdition` names the language edition the parser and passes use.
/// Why:
/// the desktop's `slint-project.json` selects the current edition,
/// and the check must read files with the same rules the desktop build does.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type SlintEdition = { major: number; minor: number };
/// ```
use slint_compiler::project_file::SlintEdition;

/// What:
/// `SourcePath` names the file the compiler reads,
/// in the form diagnostics print.
/// Why:
/// the compiler resolves imports and diagnostics relative to this value.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const source = new SourcePath(filePath);
/// ```
use slint_compiler::source_path::SourcePath;

/// What:
/// `DiagnosticLevel` is the severity of one compiler message.
/// Why:
/// only errors stop the generator;
/// warnings stay out of its output.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type DiagnosticLevel = 'error' | 'warning' | 'note' | 'info';
/// ```
use slint_compiler::diagnostics::DiagnosticLevel;

/// What:
/// `Document` is one `.slint` file's early document:
/// its inner components and their written elements.
/// Why:
/// the writer reads component names,
/// properties,
/// elements and bindings from it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Document = { innerComponents: Component[] };
/// ```
use slint_compiler::object_tree::Document;

/// What:
/// `ReadSlint` holds the raw `TypeLoader` and the root path,
/// the one owner of every read document.
/// Why:
/// the loader must stay alive while the writer borrows its documents.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type ReadSlint = { loader: TypeLoader; rootPath: SourcePath };
/// ```
pub struct ReadSlint {
    /// The compiler's raw loader,
    /// holding the early documents of the root file and its imports.
    pub loader: slint_compiler::typeloader::TypeLoader,
    /// The root `.slint` file the generator was asked to read.
    pub root_path: SourcePath,
}

/// What:
/// `impl ReadSlint` gives the writer one borrowed entry point for the root document.
/// Why:
/// the document lives inside the loader,
/// so the borrow is tied to the loader's lifetime.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class ReadSlint { rootDocument(): Document | undefined }
/// ```
impl ReadSlint {
    /// What:
    /// `root_document` returns the early document of the root file,
    /// or `None`.
    /// Why:
    /// the writer starts its reachable-component walk from the exported roots in this document.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// rootDocument(): Document | undefined { return this.loader.getDocument(this.rootPath); }
    /// ```
    pub fn root_document(&self) -> Option<&Document> {
        // Ask the raw loader for the document registered under the root path.
        return self.loader.get_document(&self.root_path);
    }

    /// What:
    /// `all_documents` yields every early document the raw loader holds,
    /// with its path.
    /// Why:
    /// a component imported from another file is found in that file's document.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// *allDocuments(): Iterable<[SourcePath, Document]> { for (const p of this.loader.allFiles()) yield [p, this.loader.getDocument(p)]; }
    /// ```
    pub fn all_documents(&self) -> Vec<(SourcePath, &Document)> {
        // One pair per loaded file that holds an early document.
        let mut out: Vec<(SourcePath, &Document)> = Vec::new();
        // `all_files` lists every loaded path; the root and its imports are among them.
        for path in self.loader.all_files() {
            // `get_document` returns only paths that hold an early document.
            if let Some(document) = self.loader.get_document(path) {
                // Clone the path so the vector outlives this iterator borrow.
                out.push((path.clone(), document));
            }
        }
        // Hand every document back to the caller.
        return out;
    }
}

/// What:
/// `pub fn read(options: &GeneratorOptions) -> Result<ReadSlint, String>` compiles the root file into
/// the raw `TypeLoader` with the early document,
/// or returns the compiler errors as `file:line:column` lines.
/// Why:
/// the command line and tests share this one entry point,
/// and the diagnostics already name the place.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export function read(options: GeneratorOptions): ReadSlint {
///   const diagnostics = new BuildDiagnostics();
///   const loader = new TypeLoader(config, diagnostics);
///   await loader.loadFile(source, text, false, diagnostics);
///   if (diagnostics.hasErrors) throw joinedErrors;
///   return { loader, rootPath: source };
/// }
/// ```
pub fn read(options: &GeneratorOptions) -> Result<ReadSlint, String> {
    // What: `configuration` is the compiler's switch board for this run.
    // Why: style, include paths and experimental features decide which `.slint` files resolve.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const configuration = new CompilerConfiguration({ style: ..., debugInfo: true });
    // ```
    let mut configuration =
        CompilerConfiguration::new(slint_compiler::generator::OutputFormat::Llr);
    // What: `style` names Slint's widget style; Material 3 when a style folder is given, else fluent.
    // Why: the plan takes default colors from Material 3, never from Slint's own defaults.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // configuration.style = options.styleFolder ? 'material3' : 'fluent';
    // ```
    configuration.style = Some(match &options.style_folder {
        // A supplied style folder asks for Material 3.
        Some(_) => "material3".to_string(),
        // Without one the compiler's fluent style resolves std-widgets.
        None => "fluent".to_string(),
    });
    // What: when the options carry a Material 3 folder, it and its `material3` subfolder join the include paths.
    // Why: the `.slint` files import parts by bare name and the compiler finds them only there.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (options.styleFolder) configuration.includePaths.push(join(folder, 'material3'), folder);
    // ```
    if let Some(folder) = &options.style_folder {
        // The `material3` subfolder holds the part files themselves.
        configuration.include_paths.push(folder.join("material3"));
        // The folder itself holds the shared files the parts import.
        configuration.include_paths.push(folder.clone());
    }
    // What: `debug_info = true` makes each element and binding carry its source location.
    // Why: a refusal must name the file and line of the element or binding it stops at.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // configuration.debugInfo = true;
    // ```
    configuration.debug_info = true;
    // What: `experimental_features` enables `internal-types` and `testable`.
    // Why: shared screens use `SlintInternal` names, and an example's `@testable` properties are measured by
    // `slint-viewer`; neither attribute changes the Compose the screen becomes.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // configuration.experimentalFeatures = parseList('internal-types,testable');
    // ```
    configuration.experimental_features =
        slint_compiler::ExperimentalFeatures::parse_list("internal-types,testable").0;
    // What: `components_to_generate` keeps every exported component of the root document.
    // Why: `--component *` selects every exported component itself, including ones that do not inherit `Window`, as it
    // always has; the compiler's default selection would prune those before the generator sees them.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // configuration.componentsToGenerate = ComponentSelection.AllExported;
    // ```
    configuration.components_to_generate = ComponentSelection::AllExported;
    // What: `edition` selects the current Slint language edition, the edition `slint-project.json` names.
    // Why: parsing and passes apply edition-dependent rules, and the generator must read a file the desktop build
    // accepts with the same rules rather than the oldest edition.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // configuration.edition = SlintEdition.current();
    // ```
    configuration.edition = Some(SlintEdition::current());
    // What: `read_to_string` reads the whole `.slint` file into memory; `?` returns the operating system's error.
    // Why: `TypeLoader::load_root_file` takes the text beside its path.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const text = fs.readFileSync(options.slintFile, 'utf8');
    // ```
    let text = std::fs::read_to_string(&options.slint_file)
        .map_err(|error| format!("{}: {error}", options.slint_file.display()))?;
    // What: `SourcePath::new(...)` builds the compiler's path from the option's UTF-8 text.
    // Why: diagnostics and imported files resolve relative to this value.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const source = new SourcePath(options.slintFile);
    // ```
    let path_text = options.slint_file.to_str().ok_or_else(|| {
        return format!("{}: path is not UTF-8", options.slint_file.display());
    })?;
    // The compiler's path record for the root file.
    let source = SourcePath::new(path_text);
    // What: `TypeLoader::new` builds the compiler's loader and `load_root_file` parses the file,
    // resolves its imports, runs every compiler pass and returns a snapshot of the early documents.
    // Why: a file Slint's build refuses must stop here with Slint's own message, file and line, and no output;
    // `keep_raw = true` keeps the early documents the generator walks instead of the lowered form.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const diagnostics = new BuildDiagnostics();
    // const loader = new TypeLoader(configuration, diagnostics);
    // const raw = loader.loadRootFile(source, text, true, diagnostics);
    // ```
    let mut diagnostics = Default::default();
    let mut loader = slint_compiler::typeloader::TypeLoader::new(configuration, &mut diagnostics);
    let raw_loader = spin_on::spin_on(loader.load_root_file(&source, text, true, &mut diagnostics));
    // What: when diagnostics hold errors, join each error as `file:line:column: message` and return it.
    // Why: a `.slint` file the compiler itself refuses must stop with the same file-and-line shape.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (diagnostics.hasErrors()) throw diagnostics.errors.map(d => `${d.file}:${d.line}:${d.col}: ${d.message}`).join('\n');
    // ```
    if diagnostics.has_errors() {
        // One refusal line per compiler error.
        let mut lines: Vec<String> = Vec::new();
        // Walk every diagnostic and keep only errors.
        for diagnostic in diagnostics.iter() {
            // Warnings and notes are not refusals.
            if diagnostic.level() != DiagnosticLevel::Error {
                continue;
            }
            // One-based line and column of the error's span.
            let (line, column) = diagnostic.line_column();
            // File path of the error, empty when the span has none.
            let file = diagnostic
                .source_file()
                .map_or(String::new(), |path| return path.display().to_string());
            // The refusal line a person reads.
            lines.push(format!("{file}:{line}:{column}: {}", diagnostic.message()));
        }
        // Join the lines into one refusal text.
        return Err(lines.join("\n"));
    }
    // What: `early_loader` is the snapshot of the early documents taken before lowering.
    // Why: the generator walks written component and element names, which lowering would replace.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const raw = maybeRawLoader ?? fail('the compiler returned no early document');
    // ```
    let early_loader = match raw_loader {
        // A successful compile with `keep_raw = true` returns the early snapshot.
        Some(raw) => raw,
        // No snapshot means the compiler returned no early document.
        None => {
            return Err(format!(
                "{}: the compiler returned no early document",
                options.slint_file.display()
            ));
        }
    };
    // The early document must exist under the root path.
    if early_loader.get_document(&source).is_none() {
        return Err(format!(
            "{}: the compiler returned no early document",
            options.slint_file.display()
        ));
    }
    // Hand the loader back to the writer.
    return Ok(ReadSlint {
        loader: early_loader,
        root_path: source,
    });
}
