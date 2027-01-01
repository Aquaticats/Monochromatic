//! Tests of the Slint preview windows' sample rows:
//! every row fills the fields its exported struct declares.
//! Why:
//! a Slint struct left partly unset accepts the row silently,
//! so a preview can draw the wrong glyph or lose shortcut hints and accessible labels (issue 5197),
//! and `slint-viewer --check` accepts the shape either way.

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
