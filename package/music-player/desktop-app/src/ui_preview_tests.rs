//! Tests of the Slint preview windows:
//! every row fills the fields its exported struct declares,
//! and the first-run preview windows compile against the shared `FirstRunPane`.
//! Why:
//! a Slint struct left partly unset accepts the row silently,
//! so a preview can draw the wrong glyph or lose shortcut hints and accessible labels (issue 5197),
//! and Slint's compiler accepts the shape either way;
//! a preview naming a property the shared component no longer has draws no window at all.

/// What:
/// `use std::path::PathBuf;` brings the owned path type used for the preview file list.
/// Why:
/// `preview_files` returns paths that outlive its local directory iterator;
/// the sibling `&Path` would borrow a `PathBuf` that is dropped at the end of the function.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const files: string[] = [];
/// ```
use std::path::PathBuf;

/// What:
/// `use i_slint_compiler::source_path::SourcePath;` brings the compiler's project-root path type.
/// Why:
/// the preview markup reads `slint-project.json` from the package folder for its edition and font,
/// and the compiler takes that root as a `SourcePath` rather than a plain path.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type SourcePath = string;
/// ```
use i_slint_compiler::source_path::SourcePath;
/// What:
/// `use slint_interpreter::Compiler;` brings the run-time Slint markup compiler.
/// Why:
/// the test compiles the preview file the same way the preview viewer does without opening a window.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Compiler } from "slint-interpreter";
/// ```
use slint_interpreter::Compiler;

/// What:
/// `preview_files` lists every `.slint` file in the package's `ui/preview` folder.
/// Why:
/// the test checks all previews together so a new window cannot copy an incomplete row unnoticed.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function previewFiles(): string[] { return readdirSync('ui/preview').filter((n) => n.endsWith('.slint')).map((n) => 'ui/preview/' + n); }
/// ```
fn preview_files() -> Vec<PathBuf> {
    let directory: PathBuf = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("ui")
        .join("preview");
    let entries = std::fs::read_dir(&directory).expect("the preview folder should be readable");
    let mut files: Vec<PathBuf> = Vec::new();
    for entry in entries {
        let path: PathBuf = entry
            .expect("a preview directory entry should be readable")
            .path();
        if path.extension() == Some(std::ffi::OsStr::new("slint")) {
            files.push(path);
        }
    }
    files.sort();
    return files;
}

/// What:
/// `fn compiles_preview(path)` compiles one preview `.slint` file with the player's Slint fork
/// and returns the compilation result.
/// Why:
/// an unknown property on a shared component is a compile error the preview viewer reports,
/// so compiling the file without opening a window catches a stale preview property.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function compilesPreview(path: string): CompilationResult {
///   const compiler = new Compiler();
///   compiler.setProjectRoot(CARGO_MANIFEST_DIR);
///   return compiler.buildFromPath(path);
/// }
/// ```
fn compiles_preview(path: PathBuf) -> slint_interpreter::CompilationResult {
    // What: Start a fresh run-time compiler for this one file.
    // Why: Each file compiles from its own markup with no stale state carried between previews.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const compiler = Compiler.new();
    // ```
    let mut compiler: Compiler = Compiler::new();
    // What: Point the compiler at the package folder that holds `slint-project.json`.
    // Why: The project file gives the Slint edition and the bundled Roboto Flex font the markup names.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // compiler.setProjectRoot(SourcePath.new(CARGO_MANIFEST_DIR));
    // ```
    let root: SourcePath = SourcePath::new(PathBuf::from(env!("CARGO_MANIFEST_DIR")));
    // What: Install the project root on the compiler through Slint's internal token.
    // Why: Setting the root after construction applies the package's project settings to the build.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // compiler.setProjectRoot(Some(root), InternalToken);
    // ```
    compiler.set_project_root(Some(root), i_slint_core::InternalToken);
    // What: Drive the compiler to completion and keep its result.
    // Why: The result carries the diagnostics and whether the markup had errors.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const result = pollReady(compiler.buildFromPath(path));
    // ```
    let result = i_slint_compiler::poll_ready(compiler.build_from_path(&path));
    // What: Print the diagnostics to the test output.
    // Why: A failing run needs the compiler's file, line and property name.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // result.printDiagnostics();
    // ```
    result.print_diagnostics();
    // What: Return the compilation result.
    // Why: The test asserts on whether it has errors.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return result;
    // ```
    return result;
}

/// What:
/// `the_first_run_preview_windows_compile` compiles the first-run preview file against the shared
/// `FirstRunPane`.
/// Why:
/// the preview names the properties the shared pane offers,
/// so a stale name must fail a check
/// rather than leave a person unable to draw the preview window.
#[test]
fn the_first_run_preview_windows_compile() {
    // What: Build the path of the first-run preview file inside this package.
    // Why: The test compiles the real preview markup, not a copy.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const path = join(CARGO_MANIFEST_DIR, "ui", "preview", "first_run_preview.slint");
    // ```
    let path: PathBuf = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("ui")
        .join("preview")
        .join("first_run_preview.slint");
    // What: Compile that file with the preview compiler.
    // Why: A property the shared pane lacks surfaces as a compile error here.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const result = compilesPreview(path);
    // ```
    let result = compiles_preview(path);
    // What: Assert that compilation produced no errors.
    // Why: The preview windows must be drawable from their declared properties.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // expect(result.hasErrors()).toBe(false);
    // ```
    assert!(
        !result.has_errors(),
        "the first-run preview windows compile against the shared FirstRunPane's properties"
    );
}

/// What:
/// Every preview row that builds a `SettingsTemplateRow`,
/// `TrackMenuItem`,
/// `FolderRailCell` or `SearchRow` sets all its fields.
/// Why:
/// those four structs have fields that a missing value turns into an empty or fallback value,
/// changing what the preview draws without a compile error (issue 5197).
#[test]
fn every_preview_row_fills_every_declared_field() {
    let files: Vec<PathBuf> = preview_files();
    let mut settings_rows: usize = 0;
    let mut menu_items: usize = 0;
    let mut rail_cells: usize = 0;
    let mut search_rows: usize = 0;
    let mut incomplete: Vec<String> = Vec::new();
    for path in &files {
        let source: String =
            std::fs::read_to_string(path).expect("a preview markup file should be readable");
        for (index, line) in source.lines().enumerate() {
            let trimmed: &str = line.trim();
            if !trimmed.starts_with('{') {
                continue;
            }
            let number: usize = index + 1;
            if trimmed.contains("label-before:") {
                menu_items += 1;
                if !trimmed.contains("shortcut:") {
                    incomplete.push(format!(
                        "{}:{number} menu row has no shortcut",
                        path.display()
                    ));
                }
            } else if trimmed.contains("title-first:") {
                search_rows += 1;
                if !trimmed.contains("spoken:")
                    || !trimmed.contains("title-cut:")
                    || !trimmed.contains("parent-cut:")
                    || !trimmed.contains("title-full:")
                    || !trimmed.contains("parent-full:")
                {
                    incomplete.push(format!(
                        "{}:{number} search row has an omitted field",
                        path.display()
                    ));
                }
            } else if trimmed.contains("key:") && trimmed.contains("label:") {
                rail_cells += 1;
                if !trimmed.contains("section-start:") {
                    incomplete.push(format!(
                        "{}:{number} rail cell has no section-start",
                        path.display()
                    ));
                }
            } else if trimmed.contains("label:") && trimmed.contains("line:") {
                settings_rows += 1;
                if !trimmed.contains("icon:") {
                    incomplete.push(format!(
                        "{}:{number} Settings row has no icon",
                        path.display()
                    ));
                }
            }
        }
    }
    assert!(
        settings_rows > 0,
        "the scan should reach the Settings preview rows"
    );
    assert!(
        menu_items > 0,
        "the scan should reach the menu preview items"
    );
    assert!(
        rail_cells > 0,
        "the scan should reach the folder preview rail cells"
    );
    assert!(
        search_rows > 0,
        "the scan should reach the search preview rows"
    );
    assert!(
        incomplete.is_empty(),
        "preview rows with an omitted field: {incomplete:?}"
    );
}
