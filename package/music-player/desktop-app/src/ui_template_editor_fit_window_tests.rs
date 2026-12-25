//! Window tests of the template editor's typeface and of its fit at the ends of the text-size range.
//!
//! What:
//! reads every `.slint` file of the app for a font family it does not bundle,
//! and builds the real window on the testing backend at a narrow and a wide width,
//! drives the editor with a long template,
//! a long mistake line and the help line,
//! and reads the boxes of the field,
//! the supporting text and the field list.
//! Why:
//! the package ships only Inter Variable,
//! so a font-family literal naming another family makes the editor draw another machine's fallback;
//! D143 makes the field,
//! the help signature and the insert column take the window's own font,
//! and the field must still grow and wrap its text without leaving the pane at either end of the
//! text-size setting.
//! Note:
//! the four texts of the Settings Text size group (pane titles,
//! group heading letter,
//! folder names and track titles) do not include the editor's own texts,
//! so the editor draws its fixed Theme sizes in both arms;
//! the arms prove the whole window still lays out with the setting at its largest.

use std::path::Path;

use i_slint_backend_testing::ElementHandle;
use music_player::text_size::{
    MAX_TEXT_SIZE_PX,
    TextElement,
    TextSizes,
};
use slint::Model;

use crate::AppWindow;
use crate::ui_screen::{
    project,
    update_state,
};
use crate::ui_settings::open_settings;
use crate::ui_test_support::{
    advance,
    fresh_window_at,
    load_library,
};

/// Height of the window in every test,
/// tall enough for the whole editor page.
const WINDOW_HEIGHT: f32 = 1400.0;

/// Width of a narrow window,
/// below the 600 px switch.
const NARROW_WIDTH: f32 = 443.0;

/// Width of a wide window,
/// showing the editor in Settings' right pane.
const WIDE_WIDTH: f32 = 1200.0;

/// Slack in px for two edges that must meet or stay inside a bound.
const SLACK: f32 = 0.6;

/// Template text long enough to wrap onto several lines at the widest pane the app has.
const LONG_TEMPLATE: &str = "$mi(title)$ - $mi(file)$ - $mi(folder)$ - $mi(path)$ - $tf(mi(len), \
m:ss)$ - $mi(peak)$ and a long stretch of literal text that wraps across the template field at \
both window widths and at the largest text size the Settings page offers. It keeps going until \
the field has to take more than one line, so a font whose letters change width cannot hide a \
line that no longer fits.";

/// A template with one unknown field name long enough that its mistake sentence wraps.
const LONG_MISTAKE_TEMPLATE: &str = "$mi(a_field_name_that_is_much_longer_than_any_real_field_\
name_and_keeps_going_so_the_mistake_sentence_has_to_wrap_at_both_window_widths_and_at_the_largest_\
text_size_the_settings_page_offers_to_show_its_whole_sentence)$";

/// Valid template whose caret sits inside tf's format argument,
/// showing the signature and its sentence.
const HELP_TEMPLATE: &str = "$tf(mi(len), m:ss)$";

/// Caret position inside the format argument of [HELP_TEMPLATE],
/// between the colon and the s.
const HELP_CARET: i32 = 15;

/// What:
/// `read_ui` reads one `.slint` file of the app.
/// Why:
/// the guard reads the markup the window compiles to check the font families it names.
fn read_ui(file: &str) -> String {
    return std::fs::read_to_string(Path::new(env!("CARGO_MANIFEST_DIR")).join("ui").join(file))
        .expect("a markup file of the app reads");
}

/// What:
/// `slint_files` lists every `.slint` file under the ui folder,
/// including the preview helpers.
/// Why:
/// a font family named anywhere there is a family the package does not ship unless it is the bundled one.
fn slint_files(dir: &Path) -> Vec<std::path::PathBuf> {
    let mut files = Vec::new();
    for entry in std::fs::read_dir(dir).expect("the ui folder reads") {
        let path = entry.expect("a directory entry reads").path();
        if path.is_dir() {
            files.extend(slint_files(&path));
        } else if path
            .extension()
            .is_some_and(|extension| return extension == "slint")
        {
            files.push(path);
        }
    }
    return files;
}

/// What:
/// `quoted_families` lists the quoted strings on the lines of `text` that set a font family.
/// Why:
/// a literal family name is what asks the renderer for a font;
/// a property reference asks the window's own.
fn quoted_families(text: &str) -> Vec<String> {
    let mut families = Vec::new();
    for line in text.lines() {
        if !line.contains("font-family:") {
            continue;
        }
        let mut rest = line;
        while let Some(start) = rest.find('"') {
            let after_start = &rest[start + 1..];
            let Some(end) = after_start.find('"') else {
                break;
            };
            families.push(after_start[..end].to_owned());
            rest = &after_start[end + 1..];
        }
    }
    return families;
}

/// What:
/// `elements` lists the elements with one qualified id in tree order.
/// Why:
/// the tests read the boxes of named parts of the editor page.
fn elements(
    app: &AppWindow,
    id: &str,
) -> Vec<ElementHandle> {
    return ElementHandle::find_by_element_id(app, id).collect();
}

/// What:
/// `box_of` gives an element's window position and size as `(x, y, width, height)`.
/// Why:
/// every fit check compares those four numbers with the editor pane's box.
fn box_of(element: &ElementHandle) -> (f32, f32, f32, f32) {
    let position = element.absolute_position();
    let size = element.size();
    return (position.x, position.y, size.width, size.height);
}

/// What:
/// `editor_pane` gives the box of the one `TemplateEditor` on screen.
/// Why:
/// a wide window embeds it in Settings' right pane,
/// so its left edge is not the window's.
fn editor_pane(app: &AppWindow) -> (f32, f32, f32, f32) {
    let editor = ElementHandle::find_by_element_type_name(app, "TemplateEditor")
        .next()
        .expect("the editor is on screen");
    return box_of(&editor);
}

/// What:
/// `open_editor` builds a window at `width` with the text sizes `sizes` and opens the Track rows editor.
/// Why:
/// the narrow window opens the editor as its own page while the wide one embeds it in Settings.
fn open_editor(
    width: f32,
    sizes: TextSizes,
) -> AppWindow {
    let (app, _host) = fresh_window_at(width, WINDOW_HEIGHT);
    load_library(&app);
    update_state(|state| {
        state.text_sizes = sizes;
    });
    project(&app);
    advance(64);
    open_settings(&app);
    advance(200);
    if width < 600.0 {
        app.invoke_settings_open_template(0);
        advance(200);
    }
    return app;
}

/// What:
/// `type_template` puts `text` into the open template field with the caret at its end.
/// Why:
/// the editor reads its host text and reports the edit through the same callback a keystroke uses.
fn type_template(
    app: &AppWindow,
    text: &str,
) {
    let end = i32::try_from(text.len()).unwrap_or(0);
    app.invoke_editor_text_edited(text.into(), end, end);
    advance(64);
}

/// What:
/// `sizes_at_both_ends` gives the default sizes and every size at its largest.
/// Why:
/// the brief asks for the normal text size and the largest one the app supports.
fn sizes_at_both_ends() -> [TextSizes; 2] {
    let mut largest = TextSizes::default();
    for element in TextElement::ALL {
        largest = largest.with(element, MAX_TEXT_SIZE_PX);
    }
    return [TextSizes::default(), largest];
}

/// What:
/// `assert_inside_pane` checks a box stays within the editor pane horizontally.
/// Why:
/// text that leaves the pane is cut or draws past its edge.
fn assert_inside_pane(
    pane: (f32, f32, f32, f32),
    bounds: (f32, f32, f32, f32),
    label: &str,
    context: &str,
) {
    let (pane_x, _pane_y, pane_width, _pane_height) = pane;
    let (x, _y, width, _height) = bounds;
    assert!(
        x >= pane_x - SLACK,
        "{label} starts at {x}, before the pane at {pane_x} ({context})"
    );
    assert!(
        x + width <= pane_x + pane_width + SLACK,
        "{label} ends at {}, past the pane end {} ({context})",
        x + width,
        pane_x + pane_width
    );
}

/// The template editor names only the font family the package bundles.
#[test]
fn the_app_names_only_the_bundled_font_family() {
    let editor = read_ui("template_editor.slint");
    assert_eq!(
        editor.matches("font-family:").count(),
        0,
        "template_editor.slint names no font family of its own; the field, the help signature and the \
         insert column take the window's default"
    );
    let mut named: Vec<(String, String)> = Vec::new();
    for path in slint_files(&Path::new(env!("CARGO_MANIFEST_DIR")).join("ui")) {
        let text = std::fs::read_to_string(&path).expect("a markup file reads");
        for family in quoted_families(&text) {
            named.push((path.display().to_string(), family));
        }
    }
    for (path, family) in named {
        assert!(
            family == "Inter Variable" || family.is_empty(),
            "{path} asks for the family {family:?}, which this package does not bring"
        );
    }
    let window = read_ui("app_window.slint");
    assert!(
        window.contains("default-font-family: \"Inter Variable\";"),
        "the window sets its default family to the bundled Inter Variable"
    );
}

/// A long template grows the field and wraps inside the pane at both widths and both size arms.
#[test]
fn a_long_template_fits_at_both_ends_of_the_text_size_range() {
    for width in [NARROW_WIDTH, WIDE_WIDTH] {
        for sizes in sizes_at_both_ends() {
            let context = format!("width {width}, sizes {sizes:?}");
            let app = open_editor(width, sizes);
            let pane = editor_pane(&app);
            type_template(&app, LONG_TEMPLATE);
            let field_box = box_of(&elements(&app, "TemplateEditor::field-box")[0]);
            let field_input = box_of(&elements(&app, "TemplateEditor::field-input")[0]);
            assert_inside_pane(pane, field_box, "the field outline", &context);
            assert_inside_pane(pane, field_input, "the template field", &context);
            assert!(
                field_box.3 > 56.0 + SLACK,
                "a long template grows the field past its 56 px floor, to {} ({context})",
                field_box.3
            );
            assert!(
                field_input.3 > 20.0 + SLACK,
                "the wrapped template takes more than one line, {} tall ({context})",
                field_input.3
            );
            let first_row = box_of(&elements(&app, "TemplateEditor::field-touch")[0]);
            assert!(
                first_row.1 >= field_box.1 + field_box.3 - SLACK,
                "the Fields list starts at {} below the field ending at {} ({context})",
                first_row.1,
                field_box.1 + field_box.3
            );
        }
    }
}

/// A long mistake sentence wraps inside the pane and stays above the field list.
#[test]
fn a_mistake_line_fits_at_both_ends_of_the_text_size_range() {
    for width in [NARROW_WIDTH, WIDE_WIDTH] {
        for sizes in sizes_at_both_ends() {
            let context = format!("width {width}, sizes {sizes:?}");
            let app = open_editor(width, sizes);
            let pane = editor_pane(&app);
            type_template(&app, LONG_MISTAKE_TEMPLATE);
            assert!(
                app.get_editor_mistakes().row_count() > 0,
                "the unknown field makes a mistake line ({context})"
            );
            let column = box_of(&elements(&app, "TemplateEditor::mistake-column")[0]);
            assert_inside_pane(pane, column, "the mistake column", &context);
            let lines = elements(&app, "TemplateEditor::line-text");
            assert!(
                !lines.is_empty(),
                "the mistake sentence is drawn ({context})"
            );
            let mut wraps = false;
            for line in &lines {
                let bounds = box_of(line);
                assert_inside_pane(pane, bounds, "a mistake line", &context);
                if bounds.3 > 16.0 + SLACK {
                    wraps = true;
                }
            }
            assert!(
                wraps,
                "the long mistake sentence wraps onto more than one line ({context})"
            );
            let first_row = box_of(&elements(&app, "TemplateEditor::field-touch")[0]);
            assert!(
                first_row.1 >= column.1 + column.3 - SLACK,
                "the Fields list starts at {} below the mistake column ending at {} ({context})",
                first_row.1,
                column.1 + column.3
            );
        }
    }
}

/// The help signature and its sentence stay inside the pane,
/// wrapped,
/// above the field list.
#[test]
fn the_help_line_fits_at_both_ends_of_the_text_size_range() {
    for width in [NARROW_WIDTH, WIDE_WIDTH] {
        for sizes in sizes_at_both_ends() {
            let context = format!("width {width}, sizes {sizes:?}");
            let app = open_editor(width, sizes);
            let pane = editor_pane(&app);
            app.invoke_editor_focus_changed(true);
            app.invoke_editor_text_edited(HELP_TEMPLATE.into(), HELP_CARET, HELP_CARET);
            advance(64);
            assert!(
                app.get_editor_has_help(),
                "the caret inside tf( shows help ({context})"
            );
            let help_block = box_of(&elements(&app, "TemplateEditor::help-block")[0]);
            assert_inside_pane(pane, help_block, "the help block", &context);
            let signature = box_of(&elements(&app, "TemplateEditor::help-signature")[0]);
            assert_inside_pane(pane, signature, "the help signature", &context);
            let description = box_of(&elements(&app, "TemplateEditor::help-description")[0]);
            assert_inside_pane(pane, description, "the help sentence", &context);
            assert!(
                description.3 > 16.0 + SLACK,
                "the long help sentence wraps onto more than one line, {} tall ({context})",
                description.3
            );
            let first_row = box_of(&elements(&app, "TemplateEditor::field-touch")[0]);
            assert!(
                first_row.1 >= help_block.1 + help_block.3 - SLACK,
                "the Fields list starts at {} below the help block ending at {} ({context})",
                first_row.1,
                help_block.1 + help_block.3
            );
        }
    }
}

/// Every row of the field list stays in the pane and its insert call keeps clear of the label.
#[test]
fn the_field_list_fits_at_both_ends_of_the_text_size_range() {
    for width in [NARROW_WIDTH, WIDE_WIDTH] {
        for sizes in sizes_at_both_ends() {
            let context = format!("width {width}, sizes {sizes:?}");
            let app = open_editor(width, sizes);
            let pane = editor_pane(&app);
            let rows = elements(&app, "TemplateEditor::field-touch");
            let headlines = elements(&app, "TemplateEditor::headline");
            let inserts = elements(&app, "TemplateEditor::insert-text");
            assert!(rows.len() >= 7, "the field rows are drawn ({context})");
            assert_eq!(
                rows.len(),
                headlines.len(),
                "one headline per row ({context})"
            );
            assert_eq!(
                rows.len(),
                inserts.len(),
                "one insert call per row ({context})"
            );
            for ((row, headline), insert) in rows.iter().zip(&headlines).zip(&inserts) {
                let row_box = box_of(row);
                let headline_box = box_of(headline);
                let insert_box = box_of(insert);
                assert_inside_pane(pane, row_box, "a field row", &context);
                assert_inside_pane(pane, headline_box, "a field label", &context);
                assert_inside_pane(pane, insert_box, "an insert call", &context);
                assert!(
                    headline_box.0 + headline_box.2 <= insert_box.0 + SLACK,
                    "the label ends at {} before the insert call starts at {} ({context})",
                    headline_box.0 + headline_box.2,
                    insert_box.0
                );
            }
        }
    }
}
