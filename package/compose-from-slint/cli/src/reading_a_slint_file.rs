//! Reads a `.slint` file with Slint's compiler and returns the early document the writer walks.
//!
//! What:
//! the module turns a path and the generator's options into the compiler's raw `TypeLoader`,
//! whose `Document` still has written names,
//! component boundaries and resolved expressions,
//! before the later passes lower or inline them.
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
    /// The compiler's lowered loader kept alive because the raw document's repeater references point at its elements.
    pub keep_alive: slint_compiler::typeloader::TypeLoader,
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
///   const [diagnostics, loader, raw] = loadRootFileWithRawTypeLoader(source, text, {}, config);
///   if (diagnostics.hasErrors) throw joinedErrors;
///   return { loader: raw, rootPath: source };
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
    // What: `read_to_string` reads the whole `.slint` file into memory; `?` returns the operating system's error.
    // Why: `load_root_file_with_raw_type_loader` takes the text beside its path.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const text = fs.readFileSync(options.slintFile, 'utf8');
    // ```
    let profile_started = std::time::Instant::now();
    let profiling = std::env::var_os("COMPOSE_FROM_SLINT_PROFILE").is_some();
    let text = std::fs::read_to_string(&options.slint_file)
        .map_err(|error| format!("{}: {error}", options.slint_file.display()))?;
    if profiling {
        eprintln!("PROFILE read-file {:?} bytes {}", profile_started.elapsed(), text.len());
    }
    let profile_started = std::time::Instant::now();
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
    // What: `spin_on::spin_on(...)` blocks on the async loader and returns diagnostics, the lowered loader and
    // the raw loader that keeps the early document.
    // Why: the generator is synchronous and only the early document is walked; the last argument `true` keeps
    // that raw loader beside the lowered one.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const [diagnostics, loader, raw] = await loadRootFile(source, text, {}, configuration, true);
    // ```
    let (diagnostics, loader, raw) = spin_on::spin_on(slint_compiler::load_root_file(
        &source,
        text,
        Default::default(),
        configuration,
        true,
    ));
    if profiling {
        eprintln!("PROFILE compiler-load-root {:?}", profile_started.elapsed());
    }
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
    // What: `raw` is the snapshot loader that kept the early document after the import passes.
    // Why: the later passes have inlined components and solved layouts away in the lowered loader.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const rawLoader = raw ?? throw new Error('the compiler kept no early document');
    // ```
    let raw_loader = raw.ok_or_else(|| {
        return format!(
            "{}: the compiler kept no early document",
            options.slint_file.display()
        );
    })?;
    // The early document must exist under the root path.
    if raw_loader.get_document(&source).is_none() {
        return Err(format!(
            "{}: the compiler returned no early document",
            options.slint_file.display()
        ));
    }
    // Hand both back to the writer.
    return Ok(ReadSlint {
        loader: raw_loader,
        root_path: source,
        keep_alive: loader,
    });
}
